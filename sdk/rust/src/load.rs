//! The changes of a database: a new version of its document, and an update of one object.
//! A new version is inserted into an empty database in memory and read back, so that both
//! sides of the comparison are in normal form.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use rusqlite::{Connection, TransactionBehavior, params, params_from_iter};
use serde_json::{Map, Value, json};

use crate::db::in_memory;
use crate::delete::{
    Graph, Scope, apply, dead_names, drop_unused_features, field_values, in_list, item,
    name_places, required_fields, row_item, series_item, stored_values,
};
use crate::encode::{canonical_json, features_hash, int_of};
use crate::error::Db;
use crate::insert::{
    self, Insert, describe, execute, invalid, parameters, remap_references, series_offset,
    series_references, upsert,
};
use crate::manifest::{Association, Component, Manifest, PLANTS, Reference as Column, manifest};
use crate::normal::normal;
use crate::read::{collect_paths, id_list, json_paths, one_object, read, reference_paths, rows};
use crate::{
    ChangeReport, Changed, Conflict, Error, FieldChange, GridDb, InsertReport, Item, Reference,
    Result, Run,
};

/// Names that the manifest does not list.
const SETTINGS: &str = "system_settings";
const FILE: &str = "time_series_storage_file";

/// How [`GridDb::load_version`] treats what differs. The default removes nothing and
/// accepts data that the database cannot store.
#[derive(Debug, Clone, Copy, Default)]
pub struct LoadOptions {
    /// Delete the objects and rows that the document lacks.
    pub remove: bool,
    /// Refuse a document with data that the database cannot store.
    pub strict: bool,
}

impl GridDb {
    /// Makes the database equal to `doc`, a whole SystemDocument. New ids are inserted,
    /// changed fields updated, equal objects not touched. Objects and rows that `doc` does
    /// not hold are listed, and with `remove` deleted.
    pub fn load_version(
        &mut self,
        doc: &Value,
        options: LoadOptions,
        run: Run,
    ) -> Result<ChangeReport> {
        let manifest = manifest()?;
        require_closed(manifest, doc)?;
        let (next, not_stored) = staged(manifest, doc, options.strict)?;
        self.change(run, |conn| {
            // The order of the statements is then free; the commit checks each key.
            conn.execute_batch("PRAGMA defer_foreign_keys = ON").db()?;
            let mut report = load(conn, manifest, next, options.remove)?;
            report.not_stored.skipped_fields = not_stored.skipped_fields;
            report.not_stored.unsupported = not_stored.unsupported;
            Ok(report)
        })
    }

    /// Replaces the given fields of one object. `null` removes an optional field.
    pub fn update(
        &mut self,
        id: i64,
        fields: &Map<String, Value>,
        run: Run,
    ) -> Result<ChangeReport> {
        let manifest = manifest()?;
        self.change(run, |conn| update(conn, manifest, id, fields))
    }

    /// One write transaction; a preview rolls it back.
    fn change(
        &mut self,
        run: Run,
        work: impl FnOnce(&Connection) -> Result<ChangeReport>,
    ) -> Result<ChangeReport> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .db()?;
        let mut report = work(&tx)?;
        if run == Run::Write {
            tx.commit().within("the change fails its commit checks")?;
            report.written = true;
        }
        Ok(report)
    }
}

/// (field, id) of each reference of an object or row to an object.
fn references_of(manifest: &Manifest, kind: &str, object: &Value) -> Vec<(String, i64)> {
    let paths: Vec<&str> = if let Some(plan) = manifest.components.get(kind) {
        reference_paths(manifest, kind, plan).collect()
    } else if let Some(plan) = manifest.associations.iter().find(|a| a.section == kind) {
        plan.references.iter().map(String::as_str).collect()
    } else if manifest.time_series.section == kind {
        let references = &manifest.time_series.references;
        references.iter().map(String::as_str).collect()
    } else {
        json_paths(manifest, kind).collect()
    };
    let mut out = Vec::new();
    for path in paths {
        let mut found = BTreeSet::new();
        collect_paths(object, std::iter::once(path), &mut found);
        let field = path.split('.').next().unwrap_or_default();
        out.extend(found.into_iter().map(|id| (field.to_owned(), id)));
    }
    out
}

/// A document holds each object that it refers to. The list names every other reference;
/// the database would name only the first. Other faults of shape are left to the insert.
fn require_closed(manifest: &Manifest, doc: &Value) -> Result<()> {
    fn list(value: Option<&Value>) -> &[Value] {
        value.and_then(Value::as_array).map_or(&[], Vec::as_slice)
    }
    let mut held = BTreeSet::new();
    let mut objects = Vec::new();
    // Sorted here and in `update`: a program can turn on `preserve_order` of serde_json.
    let components = doc.get("components").and_then(Value::as_object);
    for (kind, entries) in components.into_iter().flatten().collect::<BTreeMap<_, _>>() {
        objects.extend(list(Some(entries)).iter().map(|o| (kind.as_str(), o)));
    }
    let attribute_types: HashMap<i64, String> =
        list(doc.get("supplemental_attribute_associations"))
            .iter()
            .filter_map(|row| {
                let id = row.get("attribute_id").and_then(int_of)?;
                Some((id, row.get("attribute_type")?.as_str()?.to_owned()))
            })
            .collect();
    for attribute in list(doc.get("supplemental_attributes")) {
        let id = attribute.get("id").and_then(int_of);
        let kind = id.and_then(|id| attribute_types.get(&id));
        objects.push((kind.map_or("", String::as_str), attribute));
    }
    held.extend(
        objects
            .iter()
            .filter_map(|(_, o)| o.get("id").and_then(int_of)),
    );
    let series = &manifest.time_series.section;
    for section in manifest
        .associations
        .iter()
        .map(|a| &a.section)
        .chain([series])
    {
        objects.extend(
            list(doc.get(section))
                .iter()
                .map(|row| (section.as_str(), row)),
        );
    }
    let mut references = Vec::new();
    for (kind, object) in &objects {
        for (field, to) in references_of(manifest, kind, object) {
            if !held.contains(&to) {
                let from = Item {
                    kind: (*kind).to_owned(),
                    id: object.get("id").and_then(int_of),
                    name: object
                        .get("name")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    key: None,
                };
                references.push(Reference {
                    from,
                    field,
                    to,
                    series: None,
                });
            }
        }
    }
    if references.is_empty() {
        return Ok(());
    }
    Err(Error::Refused {
        reason: "the document refers to objects that it does not hold:".to_owned(),
        references,
    })
}

/// The content of a database, by the identity of each part.
struct Version {
    /// {id: (type, object)}
    objects: BTreeMap<i64, (String, Value)>,
    /// The rows of each association section, in the order of the manifest.
    memberships: Vec<Vec<Value>>,
    series: Vec<Value>,
    /// The document fields that are not `null`.
    fields: Map<String, Value>,
}

fn version(conn: &Connection, manifest: &Manifest) -> Result<Version> {
    let Value::Object(mut document) = read(conn, manifest, None)?.document else {
        return Err(invalid("the read gave no document"));
    };
    let mut take = |key: &str| match document.remove(key) {
        Some(Value::Array(items)) => items,
        _ => Vec::new(),
    };
    let mut found = take("supplemental_attributes");
    let memberships = manifest
        .associations
        .iter()
        .map(|a| take(&a.section))
        .collect();
    let series = take(&manifest.time_series.section);
    if let Some(Value::Object(components)) = document.remove("components") {
        for (_, list) in components {
            if let Value::Array(list) = list {
                found.extend(list);
            }
        }
    }
    let kinds: HashMap<i64, String> =
        rows(conn, "SELECT id, entity_type FROM entities", [], |row| {
            Ok((row.get(0).db()?, row.get(1).db()?))
        })?
        .into_iter()
        .collect();
    let objects = found
        .into_iter()
        .filter_map(|object| {
            let id = object.get("id").and_then(int_of)?;
            Some((id, (kinds.get(&id)?.clone(), object)))
        })
        .collect();
    let fields = manifest
        .document_fields
        .iter()
        .filter_map(|f| Some((f.clone(), document.remove(f).filter(|v| !v.is_null())?)))
        .collect();
    Ok(Version {
        objects,
        memberships,
        series,
        fields,
    })
}

/// The document as an empty database holds it, and what that database cannot store.
fn staged(manifest: &Manifest, doc: &Value, strict: bool) -> Result<(Version, InsertReport)> {
    let mut conn = in_memory()?;
    let tx = conn.transaction().db()?;
    let report = insert::document(&tx, manifest, doc, strict, None)?;
    tx.commit().within("the document fails the commit checks")?;
    Ok((version(&conn, manifest)?, report))
}

/// The fields that differ, sorted by name.
fn differences(old: &Value, new: &Value) -> Vec<FieldChange> {
    let fields = |v: &Value| v.as_object().cloned().unwrap_or_default();
    let (old, new) = (fields(old), fields(new));
    let names: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
    names
        .into_iter()
        .filter(|name| old.get(*name) != new.get(*name))
        .map(|name| FieldChange {
            field: name.clone(),
            old: old.get(name).cloned(),
            new: new.get(name).cloned(),
        })
        .collect()
}

fn name(object: &Value) -> Option<&str> {
    object.get("name").and_then(Value::as_str)
}

fn object_item(id: i64, kind: &str, object: &Value) -> Item {
    Item {
        kind: kind.to_owned(),
        id: Some(id),
        name: name(object).map(str::to_owned),
        key: None,
    }
}

/// The columns that identify a row of an association table: those of its unique index.
fn identity(conn: &Connection, table: &str) -> Result<Vec<String>> {
    let sql = "SELECT i.name FROM pragma_index_info((SELECT name FROM pragma_index_list(?1) \
               WHERE \"unique\" AND origin <> 'pk' LIMIT 1)) AS i ORDER BY i.seqno";
    let columns = rows(conn, sql, [table], |row| row.get(0).db())?;
    if columns.is_empty() {
        return Err(invalid(format!("{table}: no unique index")));
    }
    Ok(columns)
}

fn settings_item() -> Item {
    Item {
        kind: SETTINGS.to_owned(),
        id: None,
        name: None,
        key: None,
    }
}

/// The changes of the rows of one association section.
struct Rows<'a> {
    plan: &'a Association,
    /// The columns of `identity`, with the field of each.
    identity: Vec<(String, String)>,
    added: Vec<Value>,
    changed: Vec<(Value, Vec<FieldChange>)>,
    absent: Vec<Value>,
}

fn row_changes<'a>(
    conn: &Connection,
    manifest: &'a Manifest,
    old: &[Vec<Value>],
    new: Vec<Vec<Value>>,
) -> Result<Vec<Rows<'a>>> {
    let mut out = Vec::new();
    for ((plan, old), new) in manifest.associations.iter().zip(old).zip(new) {
        let identity: Vec<(String, String)> = identity(conn, &plan.section)?
            .into_iter()
            .map(|column| {
                let at = plan.columns.iter().position(|c| *c == column);
                let field = at.and_then(|at| plan.bindings.get(at)).map(|b| &b.path);
                let field = field.cloned().unwrap_or_else(|| column.clone());
                (column, field)
            })
            .collect();
        let key = |row: &Value| {
            let parts: Vec<&Value> = identity.iter().map(|(_, field)| &row[field]).collect();
            canonical_json(&json!(parts))
        };
        let mut kept: BTreeMap<String, &Value> = old.iter().map(|row| (key(row), row)).collect();
        let mut added = Vec::new();
        let mut changed = Vec::new();
        for row in new {
            match kept.remove(&key(&row)) {
                None => added.push(row),
                Some(old) if *old != row => {
                    let fields = differences(old, &row);
                    changed.push((row, fields));
                }
                Some(_) => {}
            }
        }
        let absent = kept.into_values().cloned().collect();
        out.push(Rows {
            plan,
            identity,
            added,
            changed,
            absent,
        });
    }
    Ok(out)
}

struct Series {
    added: Vec<Value>,
    changed: Vec<(i64, Value, Vec<FieldChange>)>,
    /// {id: row}
    absent: BTreeMap<i64, Value>,
    /// What the ids of the database exceed those of the document by, for a new series.
    offset: i64,
}

/// Matches the series of the document with those of the database, gives each the id that
/// it will have, and moves the references of the cost data to that id. Also returns each
/// reference of the document that would name a series that only the database holds.
fn match_series(
    conn: &Connection,
    manifest: &Manifest,
    old: &[Value],
    next: &mut Version,
    remove: bool,
) -> Result<(Series, Vec<Conflict>)> {
    // The identity of a series is the key of its report item.
    let key = |row: &Value| {
        let mut key = series_item(manifest, 0, row).key.unwrap_or_default();
        // The canonical JSON of 1 and 1.0 is one text; the hash keeps them apart, as the
        // database does.
        if let Some(features) = key.get_mut("features")
            && let Some(hash) = features.as_object().and_then(|f| features_hash(f).ok())
        {
            *features = hash.into();
        }
        canonical_json(&key)
    };
    let id = |row: &Value| row.get("association_id").and_then(int_of);
    let mut kept: BTreeMap<String, (i64, &Value)> = old
        .iter()
        .filter_map(|row| Some((key(row), (id(row)?, row))))
        .collect();
    let mut matched = Vec::new();
    for row in std::mem::take(&mut next.series) {
        let from = id(&row).ok_or_else(|| invalid("a time series association has no id"))?;
        let found = kept.remove(&key(&row));
        matched.push((from, row, found));
    }

    // The references of the document that name none of its series.
    let held: BTreeSet<i64> = matched.iter().map(|m| m.0).collect();
    let mut dangling = Vec::new();
    for (of, (kind, object)) in &next.objects {
        let mut found = Vec::new();
        series_references(object, &mut found);
        found.retain(|(_, id)| !held.contains(id));
        dangling.extend(
            found
                .into_iter()
                .map(|(field, id)| (object_item(*of, kind, object), field.to_owned(), id)),
        );
    }
    let mut stay: BTreeSet<i64> = matched.iter().filter_map(|m| Some(m.2?.0)).collect();
    if !remove {
        stay.extend(kept.values().map(|k| k.0));
    }
    let conflicts = dangling
        .iter()
        .filter(|(_, _, id)| stay.contains(id))
        .map(|(item, field, id)| Conflict {
            item: item.clone(),
            reason: format!(
                "{field} names association_id {id}, a series that the document does not hold; \
                 the database keeps another series with this id"
            ),
        })
        .collect();

    // No new series may get an id that a dangling reference names.
    let named = dangling.iter().map(|d| d.2).collect();
    let new: Vec<i64> = matched
        .iter()
        .filter(|m| m.2.is_none())
        .map(|m| m.0)
        .collect();
    let offset = series_offset(conn, manifest, &new, named)?;
    let moved = |id: i64| {
        id.checked_add(offset)
            .ok_or_else(|| invalid(format!("time series association id={id}: too large")))
    };
    let mut moves = HashMap::new();
    for (from, _, found) in &matched {
        let to = match found {
            Some((id, _)) => *id,
            None => moved(*from)?,
        };
        moves.insert(*from, to);
    }
    let remap = |id: i64| moves.get(&id).copied().unwrap_or(id);
    for (kind, object) in next.objects.values_mut() {
        remap_references(object, &remap);
        *object = normal(manifest, kind, object);
    }
    let mut series = Series {
        added: Vec::new(),
        changed: Vec::new(),
        absent: kept
            .into_values()
            .map(|(id, row)| (id, row.clone()))
            .collect(),
        offset,
    };
    for (from, mut row, old) in matched {
        let id = remap(from);
        row["association_id"] = id.into();
        match old.map(|o| o.1) {
            None => series.added.push(row),
            Some(old) if *old != row => {
                let fields = differences(old, &row);
                series.changed.push((id, row, fields));
            }
            Some(_) => {}
        }
    }
    Ok((series, conflicts))
}

/// The series that would be removed or changed must have no stored values.
fn require_no_values(conn: &Connection, manifest: &Manifest, ids: &BTreeSet<i64>) -> Result<()> {
    let stored = stored_values(conn, manifest, "t.id", id_list(Some(ids)).as_deref())?;
    if stored == 0 {
        return Ok(());
    }
    Err(Error::Refused {
        reason: format!(
            "{stored} time series with stored values would go or change; this crate cannot \
             write values"
        ),
        references: Vec::new(),
    })
}

/// The reference columns with a unique index of their own, such as the circuit of a
/// transformer: only one object can hold each target.
fn owner_columns<'a>(conn: &Connection, manifest: &'a Manifest) -> Result<Vec<&'a Column>> {
    let sql = "SELECT count(*) FROM pragma_index_list(?1) AS l WHERE l.\"unique\" \
               AND (SELECT group_concat(name) FROM pragma_index_info(l.name)) = ?2";
    let mut out = Vec::new();
    for reference in &manifest.references {
        let names = [&reference.table, &reference.column];
        if conn
            .query_row(sql, names, |row| row.get::<_, i64>(0))
            .db()?
            > 0
        {
            out.push(reference);
        }
    }
    Ok(out)
}

/// The owner columns of this type, with the target that the object holds in each.
fn owned<'a>(
    manifest: &'a Manifest,
    columns: &[&'a Column],
    kind: &str,
    object: &Value,
) -> Vec<(&'a str, i64)> {
    let Some(plan) = manifest.components.get(kind) else {
        return Vec::new();
    };
    columns
        .iter()
        .filter(|r| r.table == plan.table)
        .filter_map(|r| {
            let field = plan.field_of(&r.column)?;
            Some((r.column.as_str(), object.get(field).and_then(int_of)?))
        })
        .collect()
}

/// Each object that cannot take the place of the one in the database.
fn conflicts(
    manifest: &Manifest,
    columns: &[&Column],
    old: &Version,
    new: &Version,
    remove: bool,
) -> Vec<Conflict> {
    // A name is unique in its table, which some types share.
    let place = |kind: &str| rename_sql(manifest, kind).unwrap_or_else(|| kind.to_owned());
    let mut absent: HashMap<(String, &str), i64> = HashMap::new();
    let mut held: HashMap<i64, (&str, i64)> = HashMap::new();
    for (id, (kind, object)) in &old.objects {
        if remove || new.objects.contains_key(id) {
            continue;
        }
        if let Some(name) = name(object) {
            absent.insert((place(kind), name), *id);
        }
        for (_, target) in owned(manifest, columns, kind, object) {
            held.insert(target, (kind, *id));
        }
    }
    let mut out = Vec::new();
    for (id, (kind, object)) in &new.objects {
        for (column, target) in owned(manifest, columns, kind, object) {
            if let Some((owner, other)) = held.get(&target) {
                out.push(Conflict {
                    item: object_item(*id, kind, object),
                    reason: format!("{column} {target} belongs to {owner} id={other}, which stays"),
                });
            }
        }
        let taken = name(object).and_then(|n| Some((n, absent.get(&(place(kind), n))?)));
        match old.objects.get(id) {
            Some((other, _)) if other != kind => out.push(Conflict {
                item: object_item(*id, kind, object),
                reason: format!("the database has {other}, the document has {kind}"),
            }),
            Some((_, before)) => {
                if let Some((name, other)) = taken
                    && self::name(before) != Some(name)
                {
                    out.push(Conflict {
                        item: object_item(*id, kind, object),
                        reason: format!("the name {name} belongs to id={other}, which stays"),
                    });
                }
            }
            None => {
                if let Some((name, other)) = taken {
                    out.push(Conflict {
                        item: object_item(*id, kind, object),
                        reason: format!(
                            "the document gives the name {name} another id ({id}, not {other})"
                        ),
                    });
                }
            }
        }
    }
    out
}

/// The statement that renames an object of this type, if a column holds its name.
fn rename_sql(manifest: &Manifest, kind: &str) -> Option<String> {
    let table = match manifest.components.get(kind) {
        Some(plan) => {
            plan.column_of("name")?;
            &plan.table
        }
        None if manifest.supplemental_attributes.table_of(kind) == PLANTS => PLANTS,
        None => return None,
    };
    Some(format!("UPDATE {table} SET name = ?1 WHERE id = ?2"))
}

/// Writes a component that the database holds: its row, then its attribute rows.
fn rewrite(
    writer: &mut Insert,
    kind: &str,
    plan: &Component,
    id: i64,
    object: &Value,
) -> Result<()> {
    // The attribute rows that the manifest knows, and those that the object lacks.
    let known: Vec<&str> = plan.attributes.iter().map(|a| a.field.as_str()).collect();
    let fields: Vec<&String> = object
        .as_object()
        .into_iter()
        .flatten()
        .map(|f| f.0)
        .collect();
    let sql = "DELETE FROM attributes WHERE entity_id = ?1 AND \
               (name IN (SELECT value FROM json_each(?2)) OR \
                name NOT IN (SELECT value FROM json_each(?3)))";
    let values = params![id, json!(known).to_string(), json!(fields).to_string()];
    execute(writer.conn, sql, values, &describe(kind, object))?;
    let conflict = upsert(plan.columns.iter().map(String::as_str));
    writer.row(kind, plan, object, &conflict)
}

/// The id, type and object, and whether the database holds the object already.
type ObjectWrite<'a> = (i64, &'a str, &'a Value, bool);

fn write_object(writer: &mut Insert, (id, kind, object, changed): ObjectWrite) -> Result<()> {
    match writer.manifest.components.get(kind) {
        Some(plan) if changed => rewrite(writer, kind, plan, id, object),
        Some(plan) => writer.row(kind, plan, object, ""),
        None => writer.supplemental_row(kind, id, object, changed),
    }
}

/// Writes the objects in their order. A trigger that reads other rows can refuse one until
/// those rows are written, so a refused object stays in `pending` for the next pass. Gives
/// the first refusal of a pass that writes nothing.
fn write_objects(writer: &mut Insert, pending: &mut Vec<ObjectWrite>) -> Result<Option<Error>> {
    loop {
        let before = pending.len();
        let mut refused = None;
        let mut waiting = Vec::new();
        for &entry in pending.iter() {
            writer.conn.execute_batch("SAVEPOINT object").db()?;
            if let Err(error) = write_object(writer, entry) {
                writer.conn.execute_batch("ROLLBACK TO object").db()?;
                waiting.push(entry);
                refused.get_or_insert(error);
            }
            writer.conn.execute_batch("RELEASE object").db()?;
        }
        *pending = waiting;
        if pending.is_empty() || pending.len() == before {
            return Ok(refused);
        }
    }
}

fn load(
    conn: &Connection,
    manifest: &Manifest,
    mut next: Version,
    remove: bool,
) -> Result<ChangeReport> {
    let old = version(conn, manifest)?;
    let (series, dangling) = match_series(conn, manifest, &old.series, &mut next, remove)?;

    let columns = owner_columns(conn, manifest)?;
    let mut problems = conflicts(manifest, &columns, &old, &next, remove);
    problems.extend(dangling);
    let file = |v: &Version| v.fields.get(FILE).cloned().unwrap_or_default();
    if !remove && file(&old) != file(&next) && !series.absent.is_empty() {
        problems.push(Conflict {
            item: settings_item(),
            reason: format!(
                "{FILE}: {} series of the file {} would stay beside the file {}",
                series.absent.len(),
                file(&old),
                file(&next)
            ),
        });
    }
    if !problems.is_empty() {
        return Err(Error::Conflicts(problems));
    }
    let mut touched: BTreeSet<i64> = series.changed.iter().map(|c| c.0).collect();
    if remove {
        touched.extend(series.absent.keys());
    }
    require_no_values(conn, manifest, &touched)?;

    let mut report = ChangeReport::default();
    let memberships = row_changes(conn, manifest, &old.memberships, next.memberships)?;
    let mut added = Vec::new();
    let mut changed = Vec::new();
    for (id, (kind, object)) in &next.objects {
        match old.objects.get(id) {
            None => added.push((*id, kind.as_str(), object)),
            Some((_, before)) if before != object => {
                changed.push((*id, kind.as_str(), before, object))
            }
            Some(_) => {}
        }
    }
    let mut absent: Vec<(i64, &str, &Value)> = old
        .objects
        .iter()
        .filter(|(id, _)| !next.objects.contains_key(id))
        .map(|(id, (kind, object))| (*id, kind.as_str(), object))
        .collect();
    added.sort_by_key(|a| (a.1, a.0));
    changed.sort_by_key(|c| (c.1, c.0));
    absent.sort_by_key(|a| (a.1, a.0));

    // Names that change or go move away first, so that others can take them.
    let renamed = changed
        .iter()
        .filter(|(_, _, old, new)| name(old) != name(new))
        .map(|c| (c.0, c.1));
    let going = absent.iter().filter(|_| remove).map(|a| (a.0, a.1));
    for (id, kind) in renamed.chain(going) {
        if let Some(sql) = rename_sql(manifest, kind) {
            conn.execute(&sql, params![format!("\u{1}moves {id}"), id])
                .db()?;
        }
    }

    let temporary = free_targets(
        conn,
        manifest,
        &columns,
        &changed,
        &absent,
        &next.objects,
        remove,
    )?;

    if remove {
        for rows in &memberships {
            delete_rows(conn, rows, rows.absent.iter())?;
        }
        let ids: BTreeSet<i64> = series.absent.keys().copied().collect();
        let sql = format!(
            "DELETE FROM {} WHERE {}",
            manifest.time_series.section,
            in_list(&["id"])
        );
        conn.execute(&sql, [id_list(Some(&ids))]).db()?;
    }

    let mut writer = Insert {
        conn,
        manifest,
        strict: false,
        report: InsertReport::default(),
    };
    insert::seed_vocabulary(conn, manifest)?;
    // All entities first: a row can refer to an object that comes later.
    for &(id, kind, object) in &added {
        if let Some(plan) = manifest.components.get(kind) {
            writer.entity(kind, plan, object)?;
        } else {
            writer.supplemental_entity(kind, id, &describe(kind, object))?;
        }
    }
    // Added and changed objects together: each kind can refer to the other.
    let mut pending: Vec<ObjectWrite> = added
        .iter()
        .map(|&(id, kind, object)| (id, kind, object, false))
        .chain(
            changed
                .iter()
                .map(|&(id, kind, _, new)| (id, kind, new, true)),
        )
        .collect();
    pending.sort_by_key(|w| manifest.components.get(w.1).map(|plan| plan.rank));
    let mut refused = write_objects(&mut writer, &mut pending)?;

    report.added = added
        .iter()
        .map(|&(id, kind, object)| object_item(id, kind, object))
        .collect();
    report.changed = changed
        .iter()
        .map(|&(id, kind, old, new)| Changed {
            item: object_item(id, kind, new),
            fields: differences(old, new),
        })
        .collect();
    let gone = absent
        .iter()
        .map(|&(id, kind, object)| object_item(id, kind, object));
    if remove {
        // What the objects take with them, by the rules of the delete.
        let mut keep: BTreeSet<i64> = next.objects.keys().copied().collect();
        keep.extend(temporary);
        // An object can wait for a removed one, such as an arc for the line that it had.
        // The removed objects that refer to a waiting one go first, with the removed objects
        // that need them. The old state of the waiting one can still need the others.
        let mut blocking: BTreeSet<i64> = pending.iter().map(|w| w.0).collect();
        let mut first = Vec::new();
        loop {
            let known = first.len();
            for &(id, kind, object) in &absent {
                let refs = references_of(manifest, kind, object);
                if refs.iter().any(|(_, to)| blocking.contains(to)) && blocking.insert(id) {
                    first.push(id);
                }
            }
            if first.len() == known {
                break;
            }
        }
        let mut deleted = ChangeReport::default();
        if !first.is_empty() {
            deleted = apply(conn, manifest, &first, false, &keep)?;
            refused = write_objects(&mut writer, &mut pending)?;
        }
        let sql = "SELECT value FROM json_each(?1) WHERE value IN (SELECT id FROM entities)";
        let ids = absent.iter().map(|a| a.0).collect();
        let ids = rows(conn, sql, [id_list(Some(&ids))], |row| {
            row.get::<_, i64>(0).db()
        })?;
        let rest = apply(conn, manifest, &ids, false, &keep)?;
        deleted.removed.extend(rest.removed);
        deleted.changed.extend(rest.changed);
        if refused.is_some() {
            refused = write_objects(&mut writer, &mut pending)?;
        }
        require_kept(conn, &next.objects)?;
        report.removed = gone.collect();
        report
            .removed
            .extend(deleted.removed.into_iter().filter(|i| i.id.is_none()));
        // The first pass can change an object that the second pass removes.
        let stays = |c: &Changed| c.item.id.is_none_or(|id| !absent.iter().any(|a| a.0 == id));
        report
            .changed
            .extend(deleted.changed.into_iter().filter(stays));
    } else {
        report.absent = gone.collect();
    }
    if let Some(error) = refused {
        return Err(error);
    }

    for rows in &memberships {
        let section = &rows.plan.section;
        let item = |row: &Value| row_item(section, row.clone());
        report.added.extend(rows.added.iter().map(item));
        let list = if remove {
            &mut report.removed
        } else {
            &mut report.absent
        };
        list.extend(rows.absent.iter().map(item));
        for (row, fields) in &rows.changed {
            report.changed.push(Changed {
                item: item(row),
                fields: fields.clone(),
            });
        }
        delete_rows(conn, rows, rows.changed.iter().map(|c| &c.0))?;
        for row in rows.added.iter().chain(rows.changed.iter().map(|c| &c.0)) {
            let what = format!("{section} row {row}");
            let values = parameters(&rows.plan.bindings, row, &what)?;
            execute(conn, &rows.plan.row_sql, params_from_iter(values), &what)?;
        }
    }

    let plan = &manifest.time_series;
    let item = |row: &Value| {
        let id = row
            .get("association_id")
            .and_then(int_of)
            .unwrap_or_default();
        series_item(manifest, id, row)
    };
    writer.new_series(&series.added, series.offset, None)?;
    let changed_rows: Vec<Value> = series.changed.iter().map(|c| c.1.clone()).collect();
    writer.series(
        plan,
        &changed_rows,
        &upsert(plan.columns.iter().map(String::as_str)),
    )?;
    report.added.extend(series.added.iter().map(item));
    for (_, row, fields) in series.changed {
        report.changed.push(Changed {
            item: item(&row),
            fields,
        });
    }
    let list = if remove {
        &mut report.removed
    } else {
        &mut report.absent
    };
    list.extend(series.absent.values().map(item));
    if remove && !series.absent.is_empty() {
        drop_unused_features(conn, manifest)?;
    }

    let (before, after) = (Value::Object(old.fields), Value::Object(next.fields));
    let fields = differences(&before, &after);
    if !fields.is_empty() {
        conn.execute(&format!("DELETE FROM {SETTINGS}"), []).db()?;
        let values = parameters(&manifest.settings.bindings, &after, SETTINGS)?;
        execute(
            conn,
            &manifest.settings.row_sql,
            params_from_iter(values),
            SETTINGS,
        )?;
        report.changed.push(Changed {
            item: settings_item(),
            fields,
        });
    }
    Ok(report)
}

/// Targets move away as names do: each owner column that changes, and each one of a
/// removed object whose target another one takes, gets a number that no object has. The
/// delete of a removed transformer then keeps the circuit. Returns the numbers.
fn free_targets(
    conn: &Connection,
    manifest: &Manifest,
    columns: &[&Column],
    changed: &[(i64, &str, &Value, &Value)],
    absent: &[(i64, &str, &Value)],
    next: &BTreeMap<i64, (String, Value)>,
    remove: bool,
) -> Result<Vec<i64>> {
    let taken: BTreeSet<i64> = next
        .values()
        .flat_map(|(kind, object)| owned(manifest, columns, kind, object))
        .map(|slot| slot.1)
        .collect();
    let mut slots = Vec::new();
    for &(id, kind, old, new) in changed {
        let new = owned(manifest, columns, kind, new);
        let moved = owned(manifest, columns, kind, old).into_iter();
        slots.extend(moved.filter(|s| !new.contains(s)).map(|s| (id, kind, s.0)));
    }
    for &(id, kind, object) in absent.iter().filter(|_| remove) {
        let moved = owned(manifest, columns, kind, object).into_iter();
        slots.extend(
            moved
                .filter(|s| taken.contains(&s.1))
                .map(|s| (id, kind, s.0)),
        );
    }
    let mut free: i64 = conn
        .query_row(
            "SELECT min(0, ifnull(min(id), 0)) FROM entities",
            [],
            |row| row.get(0),
        )
        .db()?;
    // The document can hold negative ids too, and they are not in `entities` yet.
    free = free.min(next.keys().next().copied().unwrap_or(0));
    let mut used = Vec::new();
    for (id, kind, column) in slots {
        let Some(plan) = manifest.components.get(kind) else {
            continue;
        };
        free = free.saturating_sub(1);
        let sql = format!("UPDATE {} SET \"{column}\" = ?1 WHERE id = ?2", plan.table);
        conn.execute(&sql, [free, id]).db()?;
        used.push(free);
    }
    Ok(used)
}

/// The database deletes some objects with another one, for example a circuit with its
/// transformer. The document must not keep such an object.
fn require_kept(conn: &Connection, kept: &BTreeMap<i64, (String, Value)>) -> Result<()> {
    let ids: BTreeSet<i64> = kept.keys().copied().collect();
    let sql = "SELECT value FROM json_each(?1) WHERE value NOT IN (SELECT id FROM entities)";
    let lost = rows(conn, sql, [id_list(Some(&ids))], |row| {
        row.get::<_, i64>(0).db()
    })?;
    let lost: Vec<Conflict> = lost
        .iter()
        .filter_map(|id| {
            let (kind, object) = kept.get(id)?;
            Some(Conflict {
                item: object_item(*id, kind, object),
                reason: "the document keeps it, and the database deletes it with a removed object"
                    .to_owned(),
            })
        })
        .collect();
    if lost.is_empty() {
        return Ok(());
    }
    Err(Error::Conflicts(lost))
}

/// Deletes the rows of an association table that have the identity of these.
fn delete_rows<'a>(
    conn: &Connection,
    changes: &Rows,
    rows: impl Iterator<Item = &'a Value>,
) -> Result<()> {
    let tests: Vec<String> = changes
        .identity
        .iter()
        .map(|(column, _)| format!("\"{column}\" = ?"))
        .collect();
    let sql = format!(
        "DELETE FROM {} WHERE {}",
        changes.plan.section,
        tests.join(" AND ")
    );
    for row in rows {
        let values = changes.identity.iter().map(|(_, field)| {
            let value = &row[field];
            int_of(value).map_or_else(
                || rusqlite::types::Value::Text(value.as_str().unwrap_or_default().to_owned()),
                rusqlite::types::Value::Integer,
            )
        });
        execute(conn, &sql, params_from_iter(values), &changes.plan.section)?;
    }
    Ok(())
}

/// Each reference in a column names an object of the right table. A preview does not
/// commit, and the error of the database names no field.
fn require_targets(
    conn: &Connection,
    manifest: &Manifest,
    plan: &Component,
    fields: &Map<String, Value>,
    what: &str,
) -> Result<()> {
    for reference in manifest.references.iter().filter(|r| r.table == plan.table) {
        let Some(field) = plan.field_of(&reference.column) else {
            continue;
        };
        let Some(to) = fields.get(field).and_then(int_of) else {
            continue;
        };
        let sql = format!("SELECT count(*) FROM {} WHERE id = ?", reference.target);
        let found: i64 = conn.query_row(&sql, [to], |row| row.get(0)).db()?;
        if found == 0 {
            return Err(invalid(format!(
                "{what}: field '{field}': id={to} is not in {}",
                reference.target
            )));
        }
    }
    Ok(())
}

/// A rename is refused while a field holds the old name and no other object has it.
fn require_name_free(conn: &Connection, manifest: &Manifest, id: i64, old: &str) -> Result<()> {
    let places = name_places(manifest);
    let wanted = places.keys().copied().collect();
    let held = field_values(conn, manifest, &wanted, Scope::All)?;
    if held.is_empty() {
        return Ok(());
    }
    let mut graph = Graph::new(manifest);
    graph.load(conn, held.iter().map(|h| h.0).chain([id]))?;
    if !dead_names(conn, manifest, &graph, &BTreeSet::from([id]))?.contains(old) {
        return Ok(());
    }
    let mut references = Vec::new();
    for (from, kind, field, value) in held {
        let holds = places
            .get(&(kind, field))
            .into_iter()
            .flatten()
            .any(|(path, keys)| holds_name(&value, path, *keys, old));
        if holds && from != id {
            references.push(Reference {
                from: item(conn, manifest, &graph, from)?,
                field: field.to_owned(),
                to: id,
                series: None,
            });
        }
    }
    if references.is_empty() {
        return Ok(());
    }
    Err(Error::Refused {
        reason: format!("these places hold the name {old}:"),
        references,
    })
}

/// Whether the names at `path` below `node` include `name`.
fn holds_name(node: &Value, path: &[&str], keys: bool, name: &str) -> bool {
    match (path.split_first(), node) {
        (None, Value::Object(map)) if keys => map.contains_key(name),
        (None, Value::Array(items)) => items.iter().any(|v| v == name),
        (None, value) => value == name,
        (Some((&"*", rest)), Value::Array(items)) => {
            items.iter().any(|v| holds_name(v, rest, keys, name))
        }
        (Some((&"*", rest)), Value::Object(map)) => {
            map.values().any(|v| holds_name(v, rest, keys, name))
        }
        (Some((key, rest)), value) => value
            .get(key)
            .is_some_and(|v| holds_name(v, rest, keys, name)),
    }
}

fn update(
    conn: &Connection,
    manifest: &Manifest,
    id: i64,
    fields: &Map<String, Value>,
) -> Result<ChangeReport> {
    let mut graph = Graph::new(manifest);
    graph.load(conn, [id])?;
    let Some((table, kind)) = graph.entities.get(&id).cloned() else {
        return Err(Error::NotFound(vec![id]));
    };
    let old = one_object(conn, manifest, id, &kind, &table)?;
    let what = describe(&kind, &old);
    let plan = manifest.components.get(&kind);
    let known = |field: &str| match plan {
        Some(plan) => plan.has_field(field),
        None => manifest
            .supplemental_attributes
            .fields
            .get(&kind)
            .is_some_and(|known| known.iter().any(|f| f == field)),
    };
    let required = |field: &str| {
        required_fields(manifest, &kind).iter().any(|f| f == field)
            || graph
                .sites
                .iter()
                .any(|s| s.not_null && s.kind == kind && s.field == field)
    };
    let mut merged = old.as_object().cloned().unwrap_or_default();
    for (field, value) in fields.iter().collect::<BTreeMap<_, _>>() {
        if field == "id" {
            return Err(invalid(format!("{what}: the id cannot change")));
        }
        if !known(field) {
            return Err(invalid(format!("{what}: unknown field '{field}'")));
        }
        if !value.is_null() {
            merged.insert(field.clone(), value.clone());
            continue;
        }
        if required(field) {
            return Err(invalid(format!("{what}: field '{field}' is required")));
        }
        let cleared = merged.remove(field).is_some();
        let on_clear = plan.and_then(|p| p.on_clear.get(field));
        for (other, value) in on_clear.into_iter().flatten().filter(|_| cleared) {
            merged.insert(other.clone(), value.clone());
        }
    }
    let merged = Value::Object(merged);
    let new = normal(manifest, &kind, &merged);

    let mut references = Vec::new();
    for (field, to) in references_of(manifest, &kind, &merged) {
        graph.load(conn, [to])?;
        if fields.contains_key(&field) && !graph.entities.contains_key(&to) {
            let from = object_item(id, &kind, &old);
            references.push(Reference {
                from,
                field,
                to,
                series: None,
            });
        }
    }
    if !references.is_empty() {
        return Err(Error::Refused {
            reason: "the update refers to objects that the database does not hold:".to_owned(),
            references,
        });
    }
    if let Some(plan) = plan {
        require_targets(conn, manifest, plan, fields, &what)?;
    }
    if let Some(old_name) = name(&old).filter(|n| name(&new) != Some(n)) {
        require_name_free(conn, manifest, id, old_name)?;
    }

    let mut writer = Insert {
        conn,
        manifest,
        strict: false,
        report: InsertReport::default(),
    };
    // `merged`, not `new`: the insert code reports what the database cannot store.
    match plan {
        Some(plan) => rewrite(&mut writer, &kind, plan, id, &merged)?,
        None => writer.supplemental_row(&kind, id, &merged, true)?,
    }
    let mut not_stored = writer.report;
    not_stored.inserted.clear();
    let mut series = Vec::new();
    let given = Value::Object(fields.clone());
    series_references(&given, &mut series);
    let sql = format!(
        "SELECT count(*) FROM {} WHERE id = ?",
        manifest.time_series.section
    );
    for (_, series) in series {
        let found: i64 = conn.query_row(&sql, [series], |row| row.get(0)).db()?;
        if found == 0 {
            not_stored.add_unsupported("dangling_time_series_references", 1);
        }
    }

    let fields = differences(&old, &new);
    let changed = if fields.is_empty() {
        Vec::new()
    } else {
        let item = object_item(id, &kind, &new);
        vec![Changed { item, fields }]
    };
    Ok(ChangeReport {
        changed,
        not_stored,
        ..ChangeReport::default()
    })
}
