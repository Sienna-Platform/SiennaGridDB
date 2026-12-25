mod common;

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use common::*;
use rusqlite::Connection;
use serde_json::{Map, Value, json};
use sienna_griddb_tools::{Error, GridDb, normal_form};

/// Each row of a list in normal form, sorted by its text.
fn rows(kind: &str, list: &Value) -> Vec<String> {
    let mut out: Vec<String> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| !row.is_null())
        .map(|row| normal_form(kind, row).unwrap().to_string())
        .collect();
    out.sort();
    out
}

/// {attribute id: type}
fn attribute_types(doc: &Value) -> Map<String, Value> {
    doc["supplemental_attribute_associations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["attribute_id"].to_string(), r["attribute_type"].clone()))
        .collect()
}

/// The document that a read of an insert of `doc` gives, as far as order does not matter.
fn comparable(doc: &Value) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = doc["components"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(kind, list)| (kind.clone(), rows(kind, list)))
        .collect();
    let types = attribute_types(doc);
    let mut attributes: Vec<String> = doc["supplemental_attributes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            let kind = types[&a["id"].to_string()].as_str().unwrap();
            normal_form(kind, a).unwrap().to_string()
        })
        .collect();
    attributes.sort();
    out.push(("supplemental_attributes".into(), attributes));
    for section in [
        "supplemental_attribute_associations",
        "plant_associations",
        "service_associations",
        "combined_cycle_associations",
        "time_series_associations",
    ] {
        out.push((section.into(), rows(section, &doc[section])));
    }
    for field in [
        "name",
        "description",
        "frequency",
        "time_series_storage_file",
    ] {
        let value = &doc[field];
        let value = match value.as_f64() {
            Some(f) => json!(f),
            None => value.clone(),
        };
        out.push((field.into(), vec![value.to_string()]));
    }
    out
}

/// Reads `doc` back and inserts the result again: the two databases are equal.
fn there_and_back(doc: &Value) -> Value {
    let (_dir, path, db) = inserted(doc);
    let read = db.read_document().unwrap();
    assert_eq!(read.to_string(), db.read_document().unwrap().to_string());
    let (_dir2, path2, mut second) = new_db();
    let report = second.insert_document(&read, false).unwrap();
    assert!(report.skipped_fields.is_empty(), "{report:?}");
    assert_same_dump(&path2, &path);
    read
}

#[test]
fn golden_documents_come_back_in_normal_form() {
    for case in ["NATURAL_UNITS", "COMPONENT_BASE"] {
        let doc = read_json(&fixture(&format!("case14_{case}.json")));
        let read = there_and_back(&doc);
        assert_eq!(comparable(&read), comparable(&doc), "{case}");
        assert_eq!(read["schema_version"], "0.6.1");
        // Required by the schema: there when empty. Not stored: absent.
        assert_eq!(read["plant_associations"], json!([]));
        assert_eq!(read["time_series_associations"], json!([]));
        assert_eq!(read["time_series_storage_file"], Value::Null);
        assert!(
            read.as_object()
                .unwrap()
                .contains_key("time_series_storage_file")
        );
        assert!(read.get("trading_hub_associations").is_none());
        assert!(read.get("ext").is_none() && read.get("frequency").is_none());
    }
}

#[test]
fn a_rich_document_comes_back() {
    let mut doc = rich();
    doc["time_series_storage_file"] = json!("values.h5");
    let read = there_and_back(&doc);
    assert_eq!(read["time_series_storage_file"], "values.h5");
    assert_eq!(read["frequency"].to_string(), "60.0");
    let series = &read["time_series_associations"];
    assert_eq!(series.as_array().unwrap().len(), 2);
    assert_eq!(series[0]["unit_system"], "COMPONENT_BASE");
    assert_eq!(
        series[0]["features"].to_string(),
        r#"{"case":"a","high":true,"scale":1.0,"year":2030}"#
    );
    assert_eq!(series[1]["features"].to_string(), r#"{"year":2030.0}"#);
    assert_eq!(series[0]["array_shape"].to_string(), "[24]");
    let interface = &read["components"]["TransmissionInterface"][0];
    assert!(interface["direction_mapping"].to_string().ends_with(":-1}"));
    let plant = read["supplemental_attributes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"] == 9004)
        .unwrap();
    assert_eq!(plant["name"], "cc1");
}

/// The text of the value at `pointer` after an insert of `doc` and a read.
fn back(doc: &Value, pointer: &str) -> String {
    let (_dir, _path, db) = inserted(doc);
    let read = db.read_document().unwrap();
    read.pointer(pointer).unwrap().to_string()
}

#[test]
fn numbers_keep_their_type() {
    let mut bus = lone_bus();
    bus["id"] = json!(7.0);
    bus["base_voltage"] = json!(138);
    bus["voltage_setpoint"] = json!(1);
    bus["voltage_limits"] = json!({"min": -0.0, "max": 1e-7});
    let doc = json!({"components": {"ACBus": [bus]}});
    let bus = |field: &str| back(&doc, &format!("/components/ACBus/0/{field}"));
    assert_eq!(bus("id"), "7");
    assert_eq!(bus("base_voltage"), "138.0");
    assert_eq!(bus("voltage_setpoint"), "1.0");
    assert_eq!(bus("voltage_limits/min"), "0.0");
    assert_eq!(bus("voltage_limits/max"), "1e-7");
}

/// A whole number that is large comes back as the same number.
#[test]
fn large_numbers_stay_the_same_number() {
    for (value, expected) in [
        (json!(1e21), "1e+21"),
        (json!(1e19), "1e+19"),
        (json!(9223372036854775808.0_f64), "9.223372036854776e+18"),
        (json!(9007199254740993_i64), "9007199254740993"),
        (json!(0.1 + 0.2), "0.30000000000000004"),
    ] {
        let mut bus = lone_bus();
        bus["voltage_limits"] = json!({"min": 0.0, "max": value});
        let doc = json!({"components": {"ACBus": [bus]}});
        assert_eq!(
            back(&doc, "/components/ACBus/0/voltage_limits/max"),
            expected
        );
    }
}

#[test]
fn a_column_refuses_an_integer_that_it_cannot_hold() {
    let mut bus = lone_bus();
    bus["base_voltage"] = json!(9007199254740993_i64);
    let (_dir, path, mut db) = new_db();
    let doc = json!({"components": {"ACBus": [bus]}});
    let message = db.insert_document(&doc, false).unwrap_err().to_string();
    assert!(message.contains("9007199254740993"), "{message}");
    assert_eq!(count(&path, "entities"), 0);
}

#[test]
fn integers_of_json_data_and_coordinates_keep_their_type() {
    let mut doc = json!({"components": {"ACBus": [lone_bus()]}});
    let bus = doc["components"]["ACBus"][0]["id"].clone();
    doc["supplemental_attributes"] = json!([
        {"id": 901, "name": "hydro", "unit_group_map": {"1": [bus]}, "note": null},
        {"id": 902, "geo_json": {"type": "Point", "coordinates": [-122, 37.5]}},
    ]);
    doc["supplemental_attribute_associations"] = json!([
        {"component_id": bus, "component_type": "ACBus", "attribute_id": 901,
         "attribute_type": "HydroPowerPlant"},
        {"component_id": bus, "component_type": "ACBus", "attribute_id": 902,
         "attribute_type": "GeographicInfo"},
    ]);
    let (_dir, _path, db) = inserted(&doc);
    let read = db.read_document().unwrap();
    // Sorted by type, then id.
    let [geo, hydro] = &read["supplemental_attributes"].as_array().unwrap()[..] else {
        panic!("{read}");
    };
    assert_eq!(geo["geo_json"]["coordinates"].to_string(), "[-122.0,37.5]");
    assert_eq!(
        hydro["unit_group_map"].to_string(),
        format!(r#"{{"1":[{bus}]}}"#)
    );
    assert!(hydro.get("note").is_none());
}

/// Values in the attributes table, whose column has a numeric affinity.
#[test]
fn attribute_values_come_back() {
    let doc = json!({"components": {"Area": [{"id": 1, "name": "a",
        "out_of_area_load_ids": [], "power_units": "NATURAL_UNITS", "base_power": 100,
        "peak_active_power": -0.0, "peak_reactive_power": 0,
        "scheduled_net_interchange": 0.1 + 0.2}]}});
    let area = |field: &str| back(&doc, &format!("/components/Area/0/{field}"));
    assert_eq!(area("scheduled_net_interchange"), "0.30000000000000004");
    assert_eq!(area("out_of_area_load_ids"), "[]");
    // Defaults of the database are filled in.
    assert_eq!(area("load_response"), "0.0");
    assert_eq!(area("base_power"), "100.0");
    assert_eq!(area("peak_active_power"), "0.0");
}

fn ids(list: &Value, key: &str) -> Vec<i64> {
    list.as_array()
        .into_iter()
        .flatten()
        .map(|row| row[key].as_i64().unwrap())
        .collect()
}

#[test]
fn a_selection_holds_what_belongs_to_the_objects() {
    let mut doc = rich();
    let generator = first(&doc, "ThermalStandard");
    let (thermal, bus) = (generator["id"].clone(), generator["bus"].clone());
    let other = doc["components"]["ThermalStandard"][1]["id"].clone();
    // The plant has a second member, and an attribute of its own series.
    doc["combined_cycle_associations"]
        .as_array_mut()
        .unwrap()
        .push(json!({"plant_id": 9004, "entity_id": other, "role": "CA", "hrsg_index": 1}));
    let (_dir, _path, db) = inserted(&doc);

    let selection = db.read_objects(&[thermal.as_i64().unwrap()]).unwrap();
    let found = &selection.document;
    let components = found["components"].as_object().unwrap();
    assert_eq!(components.keys().collect::<Vec<_>>(), ["ThermalStandard"]);
    assert_eq!(
        ids(&found["components"]["ThermalStandard"], "id"),
        [thermal.as_i64().unwrap()]
    );
    assert_eq!(ids(&found["supplemental_attributes"], "id"), [9004]);
    assert_eq!(
        ids(&found["combined_cycle_associations"], "entity_id"),
        [thermal.as_i64().unwrap()]
    );
    assert_eq!(
        found["time_series_associations"].as_array().unwrap().len(),
        2
    );
    assert_eq!(found["service_associations"].as_array().unwrap().len(), 1);
    let bus = bus.as_i64().unwrap();
    // Its bus, and the reserve that it contributes to.
    assert_eq!(selection.missing, BTreeSet::from([bus, 9001]));

    // With the service asked too, only the group that holds it is missing.
    let selection = db.read_objects(&[thermal.as_i64().unwrap(), 9001]).unwrap();
    assert_eq!(selection.missing, BTreeSet::from([bus, 9002]));

    // An asked plant brings the rows of its members, not the members.
    let selection = db.read_objects(&[9004]).unwrap();
    assert_eq!(
        ids(&selection.document["supplemental_attributes"], "id"),
        [9004]
    );
    assert_eq!(selection.document["components"], json!({}));
    let members = [thermal.as_i64().unwrap(), other.as_i64().unwrap()];
    assert_eq!(selection.missing, BTreeSet::from(members));
}

#[test]
fn a_selection_names_the_ids_inside_lists_and_json() {
    let (_dir, _path, db) = inserted(&json!({"components": {"ACBus": [lone_bus()]}}));
    let bus = lone_bus()["id"].as_i64().unwrap();
    assert!(db.read_objects(&[bus]).unwrap().missing.is_empty());

    let doc = rich();
    let (_dir, path, db) = inserted(&doc);
    let thermal = first(&doc, "ThermalStandard")["id"].as_i64().unwrap();
    Connection::open(&path)
        .unwrap()
        .execute(
            "UPDATE thermal_generators SET operation_cost = json_set(operation_cost, \
             '$.ancillary_service_offers', json('[9002]')) WHERE id = ?",
            [thermal],
        )
        .unwrap();
    assert!(db.read_objects(&[thermal]).unwrap().missing.contains(&9002));
}

#[test]
fn an_unknown_id_is_not_found() {
    let (_dir, _path, db) = inserted(&json!({"components": {"ACBus": [lone_bus()]}}));
    let bus = lone_bus()["id"].as_i64().unwrap();
    let error = db.read_objects(&[bus, 777, 555]).unwrap_err();
    assert!(
        matches!(&error, Error::NotFound(ids) if ids == &[555, 777]),
        "{error}"
    );
}

#[test]
fn an_object_that_the_crate_cannot_read_is_an_error() {
    let (_dir, path, db) = inserted(&json!({"components": {"ACBus": [lone_bus()]}}));
    Connection::open(&path)
        .unwrap()
        .execute_batch("INSERT INTO entities VALUES (999, 'ac_buses', 'ACBus')")
        .unwrap();
    let message = db.read_document().unwrap_err().to_string();
    assert!(
        message.contains("999") && message.contains("ACBus"),
        "{message}"
    );
}

#[test]
fn a_read_does_not_wait_for_a_writer_and_sees_the_old_state() {
    let (_dir, path, db) = inserted(&json!({"components": {"ACBus": [lone_bus()]}}));
    let before = db.read_document().unwrap();
    let writer = Connection::open(&path).unwrap();
    writer
        .execute_batch("BEGIN EXCLUSIVE; UPDATE ac_buses SET name = 'new'")
        .unwrap();
    let start = Instant::now();
    let reader = GridDb::open_read_only(&path).unwrap();
    assert_eq!(reader.read_document().unwrap(), before);
    assert!(start.elapsed() < Duration::from_secs(4));
    writer.execute_batch("COMMIT").unwrap();
    assert_eq!(
        db.read_document().unwrap()["components"]["ACBus"][0]["name"],
        "new"
    );
}

/// `line_loss` is a number of one technology and a curve of another: its column is TEXT.
#[test]
fn a_number_in_a_text_column_comes_back() {
    let area = |id: i64, name: &str| {
        json!({"id": id, "name": name, "out_of_area_load_ids": [],
            "power_units": "NATURAL_UNITS", "base_power": 100.0})
    };
    let doc = json!({"components": {
        "Area": [area(1, "a"), area(2, "b")],
        "AggregateTransportTechnology": [{"id": 3, "name": "t", "available": true,
            "power_systems_type": "line", "financial_data": {"interest_rate": 0.05},
            "start_region": 1, "end_region": 2, "line_loss": 0.05}]}});
    let read = there_and_back(&doc);
    let technology = &read["components"]["AggregateTransportTechnology"][0];
    assert_eq!(technology["line_loss"].to_string(), "0.05");

    let (_dir, path, db) = inserted(&doc);
    assert_eq!(
        db.read_objects(&[3]).unwrap().document["components"]["AggregateTransportTechnology"][0]["line_loss"],
        0.05
    );
    Connection::open(&path)
        .unwrap()
        .execute_batch(r#"UPDATE transport_technologies SET line_loss = '"much"'"#)
        .unwrap();
    let message = db.read_document().unwrap_err().to_string();
    assert!(message.contains("line_loss"), "{message}");
}

/// The read decodes a column by the manifest encoding, so each must fit the declared type.
#[test]
fn each_encoding_fits_its_column() {
    let (_dir, path, _db) = new_db();
    let conn = Connection::open(&path).unwrap();
    let manifest = read_json(&repo().join("schema/insert_manifest.json"));
    let components = manifest["components"].as_object().unwrap().values();
    let mut plans: Vec<(&Value, &Value)> = components.map(|p| (&p["table"], p)).collect();
    let associations = manifest["associations"].as_array().unwrap();
    plans.extend(associations.iter().map(|p| (&p["section"], p)));
    let series = &manifest["time_series"];
    plans.push((&series["section"], series));
    let mut others = BTreeSet::new();
    for (table, plan) in plans {
        let table = table.as_str().unwrap();
        let columns = plan["columns"].as_array().unwrap();
        let bindings = plan["bindings"].as_array().unwrap();
        for (column, binding) in columns.iter().zip(bindings) {
            let column = column.as_str().unwrap();
            let declared: String = conn
                .query_row(
                    "SELECT type FROM pragma_table_info(?1) WHERE name = ?2",
                    [table, column],
                    |row| row.get(0),
                )
                .unwrap();
            let fits = matches!(
                (binding["encode"].as_str().unwrap(), declared.as_str()),
                ("int", "INTEGER")
                    | ("real", "REAL")
                    | ("bool", "BOOLEAN" | "INTEGER")
                    | ("text" | "json" | "features_hash", "TEXT")
            );
            if !fits {
                others.insert(format!("{table}.{column}"));
            }
        }
    }
    // `decode` parses the text of this one.
    assert_eq!(
        others,
        BTreeSet::from(["transport_technologies.line_loss".to_owned()])
    );
}

/// Only other writers than the SDKs add attribute rows to a plant.
#[test]
fn a_pulled_in_plant_keeps_its_attribute_rows() {
    let doc = rich();
    let thermal = first(&doc, "ThermalStandard")["id"].as_i64().unwrap();
    let (_dir, path, db) = inserted(&doc);
    Connection::open(&path)
        .unwrap()
        .execute_batch(
            "INSERT INTO attributes (entity_id, TYPE, name, value) \
             SELECT id, entity_type, 'note', '\"n\"' FROM entities WHERE id = 9004",
        )
        .unwrap();
    for asked in [thermal, 9004] {
        let found = db.read_objects(&[asked]).unwrap().document;
        assert_eq!(found["supplemental_attributes"][0]["note"], "n", "{asked}");
    }
}

/// Set `GRIDDB_CATS` to the CATS document and run in release:
/// `cargo test --release --test read -- --ignored --nocapture`.
#[test]
#[ignore = "needs the CATS document"]
fn cats_comes_back_in_normal_form() {
    let source = std::env::var_os("GRIDDB_CATS").expect("GRIDDB_CATS names the CATS document");
    let doc = read_json(source.as_ref());
    let (_dir, path, db) = inserted(&doc);
    let start = Instant::now();
    let read = db.read_document().unwrap();
    println!("read: {:.2?}", start.elapsed());
    // `comparable` uses the normal form on both sides; the dumps do not.
    let (_dir2, path2, mut second) = new_db();
    let report = second.insert_document(&read, false).unwrap();
    assert!(report.skipped_fields.is_empty(), "{report:?}");
    // The one expected difference: the file has this field as `null`, the read leaves it out.
    Connection::open(&path)
        .unwrap()
        .execute_batch(
            "UPDATE supplemental_attributes SET value = json_remove(value, '$.published_at') \
             WHERE json_type(value, '$.published_at') = 'null'",
        )
        .unwrap();
    assert_same_dump(&path2, &path);
    for ((name, found), (_, expected)) in comparable(&read).iter().zip(&comparable(&doc)) {
        assert_eq!(found.len(), expected.len(), "{name}");
        let differ = found.iter().zip(expected).find(|(a, b)| a != b);
        assert!(differ.is_none(), "{name}: {differ:?}");
    }
    assert_eq!(comparable(&read).len(), comparable(&doc).len());
}

/// The database with a plant and a supplemental attribute, and one attribute row of each.
fn with_attribute_rows(
    rows: &[(i64, &str, &str, &str)],
) -> (tempfile::TempDir, std::path::PathBuf, GridDb) {
    let row = |id: i64, kind: &str| {
        json!({"attribute_type": kind, "attribute_id": id, "component_id": 1,
               "component_type": "ACBus"})
    };
    let mut bus = lone_bus();
    bus["id"] = json!(1);
    let doc = json!({
        "components": {"ACBus": [bus]},
        "supplemental_attributes": [{"id": 2, "name": "plant"}, {"id": 3}],
        "supplemental_attribute_associations":
            [row(2, "HydroPowerPlant"), row(3, "RetirementPotential")],
    });
    let (dir, path, db) = inserted(&doc);
    let conn = Connection::open(&path).unwrap();
    for (id, kind, name, value) in rows {
        conn.execute(
            "INSERT OR IGNORE INTO attribute_identifiers (TYPE, name) VALUES (?, ?)",
            [kind, name],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO attributes (entity_id, TYPE, name, value) VALUES (?, ?, ?, ?)",
            rusqlite::params![id, kind, name, value],
        )
        .unwrap();
    }
    (dir, path, db)
}

#[test]
fn an_attribute_row_with_null_is_absent() {
    let (_dir, _path, db) = with_attribute_rows(&[
        (1, "ACBus", "note", "null"),
        (2, "HydroPowerPlant", "note", "null"),
    ]);
    let doc = db.read_document().unwrap();
    let bus = doc["components"]["ACBus"][0].as_object().unwrap();
    assert!(!bus.contains_key("note"), "{bus:?}");
    let plant = doc["supplemental_attributes"][0].as_object().unwrap();
    assert!(!plant.contains_key("note"), "{plant:?}");
}

#[test]
fn attribute_rows_of_plants_and_attributes_keep_their_integers() {
    let (_dir, _path, mut db) = with_attribute_rows(&[
        (2, "HydroPowerPlant", "unit_group_map", r#"{"a":[1]}"#),
        (3, "RetirementPotential", "build_year", "[2030]"),
    ]);
    let doc = db.read_document().unwrap();
    let found = |at: usize, field: &str| doc["supplemental_attributes"][at][field].to_string();
    assert_eq!(found(0, "unit_group_map"), r#"{"a":[1]}"#);
    assert_eq!(found(1, "build_year"), "[2030]");

    let fields = json!({"unit_group_map": {"a": [2]}});
    let report = db
        .update(
            2,
            fields.as_object().unwrap(),
            sienna_griddb_tools::Run::Write,
        )
        .unwrap();
    let old = report.changed[0].fields[0].old.as_ref().unwrap();
    assert_eq!(old.to_string(), r#"{"a":[1]}"#);
}
