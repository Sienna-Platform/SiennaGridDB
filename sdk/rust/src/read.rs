//! The read: the database as a SystemDocument, in normal form.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use rusqlite::types::ValueRef;
use rusqlite::{Connection, Params, Row, params};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::encode::int_of;
use crate::error::Db;
use crate::manifest::{Association, Binding, Component, Encoding, Manifest, PLANTS, manifest};
use crate::normal::{normal, set, typed};
use crate::{Error, GridDb, Result};

/// The objects of a read, and all that belongs to them.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Selection {
    pub document: Value,
    /// The ids that the document refers to and does not hold.
    pub missing: BTreeSet<i64>,
}

impl GridDb {
    /// The whole database as a SystemDocument. Objects come sorted by type and id.
    pub fn read_document(&self) -> Result<Value> {
        Ok(self.select(None)?.document)
    }

    /// The objects with these ids, with their supplemental attributes, plants,
    /// memberships and time series descriptions.
    pub fn read_objects(&self, ids: &[i64]) -> Result<Selection> {
        self.select(Some(&ids.iter().copied().collect()))
    }

    fn select(&self, asked: Option<&BTreeSet<i64>>) -> Result<Selection> {
        let manifest = manifest()?;
        // One transaction: each query sees the same state, also during a write.
        let tx = self.conn.unchecked_transaction().db()?;
        read(&tx, manifest, asked)
    }
}

/// The ids as the JSON array that `json_each` reads; NULL selects all.
pub(crate) fn id_list(ids: Option<&BTreeSet<i64>>) -> Option<String> {
    ids.map(|ids| Value::from_iter(ids.iter().copied()).to_string())
}

/// `WHERE` clause: one of the columns is in the list `?1`, or `?1` is NULL.
pub(crate) fn among(columns: &[&str]) -> String {
    let tests: Vec<String> = columns
        .iter()
        .map(|c| format!("{c} IN (SELECT value FROM json_each(?1))"))
        .collect();
    format!("(?1 IS NULL OR {})", tests.join(" OR "))
}

pub(crate) fn rows<T>(
    conn: &Connection,
    sql: &str,
    parameters: impl Params,
    mut each: impl FnMut(&Row) -> Result<T>,
) -> Result<Vec<T>> {
    let mut statement = conn.prepare(sql).db()?;
    let mut found = statement.query(parameters).db()?;
    let mut out = Vec::new();
    while let Some(row) = found.next().db()? {
        out.push(each(row)?);
    }
    Ok(out)
}

/// The JSON value of a column; `None` for NULL.
pub(crate) fn decode(
    encoding: Encoding,
    value: ValueRef,
) -> std::result::Result<Option<Value>, String> {
    let text = |bytes| std::str::from_utf8(bytes).map_err(|e| e.to_string());
    let float = |f: f64| {
        serde_json::Number::from_f64(f)
            .map(Value::Number)
            .ok_or_else(|| format!("{f} is not a JSON number"))
    };
    let found = match (encoding, value) {
        (_, ValueRef::Null) => return Ok(None),
        (Encoding::Int | Encoding::Json, ValueRef::Integer(i)) => i.into(),
        (Encoding::Real, ValueRef::Integer(i)) => float(i as f64)?,
        (Encoding::Real | Encoding::Json, ValueRef::Real(f)) => float(f)?,
        // A number column is TEXT when another type stores a curve in it (`line_loss`).
        (Encoding::Real, ValueRef::Text(bytes)) => {
            float(serde_json::from_str(text(bytes)?).map_err(|e| e.to_string())?)?
        }
        (Encoding::Bool, ValueRef::Integer(i @ (0 | 1))) => (i == 1).into(),
        (Encoding::Text | Encoding::FeaturesHash, ValueRef::Text(bytes)) => text(bytes)?.into(),
        (Encoding::Json, ValueRef::Text(bytes)) => {
            serde_json::from_str(text(bytes)?).map_err(|e| e.to_string())?
        }
        (_, other) => {
            return Err(format!(
                "a value of the SQLite type {} does not fit the field",
                other.data_type()
            ));
        }
    };
    Ok(Some(found))
}

/// The object of a row whose first columns are those of the bindings.
pub(crate) fn object(row: &Row, bindings: &[Binding], what: &str) -> Result<Value> {
    let mut out = Map::new();
    for (at, binding) in bindings.iter().enumerate() {
        let value = decode(binding.encode, row.get_ref(at).db()?).map_err(|e| {
            let id = row.get::<_, i64>(0).unwrap_or_default();
            Error::Invalid(format!("{what} id={id}: {}: {e}", binding.path))
        })?;
        if let Some(value) = value {
            set(&mut out, &binding.path, value);
        }
    }
    Ok(Value::Object(out))
}

/// Adds each integer at `path` below `node`; a list at the end of the path gives each.
pub(crate) fn collect(node: &Value, path: &[&str], found: &mut BTreeSet<i64>) {
    match (path.split_first(), node) {
        (None, Value::Array(items)) => found.extend(items.iter().filter_map(int_of)),
        (None, value) => found.extend(int_of(value)),
        (Some((&"*", rest)), Value::Array(items)) => {
            items.iter().for_each(|v| collect(v, rest, found));
        }
        (Some((&"*", rest)), Value::Object(map)) => {
            map.values().for_each(|v| collect(v, rest, found));
        }
        (Some((key, rest)), value) => {
            if let Some(below) = value.get(key) {
                collect(below, rest, found);
            }
        }
    }
}

pub(crate) fn collect_paths<'a>(
    object: &Value,
    paths: impl Iterator<Item = &'a str>,
    found: &mut BTreeSet<i64>,
) {
    for path in paths {
        collect(object, &path.split('.').collect::<Vec<_>>(), found);
    }
}

/// The paths of a component's fields that hold object ids.
pub(crate) fn reference_paths<'a>(
    manifest: &'a Manifest,
    kind: &'a str,
    plan: &'a Component,
) -> impl Iterator<Item = &'a str> {
    let columns = manifest
        .references
        .iter()
        .filter(|r| r.table == plan.table)
        .filter_map(|r| plan.field_of(&r.column));
    let lists = manifest
        .list_references
        .iter()
        .filter(move |r| r.component == kind)
        .map(|r| r.field.as_str());
    columns.chain(lists).chain(json_paths(manifest, kind))
}

pub(crate) fn json_paths<'a>(
    manifest: &'a Manifest,
    kind: &'a str,
) -> impl Iterator<Item = &'a str> {
    manifest
        .json_references
        .iter()
        .filter(move |r| r.component == kind)
        .map(|r| r.path.as_str())
}

fn id_of(object: &Value) -> i64 {
    object.get("id").and_then(int_of).unwrap_or_default()
}

/// {object id: {name: value}} of the attributes table.
fn attributes(
    conn: &Connection,
    asked: Option<&str>,
) -> Result<HashMap<i64, Vec<(String, Value)>>> {
    let mut out = HashMap::<i64, Vec<(String, Value)>>::new();
    let sql = format!(
        "SELECT entity_id, name, value FROM attributes WHERE {}",
        among(&["entity_id"])
    );
    rows(conn, &sql, [asked], |row| {
        let (id, name): (i64, String) = (row.get(0).db()?, row.get(1).db()?);
        let value = decode(Encoding::Json, row.get_ref(2).db()?)
            .map_err(|e| Error::Invalid(format!("attribute of id={id}: {name}: {e}")))?;
        if let Some(value) = value.filter(|v| !v.is_null()) {
            out.entry(id).or_default().push((name, value));
        }
        Ok(())
    })?;
    Ok(out)
}

/// Adds the attribute rows of one object. A name that the manifest does not know comes
/// too, so that an insert of the result reports it.
fn add_attributes(object: &mut Value, found: Vec<(String, Value)>, integers: &[String]) {
    if let Value::Object(map) = object {
        for (name, value) in found {
            let value = typed(&value, Encoding::Json, &name, integers);
            map.entry(name).or_insert(value);
        }
    }
}

/// The paths of the integers of a supplemental attribute or plant type.
fn value_integers<'a>(manifest: &'a Manifest, kind: &str) -> &'a [String] {
    let integers = manifest.supplemental_attributes.integers.get(kind);
    integers.map_or(&[], Vec::as_slice)
}

/// {features_hash: features}
fn feature_sets(conn: &Connection) -> Result<HashMap<String, Map<String, Value>>> {
    let mut out = HashMap::<String, Map<String, Value>>::new();
    let sql = "SELECT features_hash, key, value_kind, value_int, value_float, value_bool, \
               value_str FROM feature_sets";
    rows(conn, sql, [], |row| {
        let (hash, key, kind): (String, String, String) =
            (row.get(0).db()?, row.get(1).db()?, row.get(2).db()?);
        let value = match kind.as_str() {
            "int" => Value::from(row.get::<_, i64>(3).db()?),
            "float" => Value::from(row.get::<_, f64>(4).db()?),
            "bool" => Value::from(row.get::<_, bool>(5).db()?),
            _ => Value::from(row.get::<_, String>(6).db()?),
        };
        out.entry(hash).or_default().insert(key, value);
        Ok(())
    })?;
    Ok(out)
}

/// One object in normal form. Unlike `read`, it searches by the index of one table.
pub(crate) fn one_object(
    conn: &Connection,
    manifest: &Manifest,
    id: i64,
    kind: &str,
    table: &str,
) -> Result<Value> {
    let mut extra = attributes(conn, Some(&format!("[{id}]")))?;
    let extra = extra.remove(&id).unwrap_or_default();
    let found = if let Some(plan) = manifest.components.get(kind) {
        let columns: Vec<String> = plan.columns.iter().map(|c| format!("\"{c}\"")).collect();
        let sql = format!("SELECT {} FROM {table} WHERE id = ?1", columns.join(", "));
        let found = rows(conn, &sql, [id], |row| {
            let mut found = normal(manifest, kind, &object(row, &plan.bindings, kind)?);
            add_attributes(&mut found, extra.clone(), &plan.integers);
            Ok(found)
        })?;
        found.into_iter().next()
    } else {
        let name = if table == PLANTS { "name" } else { "NULL" };
        let sql = format!("SELECT {name}, value FROM {table} WHERE id = ?1");
        let found = rows(conn, &sql, [id], |row| {
            let mut found = value_object(manifest, row, 0, id, kind)?;
            add_attributes(&mut found, extra.clone(), value_integers(manifest, kind));
            Ok(found)
        })?;
        found.into_iter().next()
    };
    found.ok_or_else(|| Error::NotFound(vec![id]))
}

/// A supplemental attribute or plant in normal form, from the columns `name` and `value`
/// that start at `at`.
fn value_object(manifest: &Manifest, row: &Row, at: usize, id: i64, kind: &str) -> Result<Value> {
    let invalid = |e: String| Error::Invalid(format!("{kind} id={id}: {e}"));
    let value = decode(Encoding::Json, row.get_ref(at + 1).db()?).map_err(invalid)?;
    let Value::Object(mut fields) = value.unwrap_or_else(|| Map::new().into()) else {
        return Err(invalid("value: not a JSON object".to_owned()));
    };
    fields.insert("id".to_owned(), id.into());
    if let Some(name) = row.get::<_, Option<String>>(at).db()? {
        fields.insert("name".to_owned(), name.into());
    }
    Ok(normal(manifest, kind, &fields.into()))
}

/// The rows of each association section that refer to one of the ids, in normal form.
pub(crate) fn memberships<'a>(
    conn: &Connection,
    manifest: &'a Manifest,
    ids: Option<&str>,
) -> Result<Vec<(&'a Association, Vec<Value>)>> {
    let mut out = Vec::new();
    for plan in &manifest.associations {
        let columns: Vec<String> = plan.columns.iter().map(|c| format!("\"{c}\"")).collect();
        let list = columns.join(", ");
        let sql = format!(
            "SELECT {list} FROM {} WHERE {} ORDER BY {list}",
            plan.section,
            among(&plan.reference_columns())
        );
        let found = rows(conn, &sql, [ids], |row| {
            let found = object(row, &plan.bindings, &plan.section)?;
            Ok(normal(manifest, &plan.section, &found))
        })?;
        out.push((plan, found));
    }
    Ok(out)
}

/// The time series rows of these owners, in normal form.
pub(crate) fn series(
    conn: &Connection,
    manifest: &Manifest,
    owners: Option<&str>,
) -> Result<Vec<Value>> {
    let plan = &manifest.time_series;
    let columns: Vec<String> = plan
        .columns
        .iter()
        .map(|c| match plan.read_columns.get(c) {
            Some(expression) => expression.clone(),
            None => format!("\"{c}\""),
        })
        .collect();
    let sql = format!(
        "SELECT {} FROM {} WHERE {} ORDER BY id",
        columns.join(", "),
        plan.section,
        among(&["owner_id"])
    );
    let features = feature_sets(conn)?;
    rows(conn, &sql, [owners], |row| {
        let mut found = object(row, &plan.bindings, &plan.section)?;
        for binding in &plan.bindings {
            if let Encoding::FeaturesHash = binding.encode {
                let hash = found.get(&binding.path).and_then(Value::as_str);
                let set = hash.and_then(|h| features.get(h)).cloned();
                found[&binding.path] = set.unwrap_or_default().into();
            }
        }
        Ok(normal(manifest, &plan.section, &found))
    })
}

pub(crate) fn read(
    conn: &Connection,
    manifest: &Manifest,
    asked: Option<&BTreeSet<i64>>,
) -> Result<Selection> {
    let asked_list = id_list(asked);
    let entities: Vec<(i64, String)> = rows(
        conn,
        &format!(
            "SELECT id, entity_type FROM entities WHERE {} ORDER BY id",
            among(&["id"])
        ),
        [&asked_list],
        |row| Ok((row.get(0).db()?, row.get(1).db()?)),
    )?;
    if let Some(asked) = asked {
        let known: BTreeSet<i64> = entities.iter().map(|e| e.0).collect();
        let unknown: Vec<i64> = asked.difference(&known).copied().collect();
        if !unknown.is_empty() {
            return Err(Error::NotFound(unknown));
        }
    }

    let mut document = manifest.document_skeleton.clone();
    let mut referred = BTreeSet::new();

    // The membership rows of the asked objects; they name the attributes to read.
    for (plan, found) in memberships(conn, manifest, asked_list.as_deref())? {
        for row in &found {
            let paths = plan.references.iter().map(String::as_str);
            collect_paths(row, paths, &mut referred);
        }
        // An optional section is there only with rows.
        if !found.is_empty() {
            document.insert(plan.section.clone(), found.into());
        }
    }

    let mut held = BTreeSet::new();
    let mut attribute_rows = attributes(conn, asked_list.as_deref())?;
    let mut components = Map::new();
    for (kind, plan) in &manifest.components {
        let columns: Vec<String> = plan.columns.iter().map(|c| format!("t.\"{c}\"")).collect();
        // The type of an object is in `entities`; types share tables.
        let sql = format!(
            "SELECT {} FROM {} t JOIN entities e ON e.id = t.id \
             WHERE e.entity_type = ?2 AND {} ORDER BY t.id",
            columns.join(", "),
            plan.table,
            among(&["t.id"])
        );
        let found = rows(conn, &sql, params![asked_list, kind], |row| {
            let found = object(row, &plan.bindings, kind)?;
            let mut found = normal(manifest, kind, &found);
            if let Some(extra) = attribute_rows.remove(&id_of(&found)) {
                add_attributes(&mut found, extra, &plan.integers);
            }
            Ok(found)
        })?;
        for one in &found {
            held.insert(id_of(one));
            collect_paths(one, reference_paths(manifest, kind, plan), &mut referred);
        }
        if !found.is_empty() {
            components.insert(kind.clone(), found.into());
        }
    }
    document.insert("components".to_owned(), components.into());

    // Attributes and plants: the asked ones, and those that a membership row names.
    // A full read has their attribute rows already: the components left them.
    let wanted: Option<BTreeSet<i64>> = asked.map(|asked| asked | &referred);
    if wanted.is_some() {
        attribute_rows = attributes(conn, id_list(wanted.as_ref()).as_deref())?;
    }
    let mut supplemental = BTreeMap::new();
    for (table, name) in [("supplemental_attributes", "NULL"), (PLANTS, "name")] {
        let sql = format!(
            "SELECT id, TYPE, {name}, value FROM {table} WHERE {}",
            among(&["id"])
        );
        rows(conn, &sql, [id_list(wanted.as_ref())], |row| {
            let (id, kind): (i64, String) = (row.get(0).db()?, row.get(1).db()?);
            let mut found = value_object(manifest, row, 2, id, &kind)?;
            if let Some(extra) = attribute_rows.remove(&id) {
                add_attributes(&mut found, extra, value_integers(manifest, &kind));
            }
            held.insert(id);
            collect_paths(&found, json_paths(manifest, &kind), &mut referred);
            supplemental.insert((kind, id), found);
            Ok(())
        })?;
    }
    let supplemental: Vec<Value> = supplemental.into_values().collect();
    document.insert("supplemental_attributes".to_owned(), supplemental.into());

    // Nothing is dropped without a word: each selected object must be in the document.
    if let Some((id, kind)) = entities.iter().find(|e| !held.contains(&e.0)) {
        return Err(Error::Invalid(format!(
            "{kind} id={id}: the object has no row that this crate reads"
        )));
    }

    let plan = &manifest.time_series;
    let owners = asked.map(|_| &held);
    let series = series(conn, manifest, id_list(owners).as_deref())?;
    for row in &series {
        let paths = plan.references.iter().map(String::as_str);
        collect_paths(row, paths, &mut referred);
    }
    if !series.is_empty() {
        document.insert(plan.section.clone(), series.into());
    }

    let plan = &manifest.settings;
    let names: Vec<&str> = plan.bindings.iter().map(|b| b.path.as_str()).collect();
    let sql = format!("SELECT {} FROM system_settings", names.join(", "));
    rows(conn, &sql, [], |row| {
        for (at, binding) in plan.bindings.iter().enumerate() {
            let value = decode(binding.encode, row.get_ref(at).db()?)
                .map_err(|e| Error::Invalid(format!("system_settings: {}: {e}", binding.path)))?;
            if let Some(value) = value {
                document.insert(binding.path.clone(), value);
            }
        }
        Ok(())
    })?;

    let missing = referred.difference(&held).copied().collect();
    Ok(Selection {
        document: document.into(),
        missing,
    })
}
