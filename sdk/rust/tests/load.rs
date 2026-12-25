mod common;

use std::path::{Path, PathBuf};
use std::time::Instant;

use common::*;
use rusqlite::Connection;
use serde_json::{Map, Value, json};
use sienna_griddb_tools::{ChangeReport, Error, GridDb, Item, LoadOptions, Run};

fn removing(remove: bool) -> LoadOptions {
    LoadOptions {
        remove,
        ..LoadOptions::default()
    }
}

fn load(db: &mut GridDb, doc: &Value, remove: bool) -> ChangeReport {
    db.load_version(doc, removing(remove), Run::Write).unwrap()
}

fn fields(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

fn update(db: &mut GridDb, id: i64, value: Value) -> ChangeReport {
    db.update(id, &fields(value), Run::Write).unwrap()
}

/// The message of a refused change, after a check that nothing changed.
fn refused(
    db: &mut GridDb,
    path: &Path,
    change: impl Fn(&mut GridDb) -> sienna_griddb_tools::Result<ChangeReport>,
) -> String {
    let before = dump(path);
    let message = change(db).unwrap_err().to_string();
    assert_eq!(dump(path), before, "{message}");
    message
}

fn refused_load(db: &mut GridDb, path: &Path, doc: &Value, remove: bool) -> String {
    refused(db, path, |db| {
        db.load_version(doc, removing(remove), Run::Write)
    })
}

fn refused_update(db: &mut GridDb, path: &Path, id: i64, value: Value) -> String {
    let value = fields(value);
    refused(db, path, |db| db.update(id, &value, Run::Write))
}

fn list<'a>(doc: &'a mut Value, kind: &str) -> &'a mut Vec<Value> {
    doc["components"][kind].as_array_mut().unwrap()
}

fn assert_empty(report: &ChangeReport) {
    assert!(
        report.added.is_empty()
            && report.changed.is_empty()
            && report.removed.is_empty()
            && report.absent.is_empty(),
        "{report:?}"
    );
}

/// (kind, id, field, old, new) of each changed field.
fn changes(report: &ChangeReport) -> Vec<(String, Option<i64>, String, Value, Value)> {
    let mut out = Vec::new();
    for changed in &report.changed {
        for f in &changed.fields {
            let value = |v: &Option<Value>| v.clone().unwrap_or_default();
            out.push((
                changed.item.kind.clone(),
                changed.item.id,
                f.field.clone(),
                value(&f.old),
                value(&f.new),
            ));
        }
    }
    out
}

/// No broken reference is left, and the database gives what a new one of `doc` gives.
fn check(path: &Path, db: &GridDb, doc: &Value) {
    let conn = Connection::open(path).unwrap();
    for sql in [
        "SELECT count(*) FROM pragma_foreign_key_check",
        "SELECT count(*) FROM dangling_time_series_references",
        "SELECT count(*) FROM feature_sets WHERE features_hash NOT IN \
         (SELECT features_hash FROM time_series_associations)",
    ] {
        let n: i64 = conn.query_row(sql, [], |row| row.get(0)).unwrap();
        assert_eq!(n, 0, "{sql}");
    }
    let (_dir, new_path, new) = inserted(doc);
    // A removed series leaves the empty row of its file. Only such a row is not compared.
    let rows = |path: &Path| {
        let mut dump = dump(path);
        let conn = Connection::open(path).unwrap();
        let mut unused = conn
            .prepare(
                "SELECT json_array(id_offset, sidecar, values_prefix) FROM time_series_stores s \
                 WHERE NOT EXISTS (SELECT 1 FROM time_series_associations WHERE store_id = s.id)",
            )
            .unwrap();
        let stores = dump["time_series_stores"]["rows"].as_array_mut().unwrap();
        for row in unused.query_map([], |row| row.get::<_, String>(0)).unwrap() {
            let row: Value = serde_json::from_str(&row.unwrap()).unwrap();
            let at = stores.iter().position(|store| *store == row).unwrap();
            stores.remove(at);
        }
        dump.to_string()
    };
    assert_eq!(rows(path), rows(&new_path));
    let (found, expected) = (db.read_document().unwrap(), new.read_document().unwrap());
    for (section, value) in expected.as_object().unwrap() {
        match value.as_object() {
            Some(map) => map.iter().for_each(|(kind, list)| {
                assert_eq!(&found[section][kind], list, "{kind}");
            }),
            None => assert_eq!(&found[section], value, "{section}"),
        }
    }
    assert_eq!(found, expected);
}

#[test]
fn a_series_id_that_only_the_database_holds_is_refused() {
    let mut doc = clean_rich();
    let (_dir, path, mut db) = inserted(&doc);
    renumber(&mut doc);
    // The document holds 43, 48 and 44. The database keeps its series as 3 and 4.
    doc["components"]["ThermalStandard"][0]["operation_cost"]["other_association_id"] = json!(4);
    let thermal = id(&all(&doc, "ThermalStandard")[0]);

    for remove in [false, true] {
        let message = refused_load(&mut db, &path, &doc, remove);
        assert!(message.contains(&format!("id={thermal}")), "{message}");
        assert!(message.contains("association_id 4"), "{message}");
    }
}

/// The series that the database keeps only without `remove` also refuses.
#[test]
fn a_series_id_of_an_absent_series_is_refused_only_while_it_stays() {
    let mut doc = clean_rich();
    let (_dir, path, mut db) = inserted(&doc);
    doc["time_series_associations"]
        .as_array_mut()
        .unwrap()
        .remove(2);
    doc["components"]["ThermalStandard"][0]["operation_cost"]["other_association_id"] = json!(4);

    let message = refused_load(&mut db, &path, &doc, false);
    assert!(message.contains("association_id 4"), "{message}");
    let report = load(&mut db, &doc, true);
    assert_eq!(
        report.not_stored.unsupported["dangling_time_series_references"],
        1
    );
}

#[test]
fn a_new_series_never_gets_an_id_that_a_dangling_reference_names() {
    let mut doc = clean_rich();
    let (_dir, _path, mut db) = inserted(&doc);
    let rows = doc["time_series_associations"].as_array_mut().unwrap();
    let mut other = rows[2].clone();
    other["association_id"] = json!(1);
    other["features"] = json!({"year": 2040});
    rows.push(other);
    // The next free id of the database for the document id 1 is 5.
    doc["components"]["ThermalStandard"][0]["operation_cost"]["other_association_id"] = json!(5);

    let report = load(&mut db, &doc, false);

    assert!(report.added[0].id.unwrap() > 5, "{report:?}");
    let conn = db.read_document().unwrap();
    let cost = &conn["components"]["ThermalStandard"][0]["operation_cost"];
    assert_eq!(cost["other_association_id"].as_f64(), Some(5.0));
}

#[test]
fn series_that_differ_only_in_the_number_type_of_a_feature_stay_two() {
    let mut doc = clean_rich();
    let rows = doc["time_series_associations"].as_array_mut().unwrap();
    let mut other = rows[2].clone();
    rows[2]["features"] = json!({"scenario": 1});
    other["association_id"] = json!(9);
    other["features"] = json!({"scenario": 1.0});
    rows.push(other);
    let (_dir, path, mut db) = inserted(&doc);
    let before = dump(&path);

    assert_empty(&load(&mut db, &doc, true));
    assert_eq!(dump(&path), before);
}

#[test]
fn temporary_ids_miss_the_negative_ids_of_the_document() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    let gone = list(&mut doc, "TwoWindingTransformer").remove(0);
    doc["supplemental_attributes"] = json!([]);
    doc["supplemental_attribute_associations"] = json!([]);
    // One new transformer takes the circuit of the removed one; one has a new circuit -1.
    let mut new = gone.clone();
    new["id"] = json!(5000);
    new["name"] = json!("new transformer");
    let mut circuit = all(&doc, "TransformerCircuit")[0].clone();
    circuit["id"] = json!(-1);
    let mut negative = gone.clone();
    negative["id"] = json!(-2);
    negative["name"] = json!("negative transformer");
    negative["circuit"] = json!(-1);
    list(&mut doc, "TransformerCircuit").push(circuit);
    list(&mut doc, "TwoWindingTransformer").push(new);
    list(&mut doc, "TwoWindingTransformer").push(negative);

    load(&mut db, &doc, true);
    check(&path, &db, &doc);
}

#[test]
fn the_same_document_again_changes_nothing() {
    for doc in [golden(), rich(), clean_rich()] {
        let (_dir, path, mut db) = inserted(&doc);
        let before = dump(&path);
        for remove in [false, true] {
            let report = load(&mut db, &doc, remove);
            assert!(report.written);
            assert_empty(&report);
        }
        assert_eq!(dump(&path), before);
    }
}

#[test]
fn a_load_into_an_empty_database_adds_all() {
    let doc = clean_rich();
    let (_dir, path, mut db) = new_db();
    let report = load(&mut db, &doc, false);
    assert!(report.added.len() > 100);
    assert!(report.removed.is_empty() && report.absent.is_empty());
    check(&path, &db, &doc);
}

#[test]
fn each_change_of_a_new_version_is_reported_alone() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);

    // One changed rating.
    let line = id(&all(&doc, "Line")[0]);
    let old = all(&doc, "Line")[0]["rating"].clone();
    list(&mut doc, "Line")[0]["rating"] = json!(7.5);
    let report = load(&mut db, &doc, false);
    assert_eq!(
        changes(&report),
        [("Line".into(), Some(line), "rating".into(), old, json!(7.5))]
    );
    assert!(report.added.is_empty() && report.absent.is_empty());

    // One removed optional field.
    let bus = id(&all(&doc, "ACBus")[0]);
    let area = list(&mut doc, "ACBus")[0]
        .as_object_mut()
        .unwrap()
        .remove("area")
        .unwrap();
    let report = load(&mut db, &doc, false);
    assert_eq!(
        changes(&report),
        [("ACBus".into(), Some(bus), "area".into(), area, Value::Null)]
    );

    // One added line.
    let mut added = all(&doc, "Line")[0].clone();
    added["id"] = json!(5000);
    added["name"] = json!("new line");
    list(&mut doc, "Line").push(added);
    let report = load(&mut db, &doc, false);
    assert!(report.changed.is_empty() && report.absent.is_empty());
    assert_eq!(report.added.len(), 1);
    assert_eq!(
        (report.added[0].kind.as_str(), report.added[0].id),
        ("Line", Some(5000))
    );

    // One removed unit: listed first, then removed.
    let unit = list(&mut doc, "ThermalStandard").pop().unwrap();
    let before = dump(&path);
    let report = load(&mut db, &doc, false);
    assert!(report.changed.is_empty() && report.removed.is_empty());
    assert_eq!(report.absent.len(), 1);
    assert_eq!(report.absent[0].id, Some(id(&unit)));
    assert_eq!(dump(&path), before);
    let report = load(&mut db, &doc, true);
    assert!(report.changed.is_empty() && report.absent.is_empty());
    assert_eq!(report.removed.len(), 1);
    assert_eq!(report.removed[0].name.as_deref(), unit["name"].as_str());
    check(&path, &db, &doc);
}

#[test]
fn two_objects_exchange_their_names() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    let buses = list(&mut doc, "ACBus");
    let (first, second) = (buses[0]["name"].clone(), buses[1]["name"].clone());
    buses[0]["name"] = second.clone();
    buses[1]["name"] = first.clone();

    let report = load(&mut db, &doc, false);

    assert_eq!(report.changed.len(), 2);
    assert_eq!(changes(&report)[0].3, first);
    assert_eq!(changes(&report)[0].4, second);
    check(&path, &db, &doc);
}

#[test]
fn a_kept_object_cannot_take_the_name_of_an_absent_one() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    let gone = list(&mut doc, "Line").remove(0);
    doc["supplemental_attribute_associations"]
        .as_array_mut()
        .unwrap()
        .retain(|r| r["component_id"] != gone["id"]);
    doc["supplemental_attributes"] = json!([]);
    doc["supplemental_attribute_associations"] = json!([]);
    list(&mut doc, "Line")[0]["name"] = gone["name"].clone();

    let message = refused_load(&mut db, &path, &doc, false);
    assert!(message.contains("cannot replace"), "{message}");
    assert!(
        message.contains(gone["name"].as_str().unwrap()),
        "{message}"
    );

    load(&mut db, &doc, true);
    check(&path, &db, &doc);
}

#[test]
fn two_transformers_exchange_their_circuits() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    let transformers = list(&mut doc, "TwoWindingTransformer");
    let (first, second) = (
        transformers[0]["circuit"].clone(),
        transformers[1]["circuit"].clone(),
    );
    transformers[0]["circuit"] = second;
    transformers[1]["circuit"] = first;

    for remove in [false, true] {
        let report = load(&mut db, &doc, remove);
        assert!(report.removed.is_empty() && report.absent.is_empty());
        check(&path, &db, &doc);
    }
}

#[test]
fn a_new_transformer_takes_the_circuit_of_a_removed_one() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    let gone = list(&mut doc, "TwoWindingTransformer").remove(0);
    doc["supplemental_attributes"] = json!([]);
    doc["supplemental_attribute_associations"] = json!([]);
    let mut new = gone.clone();
    new["id"] = json!(5000);
    new["name"] = json!("new transformer");
    list(&mut doc, "TwoWindingTransformer").push(new);

    let message = refused_load(&mut db, &path, &doc, false);
    assert!(message.contains("cannot replace"), "{message}");
    assert!(message.contains("circuit"), "{message}");

    let report = load(&mut db, &doc, true);
    assert_eq!(report.added[0].id, Some(5000));
    assert!(report.removed.iter().any(|i| i.id == Some(id(&gone))));
    assert!(
        report
            .removed
            .iter()
            .all(|i| i.kind != "TransformerCircuit")
    );
    check(&path, &db, &doc);
}

#[test]
fn three_winding_transformers_exchange_their_circuits() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    let transformers = list(&mut doc, "ThreeWindingTransformer");
    // Two slots of one transformer, and one slot between two transformers.
    let circuit = |t: &Value, slot: &str| t[slot].clone();
    let (primary, secondary, tertiary, other) = (
        circuit(&transformers[0], "primary_circuit"),
        circuit(&transformers[0], "secondary_circuit"),
        circuit(&transformers[0], "tertiary_circuit"),
        circuit(&transformers[1], "tertiary_circuit"),
    );
    transformers[0]["primary_circuit"] = secondary;
    transformers[0]["secondary_circuit"] = primary;
    transformers[0]["tertiary_circuit"] = other;
    transformers[1]["tertiary_circuit"] = tertiary;

    assert_eq!(load(&mut db, &doc, false).changed.len(), 2);
    check(&path, &db, &doc);
}

#[test]
fn a_new_object_takes_the_name_of_a_removed_one() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    list(&mut doc, "ThermalStandard")[0]["id"] = json!(5000);

    let message = refused_load(&mut db, &path, &doc, false);
    assert!(message.contains("another id"), "{message}");

    let report = load(&mut db, &doc, true);
    assert_eq!(report.added[0].id, Some(5000));
    assert_eq!(report.removed[0].name, report.added[0].name);
    check(&path, &db, &doc);
}

#[test]
fn a_missing_section_is_an_empty_one() {
    let full = clean_rich();
    let mut doc = full.clone();
    doc["service_associations"] = Value::Null;
    doc.as_object_mut()
        .unwrap()
        .remove("time_series_associations");
    let cost = &mut doc["components"]["ThermalStandard"][0]["operation_cost"];
    cost.as_object_mut()
        .unwrap()
        .remove("fuel_curve_association_id");
    let (_dir, path, mut db) = inserted(&full);
    let before = dump(&path);

    let preview = db.load_version(&doc, removing(true), Run::Preview).unwrap();

    assert!(!preview.written);
    assert_eq!(dump(&path), before);
    let count = |kind: &str| preview.removed.iter().filter(|i| i.kind == kind).count();
    // The row of the AGC, which the database does not store, is not one of them.
    assert_eq!(count("service_associations"), 3);
    assert_eq!(count("time_series_associations"), 2);
    let report = load(&mut db, &doc, true);
    assert_eq!(report.removed, preview.removed);
    check(&path, &db, &doc);
}

#[test]
fn an_id_with_another_type_is_refused() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    let line = list(&mut doc, "Line").remove(0);
    let mut transformer = all(&doc, "TwoWindingTransformer")[0].clone();
    transformer["id"] = line["id"].clone();
    transformer["name"] = json!("was a line");
    let mut circuit = all(&doc, "TransformerCircuit")[0].clone();
    circuit["id"] = json!(5001);
    transformer["circuit"] = json!(5001);
    list(&mut doc, "TransformerCircuit").push(circuit);
    list(&mut doc, "TwoWindingTransformer").push(transformer);

    let message = refused_load(&mut db, &path, &doc, true);

    assert!(message.contains("Line"), "{message}");
    assert!(message.contains("TwoWindingTransformer"), "{message}");
}

#[test]
fn each_reference_to_nothing_is_listed() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    // A removed bus that lines, units and loads still need.
    let bus = all(&doc, "ThermalStandard")[0]["bus"].clone();
    list(&mut doc, "ACBus").retain(|b| b["id"] != bus);

    let before = dump(&path);
    let error = db
        .load_version(&doc, removing(true), Run::Write)
        .unwrap_err();
    assert_eq!(dump(&path), before);
    let Error::Refused { references, .. } = error else {
        panic!("{error}");
    };
    assert!(references.len() > 1);
    assert!(references.iter().all(|r| json!(r.to) == bus));
}

#[test]
fn a_number_stays_the_same_number_or_is_refused() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    list(&mut doc, "Line")[0]["rating"] = json!(1e21);
    list(&mut doc, "Line")[0]["r"] = json!(-0.0);
    load(&mut db, &doc, false);
    let read = db.read_document().unwrap();
    assert_eq!(read["components"]["Line"][0]["rating"], json!(1e21));
    // -0.0 is stored as 0.0. It is the same number, and a new load must see that.
    let r = read["components"]["Line"][0]["r"].as_f64().unwrap();
    assert!(r == 0.0 && r.is_sign_positive(), "{r}");
    assert_empty(&load(&mut db, &doc, false));

    list(&mut doc, "Line")[0]["rating"] = json!((1_i64 << 53) + 1);
    let message = refused_load(&mut db, &path, &doc, false);
    assert!(message.contains("9007199254740993"), "{message}");
}

#[test]
fn a_load_waits_for_another_writer_and_then_gives_up() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    list(&mut doc, "Line")[0]["rating"] = json!(7.5);
    let other = Connection::open(&path).unwrap();
    other.execute_batch("BEGIN IMMEDIATE").unwrap();
    let start = Instant::now();

    let message = db
        .load_version(&doc, removing(false), Run::Write)
        .unwrap_err()
        .to_string();

    assert!(message.contains("locked"), "{message}");
    assert!(start.elapsed().as_secs_f64() > 4.0);
    other.execute_batch("ROLLBACK").unwrap();
    assert_eq!(load(&mut db, &doc, false).changed.len(), 1);
}

/// A new series file numbers all series again.
fn renumber(doc: &mut Value) {
    for row in doc["time_series_associations"].as_array_mut().unwrap() {
        row["association_id"] = json!(row["association_id"].as_i64().unwrap() + 40);
    }
    doc["components"]["ThermalStandard"][0]["operation_cost"]["fuel_curve_association_id"] =
        json!(48);
}

#[test]
fn a_series_keeps_its_id_in_a_new_series_file() {
    let mut doc = clean_rich();
    let (_dir, path, mut db) = inserted(&doc);
    let before = dump(&path);
    renumber(&mut doc);

    assert_empty(&load(&mut db, &doc, true));
    assert_eq!(dump(&path), before);

    doc["time_series_associations"][0]["data_hash"] = json!("cd".repeat(32));
    let report = load(&mut db, &doc, true);
    assert_eq!(
        changes(&report),
        [(
            "time_series_associations".into(),
            Some(3),
            "data_hash".into(),
            json!("ab".repeat(32)),
            json!("cd".repeat(32))
        )]
    );
}

#[test]
fn a_new_series_gets_an_id_after_all_used_ones() {
    let mut doc = clean_rich();
    let (_dir, path, mut db) = inserted(&doc);
    renumber(&mut doc);
    let rows = doc["time_series_associations"].as_array_mut().unwrap();
    let mut other = rows[2].clone();
    other["association_id"] = json!(1);
    other["features"] = json!({"year": 2040});
    rows.push(other);
    doc["components"]["ThermalStandard"][0]["operation_cost"]["other_association_id"] = json!(1);

    let report = load(&mut db, &doc, false);

    let new = report.added[0].id.unwrap();
    assert!(new > 4, "{new}");
    let read = db.read_document().unwrap();
    let cost = &read["components"]["ThermalStandard"][0]["operation_cost"];
    // Keys without a schema type read as numbers with a point.
    assert_eq!(cost["other_association_id"].as_f64(), Some(new as f64));
    assert_eq!(cost["fuel_curve_association_id"].as_f64(), Some(3.0));
    assert_eq!(count(&path, "feature_sets"), 6);
}

#[test]
fn another_series_file_is_refused_while_old_series_stay() {
    let mut doc = clean_rich();
    doc["time_series_storage_file"] = json!("one.h5");
    let (_dir, path, mut db) = inserted(&doc);
    doc["time_series_storage_file"] = json!("two.h5");
    doc["time_series_associations"]
        .as_array_mut()
        .unwrap()
        .remove(2);

    let message = refused_load(&mut db, &path, &doc, false);
    assert!(message.contains("one.h5"), "{message}");

    let report = load(&mut db, &doc, true);
    assert_eq!(changes(&report)[0].0, "system_settings");
    check(&path, &db, &doc);
}

#[test]
fn a_series_with_stored_values_stays_as_it_is() {
    let mut doc = clean_rich();
    let (_dir, path, mut db) = inserted(&doc);
    let conn = Connection::open(&path).unwrap();
    conn.execute_batch("UPDATE time_series_stores SET values_prefix = 'ts_1_'")
        .unwrap();
    assert_empty(&load(&mut db, &doc, true));
    doc["time_series_associations"][0]["data_hash"] = json!("cd".repeat(32));
    let message = refused_load(&mut db, &path, &doc, false);
    assert!(message.contains("stored values"), "{message}");
}

#[test]
fn memberships_plants_and_attributes_change() {
    let mut doc = clean_rich();
    let (_dir, path, mut db) = inserted(&doc);
    doc["combined_cycle_associations"][0]["role"] = json!("CA");
    let attributes = doc["supplemental_attributes"].as_array_mut().unwrap();
    attributes.last_mut().unwrap()["name"] = json!("cc2");
    attributes[0]["table_number"] = json!(9);
    doc["components"]["TransmissionInterface"][0]["violation_penalty"] = json!(5.0);
    doc["components"]["ThermalStandard"][0]["operation_cost"]["fixed"] = json!(3.0);
    doc["name"] = json!("second");

    let report = load(&mut db, &doc, false);

    assert!(report.added.is_empty() && report.absent.is_empty());
    let changed: Vec<String> = changes(&report).into_iter().map(|c| c.2).collect();
    assert_eq!(
        changed,
        [
            "name",
            "table_number",
            "operation_cost",
            "violation_penalty",
            "role",
            "name"
        ]
    );
    check(&path, &db, &doc);
}

#[test]
fn a_removed_transformer_takes_its_circuit_and_leaves_its_arc() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    let gone = list(&mut doc, "TwoWindingTransformer").remove(0);
    let rows = doc["supplemental_attribute_associations"]
        .as_array_mut()
        .unwrap();
    rows.retain(|r| r["component_id"] != gone["id"]);
    let used: Vec<Value> = rows.iter().map(|r| r["attribute_id"].clone()).collect();
    let attributes = doc["supplemental_attributes"].as_array_mut().unwrap();
    attributes.retain(|a| used.contains(&a["id"]));

    // The database deletes a circuit with its transformer.
    let message = refused_load(&mut db, &path, &doc, true);
    assert!(message.contains("TransformerCircuit"), "{message}");

    list(&mut doc, "TransformerCircuit").retain(|c| c["id"] != gone["circuit"]);
    let report = load(&mut db, &doc, true);

    let objects: Vec<&str> = report
        .removed
        .iter()
        .filter(|i| i.key.is_none())
        .map(|i| i.kind.as_str())
        .collect();
    assert!(objects.contains(&"TransformerCircuit") && !objects.contains(&"Arc"));
    check(&path, &db, &doc);
}

#[test]
fn an_update_changes_only_the_given_fields() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    let line = id(&all(&doc, "Line")[0]);
    let old = all(&doc, "Line")[0]["rating"].clone();
    let before = dump(&path);

    let value = fields(json!({"rating": 7}));
    let preview = db.update(line, &value, Run::Preview).unwrap();
    assert!(!preview.written);
    assert_eq!(dump(&path), before);
    let report = update(&mut db, line, json!({"rating": 7}));

    assert!(report.written);
    let expected = [("Line".into(), Some(line), "rating".into(), old, json!(7.0))];
    assert_eq!(changes(&report), expected);
    assert_eq!(changes(&preview), expected);
    assert_empty(&update(&mut db, line, json!({"rating": 7.0})));
    list(&mut doc, "Line")[0]["rating"] = json!(7.0);
    check(&path, &db, &doc);
}

#[test]
fn an_update_removes_an_optional_field_and_refuses_the_rest() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    let bus = id(&all(&doc, "ACBus")[0]);
    let line = id(&all(&doc, "Line")[0]);
    let unit = id(&all(&doc, "ThermalStandard")[0]);

    for (id, value, expected) in [
        (line, json!({"arc": null}), "arc"),
        (line, json!({"rating": null}), "rating"),
        (line, json!({"id": 1}), "id"),
        (line, json!({"colour": "red"}), "colour"),
        (unit, json!({"dynamic_injector": 5}), "dynamic_injector"),
        (line, json!({"rating": "high"}), "rating"),
        (line, json!({"arc": 99999}), "99999"),
        (line, json!({"arc": bus}), "arc"),
        (999_999, json!({"rating": 1.0}), "999999"),
    ] {
        let message = refused_update(&mut db, &path, id, value);
        assert!(message.contains(expected), "{message:?} lacks {expected:?}");
    }

    let report = update(&mut db, bus, json!({"area": null}));
    assert_eq!(changes(&report)[0].4, Value::Null);
    list(&mut doc, "ACBus")[0]
        .as_object_mut()
        .unwrap()
        .remove("area");
    check(&path, &db, &doc);
}

#[test]
fn an_update_writes_the_on_clear_values() {
    let mut doc = golden();
    let bus = all(&doc, "ACBus")[0]["id"].clone();
    let circuit = &mut doc["components"]["TransformerCircuit"][0];
    circuit["regulated_bus"] = bus;
    circuit["regulated_bus_orientation"] = json!("FROM");
    let circuit = id(circuit);
    let (_dir, _path, mut db) = inserted(&doc);

    let report = update(&mut db, circuit, json!({"regulated_bus": null}));

    let found: Vec<(String, Value)> = changes(&report).into_iter().map(|c| (c.2, c.4)).collect();
    assert_eq!(
        found,
        [
            ("regulated_bus".into(), Value::Null),
            ("regulated_bus_orientation".into(), json!("UNDEFINED")),
        ]
    );
}

#[test]
fn a_rename_is_refused_while_a_place_holds_the_old_name() {
    let doc = clean_rich();
    let (_dir, path, mut db) = inserted(&doc);
    let line = id(&all(&doc, "Line")[0]);

    let message = refused_update(&mut db, &path, line, json!({"name": "renamed"}));
    assert!(message.contains("direction_mapping"), "{message}");

    let other = id(&all(&doc, "Line")[1]);
    update(&mut db, other, json!({"name": "renamed"}));
    // A load takes the document as it is.
    let mut new = doc.clone();
    list(&mut new, "Line")[0]["name"] = json!("first");
    list(&mut new, "Line")[1]["name"] = json!("renamed");
    assert_eq!(load(&mut db, &new, false).changed.len(), 1);
}

#[test]
fn an_update_changes_an_attribute_and_a_plant() {
    let doc = clean_rich();
    let (_dir, _path, mut db) = inserted(&doc);

    let report = update(&mut db, 9004, json!({"name": "cc2"}));
    assert_eq!(changes(&report)[0].4, json!("cc2"));
    let table = id(&doc["supplemental_attributes"][0]);
    let report = update(&mut db, table, json!({"table_number": 9}));
    assert_eq!(changes(&report)[0].4, json!(9));
    let message = db
        .update(table, &fields(json!({"colour": 1})), Run::Write)
        .unwrap_err()
        .to_string();
    assert!(message.contains("colour"), "{message}");
}

#[test]
#[ignore = "needs GRIDDB_CATS; run with --release"]
fn cats_loads_and_updates_in_time() {
    let cats = PathBuf::from(std::env::var("GRIDDB_CATS").unwrap());
    let (_dir, _path, mut db) = new_db();
    db.insert_file(&cats, false).unwrap();
    let mut doc = read_json(&cats);
    let timed = |what: &str, limit: f64, run: &mut dyn FnMut() -> ChangeReport| {
        let start = Instant::now();
        let report = run();
        let seconds = start.elapsed().as_secs_f64();
        println!(
            "{what}: {seconds:.3} s, {} added, {} changed, {} removed, {} absent",
            report.added.len(),
            report.changed.len(),
            report.removed.len(),
            report.absent.len()
        );
        assert!(seconds < limit, "{what}: {seconds} s");
        report
    };

    let report = timed("the same file", 5.0, &mut || load(&mut db, &doc, true));
    assert_empty(&report);

    let lines = list(&mut doc, "Line");
    for line in lines.iter_mut().take(100) {
        line["rating"] = json!(line["rating"].as_f64().unwrap() + 1.0);
    }
    let line = id(&lines[200]);
    let report = timed("100 changes", 5.0, &mut || load(&mut db, &doc, true));
    assert_eq!(report.changed.len(), 100);

    let report = timed("one update", 0.05, &mut || {
        update(&mut db, line, json!({"rating": 1.5}))
    });
    assert_eq!(report.changed.len(), 1);
    let unit = id(&all(&doc, "ThermalStandard")[0]);
    let report = timed("one delete", 0.1, &mut || {
        db.delete(&[unit], false, Run::Write).unwrap()
    });
    assert!(!report.removed.is_empty());
}

#[test]
fn a_strict_load_refuses_data_that_the_database_cannot_store() {
    let mut doc = golden();
    let (_dir, path, mut db) = inserted(&doc);
    let strict = LoadOptions {
        strict: true,
        ..LoadOptions::default()
    };
    let message = refused(&mut db, &path, |db| {
        db.load_version(&doc, strict, Run::Write)
    });
    assert!(message.contains("ext"), "{message}");

    doc.as_object_mut().unwrap().remove("ext");
    // Series whose values stay out do not fail `strict`.
    doc["time_series_associations"] = json!([clean_rich()["time_series_associations"][0]]);
    let report = db.load_version(&doc, strict, Run::Write).unwrap();
    assert_eq!(report.not_stored.unsupported["time_series_values"], 1);
}

#[test]
fn the_conflicts_of_a_load_are_data() {
    let mut doc = golden();
    let (_dir, _path, mut db) = inserted(&doc);
    let kept = id(&all(&doc, "Area")[0]);
    list(&mut doc, "Area")[0]["id"] = json!(7000);
    for bus in list(&mut doc, "ACBus") {
        if bus["area"] == json!(kept) {
            bus["area"] = json!(7000);
        }
    }

    let error = db
        .load_version(&doc, LoadOptions::default(), Run::Write)
        .unwrap_err();

    let Error::Conflicts(conflicts) = error else {
        panic!("{error}");
    };
    assert_eq!(conflicts.len(), 1);
    assert_eq!(
        (conflicts[0].item.kind.as_str(), conflicts[0].item.id),
        ("Area", Some(7000))
    );
    assert!(conflicts[0].reason.contains("another id"));
}

/// Without WAL, as another SDK leaves a database, a reader stops the commit.
#[test]
fn a_reader_that_stops_the_commit_gives_busy() {
    let mut doc = golden();
    let (_dir, path, db) = inserted(&doc);
    drop(db);
    let reader = Connection::open(&path).unwrap();
    let _: String = reader
        .query_row("PRAGMA journal_mode = DELETE", [], |r| r.get(0))
        .unwrap();
    let mut db = GridDb::open(&path).unwrap();
    reader
        .execute_batch("BEGIN; SELECT count(*) FROM entities;")
        .unwrap();
    list(&mut doc, "Line")[0]["rating"] = json!(7.5);

    let error = db
        .load_version(&doc, LoadOptions::default(), Run::Write)
        .unwrap_err();

    assert!(matches!(error, Error::Busy), "{error:?}");
}

/// Two AC buses (1, 2), two DC buses (3, 4) and the arc 5 between the DC buses.
fn two_domains() -> Value {
    let bus = |id: i64| {
        json!({"id": id, "name": format!("bus {id}"), "number": id,
                               "available": true, "base_voltage": 230.0})
    };
    json!({"components": {
        "ACBus": [bus(1), bus(2)],
        "Arc": [{"id": 5, "from_id": 3, "to_id": 4}],
        "DCBus": [bus(3), bus(4)],
    }})
}

fn line(arc: i64) -> Value {
    let mut line = first(&golden(), "Line");
    line["arc"] = json!(arc);
    line
}

fn arc(doc: &mut Value, at: usize, from: i64, to: i64) {
    let row = &mut doc["components"]["Arc"][at];
    row["from_id"] = json!(from);
    row["to_id"] = json!(to);
}

/// Loads `next` over `first` and compares with a new database of `next`.
fn loads_over(first: &Value, next: &Value, remove: bool) {
    let (_dir, path, mut db) = inserted(first);
    load(&mut db, next, remove);
    check(&path, &db, next);
}

#[test]
fn a_changed_arc_takes_a_new_line() {
    let mut next = two_domains();
    arc(&mut next, 0, 1, 2);
    next["components"]["Line"] = json!([line(5)]);
    loads_over(&two_domains(), &next, false);
}

#[test]
fn a_changed_line_takes_a_new_arc() {
    let mut old = two_domains();
    arc(&mut old, 0, 1, 2);
    old["components"]["Line"] = json!([line(5)]);
    let mut next = old.clone();
    let arcs = next["components"]["Arc"].as_array_mut().unwrap();
    arcs.push(json!({"id": 6, "from_id": 2, "to_id": 1}));
    next["components"]["Line"] = json!([line(6)]);
    loads_over(&old, &next, false);
}

/// The trigger on the endpoints of an arc sees the line that has not yet left it.
#[test]
fn an_arc_changes_its_domain_after_its_line_leaves_it() {
    let mut old = two_domains();
    arc(&mut old, 0, 1, 2);
    old["components"]["Line"] = json!([line(5)]);
    let mut next = old.clone();
    arc(&mut next, 0, 3, 4);
    let arcs = next["components"]["Arc"].as_array_mut().unwrap();
    arcs.push(json!({"id": 6, "from_id": 2, "to_id": 1}));
    next["components"]["Line"] = json!([line(6)]);
    loads_over(&old, &next, false);
}

/// The line is removed before the arc can change, and its buses only after that.
#[test]
fn an_arc_changes_its_domain_and_its_line_and_old_buses_are_removed() {
    let mut old = two_domains();
    arc(&mut old, 0, 1, 2);
    old["components"]["Line"] = json!([line(5)]);
    let mut next = two_domains();
    next["components"].as_object_mut().unwrap().remove("ACBus");
    let (_dir, path, mut db) = inserted(&old);

    let report = load(&mut db, &next, true);

    check(&path, &db, &next);
    let ids = |items: &[Item]| {
        let mut ids: Vec<_> = items.iter().filter_map(|i| i.id).collect();
        ids.sort();
        ids
    };
    let line_id = line(5)["id"].as_i64().unwrap();
    let mut removed = vec![1, 2, line_id];
    removed.sort();
    assert_eq!(ids(&report.removed), removed);
    assert_eq!(report.changed.len(), 1, "{report:?}");
}

/// The circuit blocks the arc, and the transformer needs the circuit: both go first.
#[test]
fn an_arc_changes_its_domain_and_its_transformer_is_removed() {
    let mut old = two_domains();
    arc(&mut old, 0, 1, 2);
    let mut transformer = first(&golden(), "TwoWindingTransformer");
    let mut circuit = first(&golden(), "TransformerCircuit");
    circuit["arc"] = json!(5);
    transformer["circuit"] = circuit["id"].clone();
    old["components"]["TransformerCircuit"] = json!([circuit]);
    old["components"]["TwoWindingTransformer"] = json!([transformer]);
    loads_over(&old, &two_domains(), true);
}

#[test]
fn an_arc_changes_its_domain_after_its_line_is_removed() {
    let mut old = two_domains();
    arc(&mut old, 0, 1, 2);
    old["components"]["Line"] = json!([line(5)]);
    let mut next = two_domains();
    next["components"].as_object_mut().unwrap().remove("Line");
    loads_over(&old, &next, true);

    // Without `remove` the line stays on the arc: the database refuses the change.
    let (_dir, path, mut db) = inserted(&old);
    let message = refused_load(&mut db, &path, &next, false);
    assert!(message.contains("must connect AC topologies"), "{message}");
}
