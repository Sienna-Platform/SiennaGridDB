mod common;

use std::time::{Duration, Instant};

use common::*;
use rusqlite::Connection;
use serde_json::{Value, json};
use sienna_griddb_tools::{Error, GridDb};

fn refused(doc: Value, strict: bool, expected: &str) {
    let (_dir, path, mut db) = new_db();
    let message = db.insert_document(&doc, strict).unwrap_err().to_string();
    assert!(message.contains(expected), "{message:?} lacks {expected:?}");
    assert_eq!(count(&path, "entities"), 0, "{expected}");
    assert_eq!(count(&path, "system_settings"), 0, "{expected}");
}

fn buses(bus: Value) -> Value {
    json!({"components": {"ACBus": [bus]}})
}

#[test]
fn golden_documents_match_the_expected_outputs() {
    for case in ["NATURAL_UNITS", "COMPONENT_BASE"] {
        let (dir, path, mut db) = new_db();
        let doc = read_json(&fixture(&format!("case14_{case}.json")));
        let report = db.insert_document(&doc, false).unwrap();
        drop(db);
        let report_path = dir.path().join("report.json");
        std::fs::write(&report_path, serde_json::to_string(&report).unwrap()).unwrap();
        let out = python(&[
            repo()
                .join("scripts/check_insert_parity.py")
                .to_str()
                .unwrap(),
            "--db",
            path.to_str().unwrap(),
            "--report",
            report_path.to_str().unwrap(),
            "--expected-dump",
            fixture(&format!("case14_{case}.dump.json"))
                .to_str()
                .unwrap(),
            "--expected-report",
            fixture(&format!("case14_{case}.report.json"))
                .to_str()
                .unwrap(),
        ]);
        assert!(out.starts_with("parity OK"), "{out}");
    }
}

#[test]
fn a_rich_document_gives_the_database_and_report_of_python() {
    let (dir, path) = scratch();
    let doc_path = dir.path().join("rich.json");
    let mut doc = rich();
    doc["time_series_storage_file"] = json!("values.h5");
    std::fs::write(&doc_path, doc.to_string()).unwrap();
    let expected_db = dir.path().join("python.sqlite");
    let expected = python_build(&doc_path, &expected_db);

    let mut db = GridDb::create(&path).unwrap();
    let report = db.insert_file(&doc_path, false).unwrap();
    drop(db);

    assert_eq!(serde_json::to_value(&report).unwrap(), expected);
    assert_eq!(expected["unsupported"]["time_series_values"], 2);
    assert_eq!(
        expected["unsupported"]["dangling_time_series_references"],
        1
    );
    assert_same_dump(&path, &expected_db);
}

#[test]
fn the_sidecar_name_is_recorded_as_python_records_it() {
    for name in ["./values.h5", "../values.h5", "a//values.h5", "values.h5/"] {
        let (dir, path) = scratch();
        let doc_path = dir.path().join("rich.json");
        let mut doc = rich();
        doc["time_series_storage_file"] = json!(name);
        std::fs::write(&doc_path, doc.to_string()).unwrap();
        let expected_db = dir.path().join("python.sqlite");
        python_build(&doc_path, &expected_db);

        let mut db = GridDb::create(&path).unwrap();
        db.insert_file(&doc_path, false).unwrap();
        drop(db);
        assert_same_dump(&path, &expected_db);
    }
}

#[test]
fn a_second_document_moves_its_series_ids_and_keeps_the_settings() {
    let (_dir, path, mut db) = new_db();
    db.insert_document(&rich(), false).unwrap();
    let doc = json!({
        "name": "later", "description": "", "frequency": 50,
        "components": {"ACBus": [{"id": 20000, "name": "later", "number": 20000,
                                  "available": true}]},
        "time_series_associations": [{
            "association_id": 1, "owner_id": 20000, "owner_type": "ACBus",
            "owner_category": "Component", "time_series_type": "SingleTimeSeries",
            "name": "x", "features": {}, "uri": "cd", "data_hash": "cd".repeat(32), "element_shape": [],
            "array_shape": [1], "initial_timestamp": "2019-01-01T00:00:00.000",
            "resolution": "PT1H", "length": 1}],
    });
    let strict = db.insert_document(&doc, true).unwrap_err().to_string();
    assert!(strict.contains("document_fields"), "{strict}");
    let report = db.insert_document(&doc, false).unwrap();
    assert_eq!(report.unsupported["document_fields"], 2);
    drop(db);
    assert_eq!(
        one::<i64>(&path, "SELECT max(id) FROM time_series_associations"),
        5
    );
    assert_eq!(
        one::<String>(&path, "SELECT name FROM system_settings"),
        "rich"
    );
}

#[test]
fn a_refused_document_changes_nothing() {
    let mut twice = golden();
    let mut area = first(&twice, "Area");
    area["id"] = lone_bus()["id"].clone();
    twice = json!({"components": {"ACBus": [lone_bus()], "Area": [area]}, "frequency": twice["frequency"]});
    refused(twice, false, "ACBus id=");

    let mut thermal = first(&golden(), "ThermalStandard");
    thermal["bus"] = json!(999_999);
    refused(
        json!({"components": {"ThermalStandard": [thermal]}}),
        false,
        "FOREIGN KEY",
    );

    // load_zone is a deferred foreign key: SQLite checks it only at the commit.
    let mut bus = lone_bus();
    bus["load_zone"] = json!(999);
    refused(buses(bus), false, "commit checks");

    let mut doc = golden();
    let raw = read_json(&sdk_fixture("case14_operations.NATURAL_UNITS.json"));
    doc["components"]["ThermalStandard"][0] = first(&raw, "ThermalStandard");
    refused(doc, false, "NATURAL_UNITS");

    let mut bus = lone_bus();
    bus["angel"] = json!(0.1);
    refused(buses(bus), true, "angel");
    refused(golden(), true, "ext");

    let row = json!({"attribute_type": "GeographicInfo", "attribute_id": 999_999,
                     "component_id": lone_bus()["id"], "component_type": "ACBus"});
    refused(
        json!({"components": {"ACBus": [lone_bus()]},
               "supplemental_attribute_associations": [row]}),
        false,
        "must be the entity_type of entities row",
    );
    refused(
        json!({"supplemental_attributes": [{"id": 7}]}),
        false,
        "no association names its type",
    );
    refused(
        json!({"supplemental_attributes": [{"id": 1.5}]}),
        false,
        "supplemental attribute: id: expected an integer",
    );
    refused(
        json!({"supplemental_attributes": [{"name": "x"}]}),
        false,
        "supplemental attribute: no id",
    );
    refused(
        json!({"supplemental_attribute_associations":
               [{"attribute_type": "GeographicInfo", "component_id": 1}]}),
        false,
        "supplemental_attribute_associations row: no attribute_id",
    );
    refused(
        json!({"components": {"ACBus": {"id": 1}}}),
        false,
        "components.ACBus: not a list",
    );
    let mut bus = lone_bus();
    bus.as_object_mut().unwrap().remove("id");
    refused(buses(bus), false, "no id");
    refused(json!([]), false, "not an object");
}

#[test]
fn an_entry_that_is_not_an_object_is_refused() {
    for section in [
        "ThermalStandard",
        "supplemental_attributes",
        "supplemental_attribute_associations",
        "plant_associations",
        "service_associations",
        "time_series_associations",
    ] {
        for value in [json!(null), json!(5), json!([1])] {
            let mut doc = golden();
            if doc["components"][section].is_array() {
                doc["components"][section]
                    .as_array_mut()
                    .unwrap()
                    .push(value);
            } else {
                if !doc[section].is_array() {
                    doc[section] = json!([]);
                }
                doc[section].as_array_mut().unwrap().push(value);
            }
            refused(doc, false, "not an object");
        }
    }
}

#[test]
fn a_second_insert_of_a_document_fails_and_keeps_the_first_copy() {
    let (dir, path, mut db) = new_db();
    db.insert_document(&golden(), false).unwrap();
    let before = dir.path().join("before.sqlite");
    Connection::open(&path)
        .unwrap()
        .execute("VACUUM INTO ?", [before.to_str().unwrap()])
        .unwrap();
    let message = db
        .insert_document(&golden(), false)
        .unwrap_err()
        .to_string();
    assert!(message.contains("already in the database"), "{message}");
    drop(db);
    assert_same_dump(&path, &before);
}

#[test]
fn numbers_come_back_as_the_same_numbers() {
    let (_dir, path, mut db) = new_db();
    let text = r#"{"id": 2, "geo_json": {"a": 9007199254740993, "b": 1e21, "c": -0.0}}"#;
    let attribute: Value = serde_json::from_str(text).unwrap();
    let doc = json!({
        "components": {"ACBus": [lone_bus()]},
        "supplemental_attributes": [attribute],
        "supplemental_attribute_associations": [{"attribute_id": 2,
            "attribute_type": "GeographicInfo", "component_id": lone_bus()["id"],
            "component_type": "ACBus"}],
    });
    db.insert_document(&doc, false).unwrap();
    drop(db);
    assert_eq!(
        one::<String>(&path, "SELECT json(value) FROM supplemental_attributes"),
        r#"{"geo_json":{"a":9007199254740993,"b":1e+21,"c":0}}"#
    );
    // An id that does not fit is refused, not rounded.
    let mut bus = lone_bus();
    bus["id"] = json!(1e21);
    refused(buses(bus), false, "expected an integer");
}

#[test]
fn a_file_with_an_integer_beyond_64_bits_is_refused() {
    let (dir, path, mut db) = new_db();
    let doc = dir.path().join("big.json");
    for number in ["18446744073709551616", "-9223372036854775809"] {
        std::fs::write(&doc, format!(r#"{{"ext": {{"a": [{number}]}}}}"#)).unwrap();
        let message = db.insert_file(&doc, false).unwrap_err().to_string();
        assert!(message.contains(number), "{message}");
        assert!(message.contains("64 bits"), "{message}");
    }
    assert_eq!(count(&path, "system_settings"), 0);
    // The limits, a float of the same size, and digits in a string are not such integers.
    let text = r#"{"name": "\" 18446744073709551616", "description": "", "frequency": 50,
        "ext": [18446744073709551615, -9223372036854775808, 18446744073709551616.0, 1e300]}"#;
    std::fs::write(&doc, text).unwrap();
    db.insert_file(&doc, false).unwrap();
}

#[test]
fn create_never_overwrites() {
    let (_dir, path) = scratch();
    std::fs::write(&path, "keep").unwrap();
    assert!(matches!(GridDb::create(&path), Err(Error::Exists(_))));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "keep");
}

#[test]
fn open_checks_the_two_numbers_of_the_database() {
    let (dir, path, db) = new_db();
    drop(db);
    assert_eq!(one::<String>(&path, "PRAGMA journal_mode"), "wal");
    GridDb::open(&path).unwrap();
    GridDb::open_read_only(&path).unwrap();
    for (pragma, message) in [
        ("application_id = 0", "application_id 0"),
        ("user_version = 1", "user_version 1"),
    ] {
        let other = dir.path().join(format!("{}.sqlite", &pragma[..4]));
        std::fs::copy(&path, &other).unwrap();
        Connection::open(&other)
            .unwrap()
            .execute_batch(&format!("PRAGMA {pragma}"))
            .unwrap();
        for result in [GridDb::open(&other), GridDb::open_read_only(&other)] {
            let error = result.err().unwrap().to_string();
            assert!(error.contains(message), "{error}");
            assert!(error.contains("again from its document"), "{error}");
        }
    }
    let missing = dir.path().join("typo.sqlite");
    assert!(GridDb::open(&missing).is_err());
    assert!(GridDb::open_read_only(&missing).is_err());
    assert!(!missing.exists());
}

#[test]
fn a_busy_database_gives_an_error_after_a_wait() {
    let (_dir, path, mut db) = new_db();
    let writer = Connection::open(&path).unwrap();
    writer.execute_batch("BEGIN IMMEDIATE").unwrap();
    let start = Instant::now();
    let message = db
        .insert_document(&golden(), false)
        .unwrap_err()
        .to_string();
    assert!(message.contains("locked"), "{message}");
    assert!(start.elapsed() >= Duration::from_secs(4));
    writer.execute_batch("ROLLBACK").unwrap();
    assert_eq!(count(&path, "entities"), 0);
    db.insert_document(&golden(), false).unwrap();
}

#[test]
fn a_portfolio_is_refused() {
    let (dir, _path, mut db) = new_db();
    let doc = dir.path().join("p.json");
    std::fs::write(&doc, r#"{"base_system_file": "base.json"}"#).unwrap();
    let message = db.insert_file(&doc, false).unwrap_err().to_string();
    assert!(message.contains("base_system_file"), "{message}");
}

#[test]
fn no_source_file_names_a_component_type_or_table() {
    let manifest = read_json(&repo().join("schema/insert_manifest.json"));
    let mut names = std::collections::BTreeSet::new();
    for (name, plan) in manifest["components"].as_object().unwrap() {
        names.insert(name.clone());
        names.insert(plan["table"].as_str().unwrap().to_owned());
    }
    for entry in std::fs::read_dir(repo().join("sdk/rust/src")).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for word in text.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
            assert!(!names.contains(word), "{}: {word}", path.display());
        }
    }
}

#[test]
#[ignore = "needs GRIDDB_CATS; run with --release"]
fn cats_gives_the_database_of_python() {
    let cats = std::path::PathBuf::from(std::env::var("GRIDDB_CATS").unwrap());
    let (dir, path) = scratch();
    let mut db = GridDb::create(&path).unwrap();
    let start = Instant::now();
    let report = db.insert_file(&cats, false).unwrap();
    println!("CATS: read and insert {:?}", start.elapsed());
    drop(db);
    let python_db = dir.path().join("python.sqlite");
    let expected = python_build(&cats, &python_db);
    assert_eq!(serde_json::to_value(&report).unwrap(), expected);
    assert_same_dump(&path, &python_db);
}

#[test]
fn each_dropped_value_is_in_the_report() {
    let vectors = read_json(&repo().join("test/dropped_fields_vectors.json"));
    let (_dir, path, mut db) = new_db();
    let report = db.insert_document(&vectors["document"], false).unwrap();
    assert_eq!(serde_json::to_value(&report).unwrap(), vectors["report"]);
    for query in vectors["positive_zero"].as_array().unwrap() {
        let value: f64 = one(&path, query.as_str().unwrap());
        assert!(value == 0.0 && value.is_sign_positive(), "{query}: {value}");
    }
}

#[test]
fn strict_refuses_a_dropped_value() {
    let vectors = read_json(&repo().join("test/dropped_fields_vectors.json"));
    let (_dir, path, mut db) = new_db();
    let others = vectors["strict_refuses"].as_array().unwrap();
    for doc in std::iter::once(&vectors["document"]).chain(others) {
        assert!(db.insert_document(doc, true).is_err(), "{doc}");
    }
    assert_eq!(count(&path, "entities"), 0);
}

#[test]
fn strict_accepts_series_whose_values_stay_out() {
    let (_dir, _path, mut db) = new_db();
    let mut plain = golden();
    plain.as_object_mut().unwrap().remove("ext");
    let rows = clean_rich()["time_series_associations"].clone();
    // Without the derived series, which strict refuses for its own reason.
    plain["time_series_associations"] = json!([rows[0], rows[2]]);

    let report = db.insert_document(&plain, true).unwrap();

    assert_eq!(report.unsupported["time_series_values"], 2);
}

#[test]
fn a_feature_keeps_its_number_type_and_its_hash() {
    let mut doc = clean_rich();
    let rows = doc["time_series_associations"].as_array_mut().unwrap();
    let mut other = rows[2].clone();
    rows[2]["features"] = json!({"scenario": 1});
    other["association_id"] = json!(9);
    other["features"] = json!({"scenario": 1.0});
    rows.push(other);
    let (_dir, path, mut db) = new_db();
    db.insert_document(&doc, false).unwrap();
    let read = db.read_document().unwrap();
    let (_dir2, again, mut db2) = new_db();
    db2.insert_document(&read, false).unwrap();

    let features: Vec<String> = read["time_series_associations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["features"].to_string())
        .filter(|f| f.contains("scenario"))
        .collect();
    assert_eq!(features, [r#"{"scenario":1}"#, r#"{"scenario":1.0}"#]);
    let sql = "SELECT group_concat(features_hash) FROM \
               (SELECT features_hash FROM feature_sets WHERE key = 'scenario' ORDER BY 1)";
    let hashes: String = one(&path, sql);
    assert_eq!(hashes.split(',').count(), 2);
    assert_eq!(one::<String>(&again, sql), hashes);
}

#[test]
fn a_feature_integer_beyond_64_bits_is_refused() {
    let mut doc = clean_rich();
    doc["time_series_associations"][2]["features"] = json!({"year": 9_223_372_036_854_775_808_u64});
    refused(doc, false, "does not fit in 64 bits");
}

#[test]
fn a_plant_name_that_is_not_a_text_is_refused() {
    let mut doc = clean_rich();
    let plant = doc["supplemental_attributes"]
        .as_array_mut()
        .unwrap()
        .last_mut()
        .unwrap();
    plant["name"] = json!(5);
    refused(doc, false, "name");
}

#[test]
fn open_keeps_the_journal_mode() {
    let (_dir, path, db) = new_db();
    drop(db);
    let mode: String = one(&path, "PRAGMA journal_mode");
    assert_eq!(mode, "wal");
    let _: String = one(&path, "PRAGMA journal_mode = DELETE");

    drop(GridDb::open(&path).unwrap());

    assert_eq!(one::<String>(&path, "PRAGMA journal_mode"), "delete");
}

/// `Y` is split over columns. A key that spells a column path is not a field, as in Python.
#[test]
fn a_key_that_spells_a_column_path_is_reported() {
    let (_dir, _path, mut db) = new_db();
    let mut doc = golden();
    doc["components"]["FixedAdmittance"][0]["Y.real"] = json!(1);
    let report = db.insert_document(&doc, false).unwrap();
    assert_eq!(report.skipped_fields["FixedAdmittance"]["Y.real"], 1);
}

#[test]
fn a_new_series_never_gets_an_id_that_a_stored_reference_names() {
    let vectors = read_json(&repo().join("test/series_id_vectors.json"));
    let (_dir, path, mut db) = new_db();
    db.insert_document(&vectors["first"], false).unwrap();
    db.insert_document(&vectors["second"], false).unwrap();

    let ids: String = one(
        &path,
        "SELECT json_group_array(id ORDER BY id) FROM time_series_associations",
    );
    assert_eq!(
        serde_json::from_str::<Value>(&ids).unwrap(),
        vectors["series_ids"]
    );
    for (id, series) in vectors["references"].as_object().unwrap() {
        let sql = format!(
            "SELECT json_extract(value, '$.geo_json.association_id') \
             FROM supplemental_attributes WHERE id = {id}"
        );
        assert_eq!(
            one::<i64>(&path, &sql),
            series.as_i64().unwrap(),
            "attribute {id}"
        );
    }
}

#[test]
fn a_reference_that_cannot_move_is_an_error() {
    let vectors = read_json(&repo().join("test/series_id_vectors.json"));
    let (_dir, path, mut db) = new_db();
    db.insert_document(&vectors["second"], false).unwrap();
    let mut next = vectors["first"].clone();
    next["supplemental_attributes"][0]["geo_json"]["association_id"] = json!(i64::MAX);

    let message = db.insert_document(&next, false).unwrap_err().to_string();

    assert!(message.contains("too large"), "{message}");
    assert_eq!(count(&path, "supplemental_attributes"), 1);
}
