//! The insert of a SystemDocument: the port of the Python SDK's `insert.py`.

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params, params_from_iter};
use serde_json::{Map, Value};

use crate::encode::{canonical_json, encode, int_of, unsigned_zero};
use crate::error::Db;
use crate::manifest::{Binding, Component, Manifest, PLANTS, TimeSeries};
use crate::read::rows;
use crate::{Error, InsertReport, Result};

/// A series that is a view of the values of a SingleTimeSeries.
const DERIVED: &str = "DeterministicSingleTimeSeries";
/// The section whose rows tell the type of each supplemental attribute.
const ATTRIBUTE_ROWS: &str = "supplemental_attribute_associations";

/// {id of an object of the document: (owner_type, owner_category)}
type Owners<'a> = HashMap<i64, (&'a str, &'a str)>;

pub(crate) fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

/// The type, id and name of an object, for an error.
pub(crate) fn describe(type_name: &str, object: &Value) -> String {
    let mut text = type_name.to_owned();
    if let Some(id) = object.get("id") {
        text += &format!(" id={id}");
    }
    if let Some(name) = object.get("name") {
        text += &format!(" name={name}");
    }
    text
}

/// The value at a dotted path.
pub(crate) fn value_at<'a>(object: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(object, |node, key| node.get(key))
}

pub(crate) fn parameters(bindings: &[Binding], object: &Value, what: &str) -> Result<Vec<Sql>> {
    bindings
        .iter()
        .map(|b| {
            encode(b.encode, value_at(object, &b.path)).map_err(|e| format!("{}: {e}", b.path))
        })
        .collect::<std::result::Result<_, _>>()
        .map_err(|e| invalid(format!("{what}: {e}")))
}

pub(crate) fn execute(
    conn: &Connection,
    sql: &str,
    parameters: impl rusqlite::Params,
    what: &str,
) -> Result<usize> {
    conn.prepare_cached(sql)
        .and_then(|mut statement| statement.execute(parameters))
        .within(what)
}

/// An id that the insert needs before it writes a row.
fn required_id(row: &Value, key: &str, what: &str) -> Result<i64> {
    match row.get(key).filter(|v| !v.is_null()) {
        None => Err(invalid(format!("{what}: no {key}"))),
        Some(v) => {
            int_of(v).ok_or_else(|| invalid(format!("{what}: {key}: expected an integer, got {v}")))
        }
    }
}

/// The number of rows in a list section. An empty value of another kind is none.
fn section_size(value: Option<&Value>) -> usize {
    match value {
        None | Some(Value::Null | Value::Bool(false)) => 0,
        Some(Value::Array(rows)) => rows.len(),
        Some(Value::Object(map)) => usize::from(!map.is_empty()),
        Some(Value::String(s)) => usize::from(!s.is_empty()),
        Some(Value::Number(n)) => usize::from(n.as_f64() != Some(0.0)),
        Some(Value::Bool(true)) => 1,
    }
}

/// The rows of a section; each is an object.
fn section<'a>(doc: &'a Value, name: &str) -> Result<&'a [Value]> {
    let value = doc.get(name);
    if section_size(value) == 0 {
        return Ok(&[]);
    }
    let rows = value
        .and_then(Value::as_array)
        .ok_or_else(|| invalid(format!("{name}: not a list")))?;
    match rows.iter().find(|row| !row.is_object()) {
        Some(row) => Err(invalid(format!("{name} row {row}: not an object"))),
        None => Ok(rows),
    }
}

/// {type name: entries}
fn components(doc: &Value) -> Result<BTreeMap<&str, &[Value]>> {
    if section_size(doc.get("components")) == 0 {
        return Ok(BTreeMap::new());
    }
    let map = doc
        .get("components")
        .and_then(Value::as_object)
        .ok_or_else(|| invalid("components: not an object"))?;
    map.iter()
        .map(|(name, entries)| match entries.as_array() {
            Some(entries) => Ok((name.as_str(), entries.as_slice())),
            None => Err(invalid(format!("components.{name}: not a list"))),
        })
        .collect()
}

/// Whether a reference of a row names an object that the insert does not write.
fn names_unsupported(row: &Value, references: &[String], ids: &HashSet<i64>) -> bool {
    references.iter().any(|r| {
        value_at(row, r)
            .and_then(int_of)
            .is_some_and(|id| ids.contains(&id))
    })
}

pub(crate) fn is_series_reference(key: &str) -> bool {
    key == "association_id" || key.ends_with("_association_id")
}

/// Each time series reference inside `node`, at any depth.
pub(crate) fn series_references<'a>(node: &'a Value, found: &mut Vec<(&'a str, i64)>) {
    match node {
        Value::Object(map) => {
            for (key, value) in map {
                match int_of(value) {
                    Some(id) if is_series_reference(key) => found.push((key, id)),
                    _ => series_references(value, found),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|v| series_references(v, found)),
        _ => {}
    }
}

pub(crate) fn remap_references(node: &mut Value, remap: &impl Fn(i64) -> i64) {
    match node {
        Value::Object(map) => {
            for (key, value) in map {
                match int_of(value) {
                    Some(id) if is_series_reference(key) => {
                        let new = remap(id);
                        if new != id {
                            *value = new.into();
                        }
                    }
                    _ => remap_references(value, remap),
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|v| remap_references(v, remap)),
        _ => {}
    }
}

/// `object` with its series references moved; a copy only when some id moves.
fn remapped<'a>(object: &'a Value, moves: bool, remap: &impl Fn(i64) -> i64) -> Cow<'a, Value> {
    let mut object = Cow::Borrowed(object);
    if moves {
        remap_references(object.to_mut(), remap);
    }
    object
}

/// {id of a derived series: id of its SingleTimeSeries}: same owner, name, features and uri.
fn derived_sources(rows: &[Value]) -> HashMap<i64, i64> {
    let key = |row: &Value| {
        ["owner_id", "owner_category", "name", "features", "uri"].map(|field| {
            let value = row.get(field).cloned().unwrap_or_default();
            match int_of(&value) {
                Some(id) if field == "owner_id" => id.into(),
                _ => value,
            }
        })
    };
    let of_type = |kind: &'static str| {
        rows.iter()
            .filter(move |r| r.get("time_series_type").and_then(Value::as_str) == Some(kind))
    };
    let id = |row: &Value| row.get("association_id").and_then(int_of);
    let derived_of: HashMap<_, _> = of_type("SingleTimeSeries")
        .map(|r| (key(r), id(r)))
        .collect();
    of_type(DERIVED)
        .filter_map(|r| Some((id(r)?, (*derived_of.get(&key(r))?)?)))
        .collect()
}

/// A row whose owner the document holds names the type and category of that owner.
fn require_owner_label(row: &Value, owners: &Owners) -> Result<()> {
    let Some(owner) = row.get("owner_id").and_then(int_of) else {
        return Ok(());
    };
    let Some(&(kind, category)) = owners.get(&owner) else {
        return Ok(());
    };
    let label = |key| row.get(key).and_then(Value::as_str);
    if (label("owner_type"), label("owner_category")) == (Some(kind), Some(category)) {
        return Ok(());
    }
    Err(invalid(format!(
        "time series association id={}: owner_id {owner} is {kind} ({category}), not {} ({})",
        row["association_id"], row["owner_type"], row["owner_category"],
    )))
}

/// What the stored ids of new series exceed those of the document by: past each stored id,
/// and then on until no new series gets an id that a reference names and no series has.
/// `named` holds such ids of the document itself.
pub(crate) fn series_offset(
    conn: &Connection,
    manifest: &Manifest,
    new: &[i64],
    mut named: BTreeSet<i64>,
) -> Result<i64> {
    let plan = &manifest.time_series;
    let mut offset: i64 = conn
        .query_row(&plan.id_offset_sql, [], |row| row.get(0))
        .db()?;
    if new.is_empty() {
        return Ok(offset);
    }
    named.extend(rows(conn, &plan.named_ids_sql, [], |row| {
        row.get::<_, i64>(0).db()
    })?);
    while new
        .iter()
        .any(|id| id.checked_add(offset).is_some_and(|to| named.contains(&to)))
    {
        offset += 1;
    }
    Ok(offset)
}

pub(crate) fn seed_vocabulary(conn: &Connection, manifest: &Manifest) -> Result<()> {
    let vocabulary = &manifest.vocabulary;
    for t in &vocabulary.entity_types {
        execute(
            conn,
            "INSERT OR IGNORE INTO entity_types (name, is_topology, is_dc) VALUES (?, ?, ?)",
            params![t.name, t.is_topology, t.is_dc],
            "vocabulary",
        )?;
    }
    for (table, names) in &vocabulary.names {
        let sql = format!("INSERT OR IGNORE INTO {table} (name) VALUES (?)");
        for name in names {
            execute(conn, &sql, [name], "vocabulary")?;
        }
    }
    Ok(())
}

/// An `ON CONFLICT` clause that writes `columns` again, so that an insert statement of
/// the manifest also changes a row, with the same defaults.
pub(crate) fn upsert<'a>(columns: impl IntoIterator<Item = &'a str>) -> String {
    let set: Vec<String> = columns
        .into_iter()
        .filter(|c| *c != "id")
        .map(|c| format!("\"{c}\" = excluded.\"{c}\""))
        .collect();
    format!(" ON CONFLICT (id) DO UPDATE SET {}", set.join(", "))
}

pub(crate) struct Insert<'a> {
    pub conn: &'a Connection,
    pub manifest: &'a Manifest,
    pub strict: bool,
    pub report: InsertReport,
}

impl Insert<'_> {
    fn skip(&mut self, type_name: &str, field: &str, what: &str) -> Result<()> {
        if self.strict {
            return Err(invalid(format!(
                "{what}: field '{field}' has no column in GridDB"
            )));
        }
        self.report.add_skipped(type_name, field);
        Ok(())
    }

    /// Reports each value of `object` that no column takes.
    fn skip_unknown(
        &mut self,
        type_name: &str,
        object: &Map<String, Value>,
        known: impl Fn(&str) -> bool,
        prefix: &str,
        what: &str,
    ) -> Result<()> {
        let mut unknown: Vec<&String> = object
            .iter()
            .filter(|(field, value)| !value.is_null() && !known(field))
            .map(|(field, _)| field)
            .collect();
        unknown.sort();
        for field in unknown {
            self.skip(type_name, &format!("{prefix}{field}"), what)?;
        }
        Ok(())
    }

    fn unsupported(&mut self, key: &str, n: usize, reason: &str) -> Result<()> {
        if self.strict {
            return Err(invalid(format!("{key} ({n} rows): {reason}")));
        }
        self.report.add_unsupported(key, n);
        Ok(())
    }

    /// The first document that is stored writes the settings; a later one changes nothing.
    fn settings(&mut self, doc: &Value) -> Result<()> {
        let plan = &self.manifest.settings;
        let what = "system_settings";
        let values = parameters(&plan.bindings, doc, what)?;
        let written = execute(self.conn, &plan.row_sql, params_from_iter(values), what)?;
        let dropped = self
            .manifest
            .document_fields
            .iter()
            .filter(|f| {
                doc.get(f.as_str())
                    .is_some_and(|v| !v.is_null() && v.as_str() != Some(""))
            })
            .count();
        if written == 0 && dropped > 0 {
            let reason = "the database keeps the document fields of its first document";
            self.unsupported("document_fields", dropped, reason)?;
        }
        Ok(())
    }

    /// The association rows to insert, after the report of the ones that GridDB cannot store.
    fn series_rows<'d>(
        &mut self,
        rows: &'d [Value],
        plan: &TimeSeries,
        unsupported_ids: &HashSet<i64>,
        owners: &Owners,
    ) -> Result<Vec<&'d Value>> {
        for row in rows {
            require_owner_label(row, owners)?;
        }
        let mut counts = BTreeMap::<&str, usize>::new();
        let mut stored = Vec::new();
        for row in rows {
            let kind = row.get("time_series_type").and_then(Value::as_str);
            if let Some((kind, _)) = kind.and_then(|k| plan.unsupported_types.get_key_value(k)) {
                *counts.entry(kind).or_default() += 1;
            } else if names_unsupported(row, &plan.references, unsupported_ids) {
                self.report.add_unsupported(&plan.section, 1);
            } else {
                let id = row.get("association_id").and_then(int_of);
                if let Some(id) = id.filter(|id| *id <= 0) {
                    return Err(invalid(format!(
                        "time series association id={id}: ids start at 1"
                    )));
                }
                stored.push(row);
            }
        }
        for (kind, n) in counts {
            self.unsupported(kind, n, &plan.unsupported_types[kind])?;
        }
        Ok(stored)
    }

    /// Reports each reference in cost data that names no series that this insert stores.
    /// A foreign key cannot see into JSON.
    fn dangling<'v>(
        &mut self,
        objects: impl Iterator<Item = &'v Value>,
        series: &[&Value],
        derived_of: &HashMap<i64, i64>,
    ) -> Result<()> {
        let mut stored: HashSet<i64> = series
            .iter()
            .filter_map(|r| r.get("association_id").and_then(int_of))
            .collect();
        let derived: Vec<i64> = derived_of
            .iter()
            .filter(|(_, source)| stored.contains(source))
            .map(|(derived, _)| *derived)
            .collect();
        stored.extend(derived);
        let mut dangling = Vec::new();
        for object in objects {
            let Some(entity) = object.get("id").and_then(int_of) else {
                continue;
            };
            let mut found = Vec::new();
            series_references(object, &mut found);
            dangling.extend(
                found
                    .into_iter()
                    .filter(|(_, id)| !stored.contains(id))
                    .map(|(key, id)| (entity, key, id)),
            );
        }
        if let Some((entity, key, id)) = dangling.iter().min() {
            let reason = format!(
                "no stored time series association has the id (first: entity {entity} {key}={id})"
            );
            self.unsupported("dangling_time_series_references", dangling.len(), &reason)?;
        }
        Ok(())
    }

    /// The ids of the insert miss the stored ones; the UNIQUE failure alone would not say why.
    fn require_new_ids(&self, ids: &[i64]) -> Result<()> {
        let taken: Vec<i64> = self
            .conn
            .prepare(
                "SELECT id FROM entities WHERE id IN (SELECT value FROM json_each(?)) ORDER BY id",
            )
            .db()?
            .query_map([Value::from(ids).to_string()], |row| row.get(0))
            .db()?
            .collect::<std::result::Result<_, _>>()
            .db()?;
        match taken.first() {
            None => Ok(()),
            Some(first) => Err(invalid(format!(
                "{} ids are already in the database (first: {first}): a document's ids must miss \
                 the stored ones, so a portfolio numbers its own above its base system's",
                taken.len()
            ))),
        }
    }

    pub(crate) fn entity(&self, type_name: &str, plan: &Component, object: &Value) -> Result<()> {
        if !object.is_object() {
            return Err(invalid(format!(
                "{type_name} entry {object}: not an object"
            )));
        }
        let what = describe(type_name, object);
        required_id(object, "id", &what)?;
        let first = plan.bindings.get(..1).unwrap_or_default();
        let id = parameters(first, object, &what)?;
        execute(self.conn, &plan.entity_sql, params_from_iter(id), &what)?;
        Ok(())
    }

    /// The `entities` row of a supplemental attribute or plant.
    pub(crate) fn supplemental_entity(&self, kind: &str, id: i64, what: &str) -> Result<()> {
        let table = self.manifest.supplemental_attributes.table_of(kind);
        let sql = "INSERT INTO entities (id, entity_table, entity_type) VALUES (?, ?, ?)";
        execute(self.conn, sql, params![id, table, kind], what)?;
        Ok(())
    }

    /// The row of a component and its attribute rows.
    pub(crate) fn row(
        &mut self,
        type_name: &str,
        plan: &Component,
        object: &Value,
        conflict: &str,
    ) -> Result<()> {
        let what = describe(type_name, object);
        let values = parameters(&plan.bindings, object, &what)?;
        let sql = format!("{}{conflict}", plan.row_sql);
        execute(self.conn, &sql, params_from_iter(values), &what)?;
        let id = required_id(object, "id", &what)?;
        for attribute in &plan.attributes {
            let Some(value) = object.get(&attribute.field).filter(|v| !v.is_null()) else {
                continue;
            };
            let arm = attribute.unit(object);
            if !attribute.stores(object, value) {
                self.skip(type_name, &attribute.field, &what)?;
                continue;
            }
            execute(
                self.conn,
                &self.manifest.attribute_sql,
                params![
                    id,
                    type_name,
                    attribute.field,
                    canonical_json(value),
                    arm.and_then(|a| a.unit.as_deref()),
                    arm.and_then(|a| a.quantity_kind.as_deref()),
                ],
                &what,
            )?;
        }
        // The keys of each field that is split over columns, such as `Y`.
        let mut parts = BTreeMap::<&str, Vec<&str>>::new();
        for (field, part) in plan.bindings.iter().filter_map(|b| b.path.split_once('.')) {
            parts.entry(field).or_default().push(part);
        }
        if let Some(fields) = object.as_object() {
            self.skip_unknown(type_name, fields, |f| plan.has_field(f), "", &what)?;
        }
        for (field, keys) in &parts {
            match object.get(field) {
                Some(Value::Object(value)) => {
                    let known = |key: &str| keys.contains(&key);
                    self.skip_unknown(type_name, value, known, &format!("{field}."), &what)?;
                }
                Some(Value::Null) | None => {}
                Some(_) => self.skip(type_name, field, &what)?,
            }
        }
        self.report.add_inserted(type_name);
        Ok(())
    }

    /// Association rows, then each feature set the first time its hash appears.
    pub(crate) fn series(
        &mut self,
        plan: &TimeSeries,
        rows: &[Value],
        conflict: &str,
    ) -> Result<()> {
        let sql = format!("{}{conflict}", plan.row_sql);
        let hash_at = plan.bindings.iter().position(|b| b.path == "features");
        let mut seen = HashSet::new();
        for row in rows {
            let what = format!("time series association id={}", row["association_id"]);
            let values = parameters(&plan.bindings, row, &what)?;
            let hash = hash_at.and_then(|at| values.get(at)).cloned();
            execute(self.conn, &sql, params_from_iter(values), &what)?;
            if let (Some(Sql::Text(hash)), Some(Value::Object(features))) =
                (hash, row.get("features"))
                && seen.insert(hash.clone())
            {
                self.features(plan, &hash, features, &what)?;
            }
            if let Some(fields) = row.as_object() {
                let known = |field: &str| plan.bindings.iter().any(|b| b.path == field);
                self.skip_unknown(&plan.section, fields, known, "", &what)?;
            }
            self.report.add_inserted(&plan.section);
        }
        Ok(())
    }

    /// Writes new series, and the row of the file that their ids come from.
    pub(crate) fn new_series(
        &mut self,
        rows: &[Value],
        offset: i64,
        sidecar: Option<&str>,
    ) -> Result<()> {
        if rows.is_empty() {
            return Ok(());
        }
        let plan = &self.manifest.time_series;
        let file = params![offset, sidecar];
        execute(self.conn, &plan.store_sql, file, "time series")?;
        let store = self.conn.last_insert_rowid();
        self.series(plan, rows, "")?;
        let ids: Value = rows.iter().map(|r| r["association_id"].clone()).collect();
        let values = params![store, ids.to_string()];
        execute(self.conn, &plan.store_rows_sql, values, "time series")?;
        Ok(())
    }

    /// The row of a supplemental attribute or plant; its `entities` row exists.
    pub(crate) fn supplemental_row(
        &mut self,
        kind: &str,
        id: i64,
        attribute: &Value,
        conflict: bool,
    ) -> Result<()> {
        let supplemental = &self.manifest.supplemental_attributes;
        let plant = supplemental.table_of(kind) == PLANTS;
        let what = format!("{kind} id={id}");
        let mut value = attribute.clone();
        let name = value.as_object_mut().and_then(|fields| {
            fields.remove("id");
            if plant { fields.remove("name") } else { None }
        });
        let value = canonical_json(&value);
        if plant {
            let name = name
                .as_ref()
                .and_then(Value::as_str)
                .ok_or_else(|| invalid(format!("{what}: no name")))?;
            let mut sql = supplemental.plant_sql.clone();
            if conflict {
                sql += &upsert(["name", "value"]);
            }
            execute(self.conn, &sql, params![id, name, kind, value], &what)?;
            self.report.add_inserted(PLANTS);
        } else {
            let mut sql = supplemental.attribute_sql.clone();
            if conflict {
                sql += &upsert(["value"]);
            }
            execute(self.conn, &sql, params![id, kind, value], &what)?;
            self.report.add_inserted("supplemental_attributes");
        }
        Ok(())
    }

    fn features(
        &self,
        plan: &TimeSeries,
        hash: &str,
        features: &Map<String, Value>,
        what: &str,
    ) -> Result<()> {
        for (key, value) in features {
            // value_kind, then the column of that kind: int, float, bool, str.
            let mut columns = [const { Sql::Null }; 4];
            let (kind, at, stored) = match value {
                Value::Bool(b) => ("bool", 2, Sql::Integer((*b).into())),
                Value::Number(n) if n.is_f64() => (
                    "float",
                    1,
                    Sql::Real(unsigned_zero(n.as_f64().unwrap_or_default())),
                ),
                Value::Number(n) => ("int", 0, Sql::Integer(n.as_i64().unwrap_or_default())),
                // features_hash refused each other kind.
                other => (
                    "str",
                    3,
                    Sql::Text(other.as_str().unwrap_or_default().to_owned()),
                ),
            };
            columns[at] = stored;
            let [int, float, boolean, text] = columns;
            execute(
                self.conn,
                &plan.feature_sql,
                params![hash, key, kind, int, float, boolean, text],
                what,
            )?;
        }
        Ok(())
    }
}

/// Inserts `doc`. The caller holds the transaction. `sidecar` is the file of the time
/// series values, which is only recorded.
pub(crate) fn document(
    conn: &Connection,
    manifest: &Manifest,
    doc: &Value,
    strict: bool,
    sidecar: Option<&str>,
) -> Result<InsertReport> {
    if !doc.is_object() {
        return Err(invalid("the document is not an object"));
    }
    let mut insert = Insert {
        conn,
        manifest,
        strict,
        report: InsertReport::default(),
    };
    let ts = &manifest.time_series;
    let mut plans = Vec::new();
    let mut unsupported_ids = HashSet::new();
    let mut owners = Owners::new();
    for (type_name, entries) in components(doc)? {
        let ids = entries.iter().filter_map(|o| o.get("id").and_then(int_of));
        owners.extend(ids.clone().map(|id| (id, (type_name, "Component"))));
        match manifest.components.get(type_name) {
            Some(plan) => plans.push((type_name, plan, entries)),
            None => {
                unsupported_ids.extend(ids);
                insert.unsupported(type_name, entries.len(), "not a GridDB component type")?;
            }
        }
    }
    plans.sort_by_key(|&(type_name, plan, _)| (plan.rank, type_name));
    let release = &manifest.document_skeleton["schema_version"];
    if let Some(fields) = doc.as_object() {
        let known = |key: &str| manifest.document_keys.iter().any(|k| k == key);
        insert.skip_unknown("document", fields, known, "", "the document")?;
    }
    if let Some(version) = doc.get("schema_version").filter(|v| !v.is_null())
        && version != release
    {
        let reason = format!("the document is not of schema release {release}");
        insert.unsupported("schema_version", 1, &reason)?;
    }
    for (name, reason) in &manifest.unsupported_sections {
        let n = section_size(doc.get(name));
        if n > 0 {
            insert.unsupported(name, n, reason)?;
        }
    }
    insert.settings(doc)?;

    let mut attribute_types = HashMap::new();
    for row in section(doc, ATTRIBUTE_ROWS)? {
        let what = format!("{ATTRIBUTE_ROWS} row");
        let id = required_id(row, "attribute_id", &what)?;
        let kind = row
            .get("attribute_type")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid(format!("{what}: no attribute_type")))?;
        attribute_types.insert(id, kind);
    }
    let attributes = section(doc, "supplemental_attributes")?;
    for attribute in attributes {
        if let Some(id) = attribute.get("id").and_then(int_of)
            && let Some(&kind) = attribute_types.get(&id)
        {
            owners.insert(id, (kind, "SupplementalAttribute"));
        }
    }
    let all_series = section(doc, &ts.section)?;
    let derived_of = derived_sources(all_series);
    let series = insert.series_rows(all_series, ts, &unsupported_ids, &owners)?;
    if !series.is_empty() {
        // Not a fault of the document, so `strict` accepts it.
        insert
            .report
            .add_unsupported("time_series_values", series.len());
    }
    let objects = plans.iter().flat_map(|p| p.2).chain(attributes);
    insert.dangling(objects, &series, &derived_of)?;

    // Series ids move past each id that is stored, and a reference to a derived series
    // names its source, which GridDB stores instead.
    let new: Vec<i64> = series
        .iter()
        .filter_map(|r| r.get("association_id").and_then(int_of))
        .collect();
    let offset = series_offset(conn, manifest, &new, BTreeSet::new())?;
    let moves = offset != 0 || !derived_of.is_empty();
    let too_large = Cell::new(None);
    let remap = |id: i64| {
        let source = *derived_of.get(&id).unwrap_or(&id);
        source.checked_add(offset).unwrap_or_else(|| {
            too_large.set(Some(id));
            id
        })
    };
    let plans: Vec<_> = plans
        .into_iter()
        .map(|(name, plan, entries)| {
            let entries: Vec<Cow<Value>> =
                entries.iter().map(|o| remapped(o, moves, &remap)).collect();
            (name, plan, entries)
        })
        .collect();
    let attributes: Vec<Cow<Value>> = attributes
        .iter()
        .map(|o| remapped(o, moves, &remap))
        .collect();
    if let Some(id) = too_large.get() {
        return Err(invalid(format!(
            "time series reference {id}: the id is too large"
        )));
    }
    let series = series
        .into_iter()
        .map(|row| {
            let what = format!("time series association id={}", row["association_id"]);
            let mut row = row.clone();
            let id = required_id(&row, "association_id", &what)?;
            let moved = id
                .checked_add(offset)
                .ok_or_else(|| invalid(format!("{what}: the id is too large")))?;
            row["association_id"] = moved.into();
            Ok(row)
        })
        .collect::<Result<Vec<_>>>()?;

    let ids: Vec<i64> = plans
        .iter()
        .flat_map(|p| &p.2)
        .chain(&attributes)
        .filter_map(|o| o.get("id").and_then(int_of))
        .collect();
    insert.require_new_ids(&ids)?;
    seed_vocabulary(conn, manifest)?;
    for (type_name, plan, entries) in &plans {
        for object in entries {
            insert.entity(type_name, plan, object)?;
        }
    }

    let mut routed = Vec::new();
    for attribute in &attributes {
        let id = required_id(attribute, "id", "supplemental attribute")?;
        let Some(&kind) = attribute_types.get(&id) else {
            return Err(invalid(format!(
                "supplemental attribute id={id}: no association names its type"
            )));
        };
        insert.supplemental_entity(kind, id, &format!("{kind} id={id}"))?;
        routed.push((kind, id, attribute));
    }
    for (type_name, plan, entries) in &plans {
        for object in entries {
            insert.row(type_name, plan, object, "")?;
        }
    }
    for (kind, id, attribute) in routed {
        insert.supplemental_row(kind, id, attribute, false)?;
    }
    for association in &manifest.associations {
        let name = &association.section;
        for row in section(doc, name)? {
            // A row that names an object without a table is not written either.
            if names_unsupported(row, &association.references, &unsupported_ids) {
                insert.report.add_unsupported(name, 1);
                continue;
            }
            let what = format!("{name} row {row}");
            let values = parameters(&association.bindings, row, &what)?;
            execute(conn, &association.row_sql, params_from_iter(values), &what)?;
            if let Some(fields) = row.as_object() {
                let known = |field: &str| association.bindings.iter().any(|b| b.path == field);
                insert.skip_unknown(name, fields, known, "", &what)?;
            }
            insert.report.add_inserted(name);
        }
    }
    insert.new_series(&series, offset, sidecar)?;
    Ok(insert.report)
}
