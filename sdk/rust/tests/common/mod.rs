#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use rusqlite::Connection;
use serde_json::{Value, json};
use sienna_griddb_tools::GridDb;
use tempfile::TempDir;

pub fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn fixture(name: &str) -> PathBuf {
    repo().join("test/fixtures/insert").join(name)
}

/// A fixture of power-openapi-models. CI checks it out inside the repository; else it is
/// beside the repository.
pub fn sdk_fixture(name: &str) -> PathBuf {
    let nested = repo().join("power-openapi-models");
    let root = if nested.is_dir() {
        nested
    } else {
        repo().join("../power-openapi-models")
    };
    root.join("fixtures").join(name)
}

pub fn read_json(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
        panic!(
            "{}: {e} (run python3 test/prepare_fixtures.py)",
            path.display()
        )
    });
    serde_json::from_str(&text).unwrap()
}

pub fn golden() -> Value {
    read_json(&fixture("case14_NATURAL_UNITS.json"))
}

pub fn first(doc: &Value, type_name: &str) -> Value {
    doc["components"][type_name][0].clone()
}

/// The first golden bus without its area and load zone, so it inserts on its own.
pub fn lone_bus() -> Value {
    let mut bus = first(&golden(), "ACBus");
    let fields = bus.as_object_mut().unwrap();
    fields.remove("area");
    fields.remove("load_zone");
    bus
}

pub fn scratch() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.sqlite");
    (dir, path)
}

pub fn new_db() -> (TempDir, PathBuf, GridDb) {
    let (dir, path) = scratch();
    let db = GridDb::create(&path).unwrap();
    (dir, path, db)
}

pub fn inserted(doc: &Value) -> (TempDir, PathBuf, GridDb) {
    let (dir, path, mut db) = new_db();
    db.insert_document(doc, false).unwrap();
    (dir, path, db)
}

pub fn id(value: &Value) -> i64 {
    value["id"].as_i64().unwrap()
}

/// The components of one type.
pub fn all<'a>(doc: &'a Value, kind: &str) -> &'a [Value] {
    doc["components"][kind]
        .as_array()
        .map_or(&[], Vec::as_slice)
}

pub fn count(path: &Path, table: &str) -> i64 {
    one(path, &format!("SELECT count(*) FROM {table}"))
}

pub fn one<T: rusqlite::types::FromSql>(path: &Path, sql: &str) -> T {
    let conn = Connection::open(path).unwrap();
    conn.query_row(sql, [], |row| row.get(0)).unwrap()
}

/// Runs Python with the repository's SDK and scripts on its path.
pub fn python(args: &[&str]) -> String {
    let path = std::env::join_paths([repo().join("sdk/python/src"), repo().join("scripts")]);
    let out = Command::new("python3")
        .args(args)
        .env("PYTHONPATH", path.unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "python3 {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn dump_text(path: &Path) -> String {
    let script = repo().join("scripts/canonical_dump.py");
    python(&[script.to_str().unwrap(), path.to_str().unwrap()])
}

pub fn dump(path: &Path) -> Value {
    serde_json::from_str(&dump_text(path)).unwrap()
}

/// Builds `doc_path` with the Python SDK and returns its report.
pub fn python_build(doc_path: &Path, out: &Path) -> Value {
    let text = python(&[
        "-m",
        "sienna_griddb_tools",
        "build",
        doc_path.to_str().unwrap(),
        out.to_str().unwrap(),
    ]);
    serde_json::from_str(&text).unwrap()
}

pub fn assert_same_dump(left: &Path, right: &Path) {
    // The text, not the parsed values: 0.0 and -0.0 are equal numbers.
    let (left, right) = (dump_text(left), dump_text(right));
    if left != right {
        let parse = |text: &str| serde_json::from_str::<Value>(text).unwrap();
        let (left, right) = (parse(&left), parse(&right));
        for (table, rows) in right.as_object().unwrap() {
            let (this, other) = (left[table].to_string(), rows.to_string());
            assert!(this == other, "dump differs in table {table}");
        }
        panic!("the dump text differs");
    }
}

/// The golden document with all that the golden one lacks: services, a plant, time series with
/// features, a derived series that cost data refers to, and data that is not stored.
pub fn rich() -> Value {
    let mut doc = golden();
    let thermal = first(&doc, "ThermalStandard")["id"].clone();
    let line = first(&doc, "Line");
    let (online, group, plant) = (9001, 9002, 9004);
    let components = doc["components"].as_object_mut().unwrap();
    components["ThermalStandard"][0]["dynamic_injector"] = json!(5);
    components["ThermalStandard"][0]["typo"] = json!("x");
    components["ThermalStandard"][0]["operation_cost"]["fuel_curve_association_id"] = json!(8);
    components["ThermalStandard"][0]["operation_cost"]["other_association_id"] = json!(99);
    components.insert(
        "OnlineReserve".into(),
        json!([{"id": online, "name": "online_up", "available": true, "time_frame": 5.0,
                "requirement": 10, "reserve_direction": "UP"}]),
    );
    components.insert(
        "GroupReserve".into(),
        json!([{"id": group, "name": "group_up", "available": true, "requirement": 0.0,
                "reserve_direction": "UP"}]),
    );
    components.insert("AGC".into(), json!([{"id": 9100, "name": "agc"}, null]));
    let mut interface = json!({"id": 9003, "name": "IFACE", "available": true,
        "active_power_flow_limits": {"min": -100.0, "max": 100.0}, "violation_penalty": 1e5,
        "base_power": 100.0, "power_units": "NATURAL_UNITS"});
    interface["direction_mapping"] = json!({ line["name"].as_str().unwrap(): -1 });
    components.insert("TransmissionInterface".into(), json!([interface]));
    doc["service_associations"] = json!([
        {"service_id": online, "entity_id": thermal},
        {"service_id": group, "entity_id": online},
        {"service_id": 9003, "entity_id": line["id"]},
        {"service_id": 9100, "entity_id": online},
    ]);
    doc["supplemental_attributes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": plant, "name": "cc1", "configuration": "SeparateShaftCombustionSteam"}));
    doc["supplemental_attribute_associations"]
        .as_array_mut()
        .unwrap()
        .push(
            json!({"component_id": thermal, "component_type": "ThermalStandard",
            "attribute_id": plant, "attribute_type": "CombinedCycleBlock"}),
        );
    doc["combined_cycle_associations"] =
        json!([{"plant_id": plant, "entity_id": thermal, "role": "CT", "hrsg_index": 1}]);
    let series = |id: i64, kind: &str, features: Value| {
        json!({"association_id": id, "owner_id": thermal, "owner_type": "ThermalStandard",
            "owner_category": "Component", "time_series_type": kind, "name": "max_active_power",
            "features": features, "uri": "ab", "data_hash": "ab".repeat(32), "element_shape": [],
            "array_shape": [24], "initial_timestamp": "2019-01-01T00:00:00.000",
            "resolution": "PT1H", "length": 24, "unit_system": "COMPONENT_BASE",
            "quantity_kind": "active_power", "per_unit_of": "base_power",
            "time_reference": "zoneless"})
    };
    let features = json!({"year": 2030, "scale": 1.0, "high": true, "case": "a"});
    let mut derived = series(8, "DeterministicSingleTimeSeries", features.clone());
    derived["interval"] = json!("PT1H");
    derived["horizon"] = json!("PT2H");
    derived["count"] = json!(2);
    doc["time_series_associations"] = json!([
        series(3, "SingleTimeSeries", features),
        derived,
        series(4, "SingleTimeSeries", json!({"year": 2030.0})),
    ]);
    doc["frequency"] = json!(60);
    doc["name"] = json!("rich");
    doc["investment_schedule"] = json!({"2030": {}});
    doc
}

/// `rich` without its reference to a series that does not exist.
pub fn clean_rich() -> Value {
    let mut doc = rich();
    let cost = &mut doc["components"]["ThermalStandard"][0]["operation_cost"];
    let cost = cost.as_object_mut().unwrap();
    cost.remove("other_association_id");
    doc
}
