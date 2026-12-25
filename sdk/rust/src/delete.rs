//! The delete: first the whole set from the references, one round at a time; then the changes.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use rusqlite::types::ValueRef;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params, params_from_iter};
use serde_json::{Map, Value, json};

use crate::encode::{canonical_json, encode, int_of};
use crate::error::Db;
use crate::insert::{is_series_reference, series_references};
use crate::manifest::{Component, Encoding, Manifest, PLANTS, manifest};
use crate::normal::typed;
use crate::read::{among, collect, decode, id_list, memberships, rows, series};
use crate::{ChangeReport, Changed, Error, FieldChange, GridDb, Item, Reference, Result, Run};

/// Rows that no document section holds; {table: [its two id columns]}.
const CONNECTIONS: (&str, [&str; 2]) = ("hydro_reservoir_connections", ["source_id", "sink_id"]);
/// The attributes and plants; both keep their fields in the JSON column `value`.
const VALUE_TABLES: [&str; 2] = ["supplemental_attributes", PLANTS];

impl GridDb {
    /// Deletes the objects with these ids and all that belongs to them. An object that
    /// stays and needs one of them refuses the delete, or with `with_dependents` goes too.
    /// An optional reference is cleared.
    pub fn delete(&mut self, ids: &[i64], with_dependents: bool, run: Run) -> Result<ChangeReport> {
        let manifest = manifest()?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .db()?;
        // The order of the statements is then free; the commit checks each key.
        tx.execute_batch("PRAGMA defer_foreign_keys = ON").db()?;
        let mut report = apply(&tx, manifest, ids, with_dependents, &BTreeSet::new())?;
        if run == Run::Write {
            tx.commit().within("the delete fails its commit checks")?;
            report.written = true;
        }
        Ok(report)
    }
}

/// A field of one type that holds references.
pub(crate) struct Site<'a> {
    pub kind: &'a str,
    pub field: &'a str,
    /// The path below the field.
    path: Vec<&'a str>,
    /// The column is NOT NULL.
    pub not_null: bool,
    /// The referred object belongs to the one that refers to it.
    owned: bool,
}

/// One reference of one object to another.
struct Edge {
    from: i64,
    to: i64,
    site: usize,
    required: bool,
}

/// The references that a query reads: all, or those from or into a set of ids.
#[derive(Clone, Copy)]
pub(crate) enum Scope<'a> {
    All,
    From(&'a str),
    Into(&'a str),
}

impl Scope<'_> {
    /// The `WHERE` clause and its list `?1`. `id` is the column of the object, `value`
    /// the column of the reference.
    fn clause(self, id: &str, value: &str, encoding: Encoding) -> (String, Option<String>) {
        let among = "IN (SELECT value FROM json_each(?1))";
        match self {
            Scope::All => ("?1 IS NULL".to_owned(), None),
            Scope::From(ids) => (format!("{id} {among}"), Some(ids.to_owned())),
            Scope::Into(ids) => {
                let test = match encoding {
                    Encoding::Int => format!("{value} {among}"),
                    // The ids can be at any depth of the data.
                    _ => format!(
                        "EXISTS (SELECT 1 FROM json_tree({value}) AS tree WHERE tree.atom {among})"
                    ),
                };
                (test, Some(ids.to_owned()))
            }
        }
    }
}

pub(crate) struct Graph<'a> {
    manifest: &'a Manifest,
    pub(crate) sites: Vec<Site<'a>>,
    /// {(type, field): the sites}
    at_field: HashMap<(&'a str, &'a str), Vec<usize>>,
    /// {id: (table, type)} of each object that the delete has met.
    pub(crate) entities: HashMap<i64, (String, String)>,
}

/// The fields that SiennaSchemas requires of a type.
pub(crate) fn required_fields<'a>(manifest: &'a Manifest, kind: &str) -> &'a [String] {
    match manifest.components.get(kind) {
        Some(plan) => &plan.required,
        None => manifest
            .supplemental_attributes
            .required
            .get(kind)
            .map_or(&[], Vec::as_slice),
    }
}

fn sites(manifest: &Manifest) -> Vec<Site<'_>> {
    let mut out = Vec::new();
    for reference in &manifest.references {
        let (table, column) = (&reference.table, &reference.column);
        let owned = manifest
            .owned
            .iter()
            .any(|o| &o.table == table && &o.column == column);
        for (kind, plan) in manifest.components.iter().filter(|c| &c.1.table == table) {
            if let Some(field) = plan.field_of(column) {
                out.push(Site {
                    kind,
                    field,
                    path: Vec::new(),
                    not_null: reference.required,
                    owned,
                });
            }
        }
    }
    let lists = manifest
        .list_references
        .iter()
        .map(|r| (&r.component, r.field.as_str()));
    let json = manifest
        .json_references
        .iter()
        .map(|r| (&r.component, r.path.as_str()));
    for (kind, path) in lists.chain(json) {
        let mut parts = path.split('.');
        out.push(Site {
            kind,
            field: parts.next().unwrap_or_default(),
            path: parts.collect(),
            not_null: false,
            owned: false,
        });
    }
    out
}

/// (object, type, field, value) for each object in `scope` that has one of the `wanted`
/// fields. One query for each column, so that the time does not grow with the number of types.
pub(crate) fn field_values<'a>(
    conn: &Connection,
    manifest: &Manifest,
    wanted: &BTreeSet<(&'a str, &'a str)>,
    scope: Scope,
) -> Result<Vec<(i64, &'a str, &'a str, Value)>> {
    let mut columns = BTreeMap::<(&str, &str), Vec<(&str, &str, Encoding)>>::new();
    let mut attributes = BTreeSet::new();
    let mut values = BTreeSet::new();
    for &(kind, field) in wanted {
        match manifest.components.get(kind) {
            Some(plan) => match plan.column_of(field) {
                Some((column, encoding)) => columns
                    .entry((&plan.table, column))
                    .or_default()
                    .push((kind, field, encoding)),
                None => {
                    attributes.insert(field);
                }
            },
            None => {
                values.insert(kind);
            }
        }
    }
    let invalid = |kind: &str, id: i64, field: &str, e: String| {
        Error::Invalid(format!("{kind} id={id}: {field}: {e}"))
    };
    let mut out = Vec::new();
    for ((table, column), readers) in columns {
        let column = format!("t.\"{column}\"");
        // The readers of one column have the same encoding, or one of them is JSON data.
        let encoding = readers.iter().map(|r| r.2);
        let encoding = encoding
            .reduce(|a, b| if matches!(a, Encoding::Int) { b } else { a })
            .unwrap_or(Encoding::Json);
        let (clause, list) = scope.clause("t.id", &column, encoding);
        let sql = format!(
            "SELECT t.id, {column}, e.entity_type FROM {table} t JOIN entities e ON e.id = t.id \
             WHERE {column} IS NOT NULL AND {clause}"
        );
        rows(conn, &sql, [list], |row| {
            let (id, of): (i64, String) = (row.get(0).db()?, row.get(2).db()?);
            if let Some(&(kind, field, encoding)) = readers.iter().find(|r| r.0 == of) {
                let value = decode(encoding, row.get_ref(1).db()?)
                    .map_err(|e| invalid(kind, id, field, e))?;
                out.push((id, kind, field, value.unwrap_or_default()));
            }
            Ok(())
        })?;
    }
    if !attributes.is_empty() {
        let (clause, list) = scope.clause("a.entity_id", "a.value", Encoding::Json);
        let sql = format!(
            "SELECT a.entity_id, a.name, a.value, e.entity_type FROM attributes a \
             JOIN entities e ON e.id = a.entity_id \
             WHERE a.name IN (SELECT value FROM json_each(?2)) AND {clause}"
        );
        let names = json!(attributes).to_string();
        rows(conn, &sql, params![list, names], |row| {
            let (id, name, of): (i64, String, String) =
                (row.get(0).db()?, row.get(1).db()?, row.get(3).db()?);
            let found = wanted
                .iter()
                .find(|w| w.0 == of && w.1 == name && manifest.components.contains_key(w.0));
            if let Some(&(kind, field)) = found {
                let value = decode(Encoding::Json, row.get_ref(2).db()?);
                let value = value.map_err(|e| invalid(kind, id, field, e))?;
                out.push((id, kind, field, value.unwrap_or_default()));
            }
            Ok(())
        })?;
    }
    if !values.is_empty() {
        let (clause, list) = scope.clause("t.id", "t.value", Encoding::Json);
        let selects = VALUE_TABLES.map(|table| {
            format!(
                "SELECT t.id, t.value, t.TYPE FROM {table} t \
                 WHERE t.TYPE IN (SELECT value FROM json_each(?2)) AND {clause}"
            )
        });
        let sql = selects.join(" UNION ALL ");
        let types = json!(values).to_string();
        rows(conn, &sql, params![list, types], |row| {
            let (id, of): (i64, String) = (row.get(0).db()?, row.get(2).db()?);
            let object = decode(Encoding::Json, row.get_ref(1).db()?);
            let object = object.map_err(|e| invalid(&of, id, "value", e))?;
            for &(kind, field) in wanted.iter().filter(|w| w.0 == of) {
                if let Some(value) = object.as_ref().and_then(|o| o.get(field)) {
                    out.push((id, kind, field, value.clone()));
                }
            }
            Ok(())
        })?;
    }
    Ok(out)
}

impl<'a> Graph<'a> {
    pub(crate) fn new(manifest: &'a Manifest) -> Self {
        let sites = sites(manifest);
        let mut at_field = HashMap::<(&str, &str), Vec<usize>>::new();
        for (at, site) in sites.iter().enumerate() {
            at_field
                .entry((site.kind, site.field))
                .or_default()
                .push(at);
        }
        Graph {
            manifest,
            sites,
            at_field,
            entities: HashMap::new(),
        }
    }

    /// Reads the table and type of these ids. An id that does not exist stays unknown.
    pub(crate) fn load(
        &mut self,
        conn: &Connection,
        ids: impl IntoIterator<Item = i64>,
    ) -> Result<()> {
        let new: BTreeSet<i64> = ids
            .into_iter()
            .filter(|id| !self.entities.contains_key(id))
            .collect();
        if new.is_empty() {
            return Ok(());
        }
        let sql = format!(
            "SELECT id, entity_table, entity_type FROM entities WHERE {}",
            in_list(&["id"])
        );
        rows(conn, &sql, [id_list(Some(&new))], |row| {
            self.entities
                .insert(row.get(0).db()?, (row.get(1).db()?, row.get(2).db()?));
            Ok(())
        })?;
        Ok(())
    }

    /// The references from the objects `ids`, or into them.
    fn edges(&mut self, conn: &Connection, ids: &BTreeSet<i64>, into: bool) -> Result<Vec<Edge>> {
        let list = id_list(Some(ids)).unwrap_or_default();
        let scope = if into {
            Scope::Into(&list)
        } else {
            Scope::From(&list)
        };
        let wanted = self.at_field.keys().copied().collect();
        let mut edges = Vec::new();
        for (from, kind, field, value) in field_values(conn, self.manifest, &wanted, scope)? {
            let required = required_fields(self.manifest, kind)
                .iter()
                .any(|f| f == field);
            for &at in self.at_field.get(&(kind, field)).into_iter().flatten() {
                let Some(site) = self.sites.get(at) else {
                    continue;
                };
                let mut found = BTreeSet::new();
                collect(&value, &site.path, &mut found);
                // A value that refers into the set can also hold other ids.
                if into {
                    found.retain(|to| ids.contains(to));
                }
                // An id in a list or in JSON data is taken out; a field that is one id is not.
                let whole = site.path.is_empty() && !value.is_array();
                edges.extend(found.into_iter().map(|to| Edge {
                    from,
                    to,
                    site: at,
                    required: whole && (required || site.not_null),
                }));
            }
        }
        self.load(conn, edges.iter().flat_map(|e| [e.from, e.to]))?;
        Ok(edges)
    }

    /// The rank of a shared object; an object uses those of a higher rank.
    fn rank(&self, id: i64) -> Option<usize> {
        let table = &self.entities.get(&id)?.0;
        self.manifest.shared.iter().position(|s| s == table)
    }

    /// (user, shared object) of each association row that holds one of `ids`.
    fn member_uses(&mut self, conn: &Connection, ids: &BTreeSet<i64>) -> Result<Vec<(i64, i64)>> {
        let list = id_list(Some(ids));
        let mut members = Vec::new();
        for plan in &self.manifest.associations {
            let columns = plan.reference_columns();
            let sql = format!(
                "SELECT {} FROM {} WHERE {}",
                columns.join(", "),
                plan.section,
                in_list(&columns)
            );
            members.extend(rows(conn, &sql, [&list], |row| {
                (0..columns.len())
                    .map(|at| row.get::<_, i64>(at).db())
                    .collect::<Result<Vec<_>>>()
            })?);
        }
        self.load(conn, members.iter().flatten().copied())?;
        let mut uses = Vec::new();
        for row in &members {
            for &target in row {
                let Some(rank) = self.rank(target) else {
                    continue;
                };
                for &user in row {
                    if user != target && self.rank(user).is_none_or(|r| r < rank) {
                        uses.push((user, target));
                    }
                }
            }
        }
        Ok(uses)
    }

    /// Adds `new` and all that goes with it to `gone`, one round at a time.
    fn close(
        &mut self,
        conn: &Connection,
        gone: &mut BTreeSet<i64>,
        mut new: BTreeSet<i64>,
        with_dependents: bool,
        keep: &BTreeSet<i64>,
    ) -> Result<()> {
        loop {
            new.retain(|id| !gone.contains(id) && !keep.contains(id));
            if new.is_empty() {
                return Ok(());
            }
            gone.extend(&new);
            self.load(conn, new.iter().copied())?;
            let mut next = BTreeSet::new();
            let mut shared = BTreeSet::new();
            for edge in self.edges(conn, &new, false)? {
                if self.sites.get(edge.site).is_some_and(|s| s.owned) {
                    next.insert(edge.to);
                }
                if self.rank(edge.to).is_some() {
                    shared.insert(edge.to);
                }
            }
            if with_dependents {
                let incoming = self.edges(conn, &new, true)?;
                next.extend(incoming.iter().filter(|e| e.required).map(|e| e.from));
            }
            // A shared object goes with its last user.
            let uses = self.member_uses(conn, &new)?;
            shared.extend(uses.iter().filter(|u| new.contains(&u.0)).map(|u| u.1));
            shared.retain(|id| !gone.contains(id));
            if !shared.is_empty() {
                let mut users = self.member_uses(conn, &shared)?;
                users.extend(
                    self.edges(conn, &shared, true)?
                        .iter()
                        .map(|e| (e.from, e.to)),
                );
                let kept: BTreeSet<i64> = users
                    .iter()
                    .filter(|(user, _)| !gone.contains(user))
                    .map(|u| u.1)
                    .collect();
                next.extend(shared.difference(&kept));
            }
            new = next;
        }
    }
}

fn name_of(
    conn: &Connection,
    manifest: &Manifest,
    id: i64,
    table: &str,
    kind: &str,
) -> Result<Option<String>> {
    let sql = match manifest.components.get(kind) {
        Some(plan) if plan.column_of("name").is_none() => return Ok(None),
        Some(plan) => format!("SELECT name FROM {} WHERE id = ?", plan.table),
        None if table == PLANTS => "SELECT name FROM plants WHERE id = ?".to_owned(),
        None => format!("SELECT value ->> 'name' FROM {table} WHERE id = ?"),
    };
    let mut statement = conn.prepare_cached(&sql).db()?;
    let name = statement
        .query_row([id], |row| row.get(0))
        .optional()
        .db()?;
    Ok(name.flatten())
}

pub(crate) fn item(conn: &Connection, manifest: &Manifest, graph: &Graph, id: i64) -> Result<Item> {
    let (table, kind) = graph
        .entities
        .get(&id)
        .ok_or_else(|| Error::NotFound(vec![id]))?;
    Ok(Item {
        kind: kind.clone(),
        id: Some(id),
        name: name_of(conn, manifest, id, table, kind)?,
        key: None,
    })
}

/// (object, field, series) for each reference in data to one of the removed series. Only
/// the text that can hold such a reference is parsed.
fn referrers(
    conn: &Connection,
    manifest: &Manifest,
    removed: &BTreeMap<i64, Value>,
) -> Result<Vec<(i64, String, i64)>> {
    if removed.is_empty() {
        return Ok(Vec::new());
    }
    // (table, id column, field expression, value column)
    let mut places = BTreeSet::new();
    for plan in manifest.components.values() {
        for (column, binding) in plan.columns.iter().zip(&plan.bindings) {
            if matches!(binding.encode, Encoding::Json) || is_series_reference(&binding.path) {
                let field = format!("'{}'", binding.path);
                places.insert((plan.table.as_str(), "id", field, format!("\"{column}\"")));
            }
        }
    }
    places.insert(("attributes", "entity_id", "name".into(), "value".into()));
    for table in VALUE_TABLES {
        places.insert((table, "id", "''".into(), "value".into()));
    }
    let mut out = Vec::new();
    for (table, id, field, value) in places {
        let sql = format!(
            "SELECT {id}, {field}, {value} FROM {table} WHERE \
             instr({value}, 'association_id') > 0 OR instr({field}, 'association_id') > 0"
        );
        rows(conn, &sql, [], |row| {
            let (from, field): (i64, String) = (row.get(0).db()?, row.get(1).db()?);
            let data = decode(Encoding::Json, row.get_ref(2).db()?)
                .map_err(|e| Error::Invalid(format!("id={from}: {field}: {e}")))?;
            let data = data.unwrap_or_default();
            // An empty field name: the data is the object itself.
            let object = if field.is_empty() {
                data
            } else {
                json!({ &field: data })
            };
            let mut found = Vec::new();
            series_references(&object, &mut found);
            for (key, series) in found {
                if removed.contains_key(&series) {
                    let field = if field.is_empty() { key } else { &field };
                    out.push((from, field.to_owned(), series));
                }
            }
            Ok(())
        })?;
    }
    Ok(out)
}

/// `WHERE` clause: one of the columns is in the list `?1`. Unlike `among`, a NULL list
/// selects nothing, and an index of the column is of use.
pub(crate) fn in_list(columns: &[&str]) -> String {
    let tests: Vec<String> = columns
        .iter()
        .map(|c| format!("{c} IN (SELECT value FROM json_each(?1))"))
        .collect();
    tests.join(" OR ")
}

/// The number of series with stored values among those whose `column` is in `ids`.
pub(crate) fn stored_values(
    conn: &Connection,
    manifest: &Manifest,
    column: &str,
    ids: Option<&str>,
) -> Result<i64> {
    let sql = format!(
        "SELECT count(*) FROM {} t JOIN time_series_stores s ON s.id = t.store_id \
         WHERE s.values_prefix IS NOT NULL AND {}",
        manifest.time_series.section,
        in_list(&[column])
    );
    conn.query_row(&sql, [ids], |row| row.get(0)).db()
}

/// Deletes each feature set that no series uses.
pub(crate) fn drop_unused_features(conn: &Connection, manifest: &Manifest) -> Result<()> {
    let sql = format!(
        "DELETE FROM feature_sets WHERE features_hash NOT IN (SELECT features_hash FROM {})",
        manifest.time_series.section
    );
    conn.execute(&sql, []).db()?;
    Ok(())
}

/// Removes the series of these owners. Returns {series id: its row}.
fn remove_series(
    conn: &Connection,
    manifest: &Manifest,
    owners: &BTreeSet<i64>,
) -> Result<BTreeMap<i64, Value>> {
    let owners = id_list(Some(owners));
    let section = &manifest.time_series.section;
    let stored = stored_values(conn, manifest, "t.owner_id", owners.as_deref())?;
    if stored > 0 {
        return Err(Error::Refused {
            reason: format!(
                "{stored} time series with stored values would go; this crate cannot remove values"
            ),
            references: Vec::new(),
        });
    }
    let found = series(conn, manifest, owners.as_deref())?;
    let sql = format!("DELETE FROM {section} WHERE {}", in_list(&["owner_id"]));
    conn.execute(&sql, [&owners]).db()?;
    Ok(found
        .into_iter()
        .filter_map(|row| Some((int_of(row.get("association_id")?)?, row)))
        .collect())
}

/// What `prune` takes out: values that the test names, or the name keys of a map.
#[derive(Clone, Copy)]
enum Dead<'a> {
    Values(&'a dyn Fn(&Value) -> bool),
    Keys(&'a BTreeSet<String>),
}

/// Takes each dead value out of `node`, along `path`. A list loses the item that holds it.
/// Returns whether `node` itself is to be taken out.
fn prune(node: &mut Value, path: &[&str], dead: Dead) -> bool {
    match (path.split_first(), node) {
        (None, node) => match (dead, node) {
            (Dead::Values(dead), Value::Array(items)) => items.retain(|v| !dead(v)),
            (Dead::Values(dead), value) => return dead(value),
            (Dead::Keys(names), Value::Object(map)) => map.retain(|key, _| !names.contains(key)),
            (Dead::Keys(_), _) => {}
        },
        (Some((&"*", rest)), Value::Array(items)) => items.retain_mut(|v| !prune(v, rest, dead)),
        (Some((&"*", rest)), Value::Object(map)) => map.retain(|_, v| !prune(v, rest, dead)),
        (Some((key, rest)), value) => {
            return value.get_mut(key).is_some_and(|v| prune(v, rest, dead));
        }
    }
    false
}

/// What a kept object loses from one field.
#[derive(Default)]
struct Loss<'a> {
    id_paths: Vec<&'a [&'a str]>,
    /// (path, whether the names are the keys of a map)
    name_paths: Vec<(Vec<&'a str>, bool)>,
}

/// {(object, field): loss}
type Losses<'a> = BTreeMap<(i64, &'a str), Loss<'a>>;

/// The names that only deleted objects have.
pub(crate) fn dead_names(
    conn: &Connection,
    manifest: &Manifest,
    graph: &Graph,
    gone: &BTreeSet<i64>,
) -> Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for id in gone {
        names.extend(item(conn, manifest, graph, *id)?.name);
    }
    if names.is_empty() {
        return Ok(names);
    }
    let tables: BTreeSet<&str> = manifest
        .components
        .values()
        .filter(|plan| plan.column_of("name").is_some())
        .map(|plan| plan.table.as_str())
        .collect();
    let mut selects: Vec<String> = tables
        .iter()
        .map(|table| format!("SELECT id, name FROM {table}"))
        .collect();
    selects.push("SELECT id, name FROM plants".to_owned());
    selects.push("SELECT id, value ->> 'name' AS name FROM supplemental_attributes".to_owned());
    let list = json!(names).to_string();
    for select in selects {
        let sql = format!(
            "SELECT id, name FROM ({select}) WHERE name IN (SELECT value FROM json_each(?1))"
        );
        let found: Vec<(i64, String)> = rows(conn, &sql, [&list], |row| {
            Ok((row.get(0).db()?, row.get(1).db()?))
        })?;
        for (id, name) in found {
            if !gone.contains(&id) {
                names.remove(&name);
            }
        }
    }
    Ok(names)
}

/// Writes one field of a component; `None` clears it.
fn write_field(
    conn: &Connection,
    plan: &Component,
    id: i64,
    field: &str,
    value: Option<&Value>,
) -> Result<()> {
    if let Some((column, encoding)) = plan.column_of(field) {
        let value = encode(encoding, value)
            .map_err(|e| Error::Invalid(format!("id={id}: {field}: {e}")))?;
        let sql = format!("UPDATE {} SET \"{column}\" = ?1 WHERE id = ?2", plan.table);
        conn.execute(&sql, params![value, id]).db()?;
    } else if let Some(value) = value {
        let sql = "UPDATE attributes SET value = ?3 WHERE entity_id = ?1 AND name = ?2";
        conn.execute(sql, params![id, field, canonical_json(value)])
            .db()?;
    } else {
        let sql = "DELETE FROM attributes WHERE entity_id = ?1 AND name = ?2";
        conn.execute(sql, params![id, field]).db()?;
    }
    Ok(())
}

/// The stored value of one field of a component, in normal form.
fn component_field(
    conn: &Connection,
    plan: &Component,
    id: i64,
    field: &str,
) -> Result<Option<Value>> {
    let (sql, encoding, parameters) = match plan.column_of(field) {
        Some((column, encoding)) => (
            format!("SELECT \"{column}\" FROM {} WHERE id = ?1", plan.table),
            encoding,
            vec![id.to_string()],
        ),
        None => (
            "SELECT value FROM attributes WHERE entity_id = ?1 AND name = ?2".to_owned(),
            Encoding::Json,
            vec![id.to_string(), field.to_owned()],
        ),
    };
    let found = rows(conn, &sql, params_from_iter(parameters), |row| {
        let value: ValueRef = row.get_ref(0).db()?;
        decode(encoding, value).map_err(|e| Error::Invalid(format!("id={id}: {field}: {e}")))
    })?;
    let value = found.into_iter().next().flatten();
    Ok(value.map(|v| typed(&v, encoding, field, &plan.integers)))
}

/// Takes the deleted ids and names out of the objects that stay.
fn edit(
    conn: &Connection,
    manifest: &Manifest,
    graph: &Graph,
    losses: Losses,
    gone: &BTreeSet<i64>,
    names: &BTreeSet<String>,
) -> Result<Vec<Changed>> {
    let dead_id = |v: &Value| int_of(v).is_some_and(|id| gone.contains(&id));
    let dead_name = |v: &Value| v.as_str().is_some_and(|name| names.contains(name));
    let without = |old: &Value, loss: &Loss| {
        let mut new = old.clone();
        let mut cleared = false;
        for path in &loss.id_paths {
            cleared |= prune(&mut new, path, Dead::Values(&dead_id));
        }
        for (path, keys) in &loss.name_paths {
            let dead = if *keys {
                Dead::Keys(names)
            } else {
                Dead::Values(&dead_name)
            };
            cleared |= prune(&mut new, path, dead);
        }
        (!cleared).then_some(new)
    };

    let mut changed = BTreeMap::<(String, i64), Vec<FieldChange>>::new();
    for ((id, field), loss) in losses {
        let (table, kind) = graph
            .entities
            .get(&id)
            .ok_or_else(|| Error::NotFound(vec![id]))?;
        let mut fields = Vec::new();
        if let Some(plan) = manifest.components.get(kind) {
            let Some(old) = component_field(conn, plan, id, field)? else {
                continue;
            };
            let new =
                without(&old, &loss).map(|v| typed(&v, Encoding::Json, field, &plan.integers));
            if new.as_ref() == Some(&old) {
                continue;
            }
            write_field(conn, plan, id, field, new.as_ref())?;
            if new.is_none() {
                for (other, value) in plan.on_clear.get(field).into_iter().flatten() {
                    let old = component_field(conn, plan, id, other)?;
                    write_field(conn, plan, id, other, Some(value))?;
                    fields.push(FieldChange {
                        field: other.clone(),
                        old,
                        new: Some(value.clone()),
                    });
                }
            }
            fields.push(FieldChange {
                field: field.to_owned(),
                old: Some(old),
                new,
            });
        } else {
            let sql = format!("SELECT value FROM {table} WHERE id = ?");
            let text: String = conn.query_row(&sql, [id], |row| row.get(0)).db()?;
            let mut value: Map<String, Value> = serde_json::from_str(&text)
                .map_err(|e| Error::Invalid(format!("{kind} id={id}: value: {e}")))?;
            let Some(old) = value.get(field).cloned() else {
                continue;
            };
            let new = without(&old, &loss);
            if new.as_ref() == Some(&old) {
                continue;
            }
            match &new {
                Some(new) => value.insert(field.to_owned(), new.clone()),
                None => value.remove(field),
            };
            let sql = format!("UPDATE {table} SET value = ?1 WHERE id = ?2");
            conn.execute(&sql, params![canonical_json(&Value::Object(value)), id])
                .db()?;
            let integers = manifest.supplemental_attributes.integers.get(kind);
            let integers = integers.map_or(&[][..], Vec::as_slice);
            let normal = |v: Value| typed(&v, Encoding::Json, field, integers);
            fields.push(FieldChange {
                field: field.to_owned(),
                old: Some(normal(old)),
                new: new.map(normal),
            });
        }
        changed
            .entry((kind.clone(), id))
            .or_default()
            .extend(fields);
    }
    changed
        .into_iter()
        .map(|((_, id), mut fields)| {
            fields.sort_by(|a, b| a.field.cmp(&b.field));
            Ok(Changed {
                item: item(conn, manifest, graph, id)?,
                fields,
            })
        })
        .collect()
}

pub(crate) fn row_item(kind: &str, key: Value) -> Item {
    Item {
        kind: kind.to_owned(),
        id: None,
        name: None,
        key: Some(key),
    }
}

pub(crate) fn series_item(manifest: &Manifest, id: i64, row: &Value) -> Item {
    let fields = [
        "owner_id",
        "owner_category",
        "time_series_type",
        "name",
        "resolution",
        "interval",
        "features",
    ];
    let key: Map<String, Value> = fields
        .iter()
        .filter_map(|f| Some(((*f).to_owned(), row.get(f)?.clone())))
        .collect();
    Item {
        id: Some(id),
        name: row.get("name").and_then(Value::as_str).map(str::to_owned),
        ..row_item(&manifest.time_series.section, key.into())
    }
}

/// {(type, field): [(path below the field, whether the names are the keys of a map)]}
pub(crate) type NamePlaces<'a> = HashMap<(&'a str, &'a str), Vec<(Vec<&'a str>, bool)>>;

/// The fields that name an object and do not hold its id.
pub(crate) fn name_places(manifest: &Manifest) -> NamePlaces<'_> {
    let mut places = NamePlaces::new();
    for place in &manifest.name_references {
        let mut parts = place.path.split('.');
        let field = parts.next().unwrap_or_default();
        let at = places.entry((&place.component, field)).or_default();
        at.push((parts.collect(), place.names == "keys"));
    }
    places
}

pub(crate) fn apply(
    conn: &Connection,
    manifest: &Manifest,
    ids: &[i64],
    with_dependents: bool,
    keep: &BTreeSet<i64>,
) -> Result<ChangeReport> {
    let mut graph = Graph::new(manifest);
    let asked: BTreeSet<i64> = ids.iter().copied().collect();
    graph.load(conn, asked.iter().copied())?;
    let unknown: Vec<i64> = asked
        .iter()
        .filter(|id| !graph.entities.contains_key(id))
        .copied()
        .collect();
    if !unknown.is_empty() {
        return Err(Error::NotFound(unknown));
    }
    let mut gone = BTreeSet::new();
    graph.close(conn, &mut gone, asked, with_dependents, keep)?;

    // Cost data names series. Only the database sees those references, so the series of
    // the set go first, and what then dangles needs an object of the set.
    let mut removed_series = BTreeMap::new();
    let lost = loop {
        removed_series.extend(remove_series(conn, manifest, &gone)?);
        let mut lost = referrers(conn, manifest, &removed_series)?;
        lost.retain(|(from, _, _)| !gone.contains(from));
        if lost.is_empty() || !with_dependents {
            break lost;
        }
        let from = lost.iter().map(|l| l.0).collect();
        let before = gone.len();
        graph.close(conn, &mut gone, from, with_dependents, keep)?;
        // Only kept objects are left: the refusal below names them.
        if gone.len() == before {
            break lost;
        }
    };
    graph.load(conn, lost.iter().map(|l| l.0))?;
    let incoming = graph.edges(conn, &gone, true)?;

    let mut references = Vec::new();
    for edge in &incoming {
        if edge.required && !gone.contains(&edge.from) {
            let field = graph.sites.get(edge.site).map_or("", |s| s.field);
            references.push((edge.from, field.to_owned(), edge.to, None));
        }
    }
    for (from, field, series) in lost {
        let owner = removed_series.get(&series).and_then(|r| r.get("owner_id"));
        let owner = owner.and_then(int_of).unwrap_or_default();
        references.push((from, field, owner, Some(series)));
    }
    if !references.is_empty() {
        references.sort();
        references.dedup();
        let references = references
            .into_iter()
            .map(|(from, field, to, series)| {
                let from = item(conn, manifest, &graph, from)?;
                let series = series.and_then(|id| {
                    let row = removed_series.get(&id)?;
                    Some(series_item(manifest, id, row))
                });
                Ok(Reference {
                    from,
                    field,
                    to,
                    series,
                })
            })
            .collect::<Result<_>>()?;
        return Err(Error::Refused {
            reason: "objects that stay need what the delete removes:".to_owned(),
            references,
        });
    }

    // The report names all that goes, before anything goes.
    let mut removed = gone
        .iter()
        .map(|id| item(conn, manifest, &graph, *id))
        .collect::<Result<Vec<_>>>()?;
    removed.sort_by(|a, b| (&a.kind, a.id).cmp(&(&b.kind, b.id)));
    let gone_list = id_list(Some(&gone));
    let mut statements = Vec::new();
    for (plan, found) in memberships(conn, manifest, gone_list.as_deref())? {
        removed.extend(found.into_iter().map(|row| row_item(&plan.section, row)));
        statements.push((plan.section.as_str(), plan.reference_columns()));
    }
    let (table, [source, sink]) = CONNECTIONS;
    let sql = format!(
        "SELECT {source}, {sink} FROM {table} WHERE {} ORDER BY 1, 2",
        among(&[source, sink])
    );
    removed.extend(rows(conn, &sql, [&gone_list], |row| {
        let (a, b): (i64, i64) = (row.get(0).db()?, row.get(1).db()?);
        Ok(row_item(table, json!({source: a, sink: b})))
    })?);
    statements.push((table, vec![source, sink]));
    let series_rows = removed_series.iter();
    removed.extend(series_rows.map(|(id, row)| series_item(manifest, *id, row)));

    let places = name_places(manifest);
    let wanted = places.keys().copied().collect();
    let mut named = field_values(conn, manifest, &wanted, Scope::All)?;
    named.retain(|f| !gone.contains(&f.0));
    // The search for dead names reads each name, so it runs only if an object holds names.
    let names = if named.is_empty() {
        BTreeSet::new()
    } else {
        dead_names(conn, manifest, &graph, &gone)?
    };
    graph.load(conn, named.iter().map(|f| f.0))?;

    let mut losses = Losses::new();
    for edge in &incoming {
        if !gone.contains(&edge.from)
            && let Some(site) = graph.sites.get(edge.site)
        {
            let loss = losses.entry((edge.from, site.field)).or_default();
            loss.id_paths.push(&site.path);
        }
    }
    if !names.is_empty() {
        for (id, kind, field, _) in named {
            let loss = losses.entry((id, field)).or_default();
            let found = places.get(&(kind, field)).into_iter().flatten();
            loss.name_paths.extend(found.cloned());
        }
    }
    let changed = edit(conn, manifest, &graph, losses, &gone, &names)?;

    // The attribute rows go first: a trigger guards each object that a list names.
    statements.insert(0, ("attributes", vec!["entity_id"]));
    statements.push(("entities", vec!["id"]));
    for (table, columns) in statements {
        let sql = format!("DELETE FROM {table} WHERE {}", in_list(&columns));
        conn.execute(&sql, [&gone_list]).db()?;
    }
    if !removed_series.is_empty() {
        drop_unused_features(conn, manifest)?;
    }
    Ok(ChangeReport {
        removed,
        changed,
        ..ChangeReport::default()
    })
}

#[cfg(test)]
#[path = "../tests/unit/apply_loop.rs"]
mod tests;
