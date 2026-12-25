use super::*;
use crate::{db, insert};

/// No public call gives `apply` both a kept object and `with_dependents`.
#[test]
fn a_kept_object_that_needs_a_removed_one_ends_in_a_refusal() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../test/fixtures/insert/case14_NATURAL_UNITS.json"
    );
    let mut doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let units = &doc["components"]["ThermalStandard"];
    let (first, second) = (units[0]["id"].clone(), units[1]["id"].clone());
    doc["components"]["ThermalStandard"][1]["operation_cost"]["fuel_curve_association_id"] =
        json!(3);
    doc["time_series_associations"] = json!([{"association_id": 3, "owner_id": first,
        "owner_type": "ThermalStandard", "owner_category": "Component",
        "time_series_type": "SingleTimeSeries", "name": "max_active_power", "features": {},
        "uri": "ab", "data_hash": "ab".repeat(32), "element_shape": [], "array_shape": [24],
        "initial_timestamp": "2019-01-01T00:00:00.000", "resolution": "PT1H", "length": 24}]);
    let conn = db::in_memory().unwrap();
    let manifest = manifest().unwrap();
    insert::document(&conn, manifest, &doc, false, None).unwrap();
    let keep = BTreeSet::from([int_of(&second).unwrap()]);

    let result = apply(&conn, manifest, &[int_of(&first).unwrap()], true, &keep);

    assert!(
        matches!(result, Err(Error::Refused { .. })),
        "{:?}",
        result.map(|r| r.removed)
    );
}
