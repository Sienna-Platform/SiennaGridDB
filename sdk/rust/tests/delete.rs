mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

use common::*;
use rusqlite::Connection;
use serde_json::{Value, json};
use sienna_griddb_tools::{ChangeReport, Error, GridDb, Reference, Run};

/// No broken reference is left, and what is read can be inserted again.
fn check(path: &Path, db: &GridDb) -> Value {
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
    let read = db.read_document().unwrap();
    let (_dir, _path, mut second) = new_db();
    let report = second.insert_document(&read, false).unwrap();
    assert!(report.skipped_fields.is_empty(), "{report:?}");
    assert_eq!(second.read_document().unwrap(), read);
    read
}

fn delete(db: &mut GridDb, ids: &[i64], with_dependents: bool) -> ChangeReport {
    db.delete(ids, with_dependents, Run::Write).unwrap()
}

fn refused(db: &mut GridDb, ids: &[i64]) -> Vec<Reference> {
    match db.delete(ids, false, Run::Write) {
        Err(Error::Refused { references, .. }) => references,
        other => panic!("not refused: {other:?}"),
    }
}

fn removed_ids(report: &ChangeReport) -> BTreeSet<i64> {
    let objects = report.removed.iter().filter(|i| i.key.is_none());
    objects.filter_map(|i| i.id).collect()
}

fn rows_of<'a>(report: &'a ChangeReport, kind: &str) -> Vec<&'a Value> {
    let rows = report.removed.iter().filter(|i| i.kind == kind);
    rows.filter_map(|i| i.key.as_ref()).collect()
}

/// (id, field, old, new) of each changed field.
fn changes(report: &ChangeReport) -> Vec<(i64, String, Value, Value)> {
    let mut out = Vec::new();
    for changed in &report.changed {
        for f in &changed.fields {
            let value = |v: &Option<Value>| v.clone().unwrap_or_default();
            let id = changed.item.id.unwrap();
            out.push((id, f.field.clone(), value(&f.old), value(&f.new)));
        }
    }
    out
}

fn object<'a>(doc: &'a Value, kind: &str, wanted: i64) -> &'a Value {
    all(doc, kind).iter().find(|o| id(o) == wanted).unwrap()
}

fn push(doc: &mut Value, section: &str, row: Value) {
    let list = &mut doc[section];
    if list.is_null() {
        *list = json!([]);
    }
    list.as_array_mut().unwrap().push(row);
}

fn add(doc: &mut Value, kind: &str, object: Value) {
    let list = &mut doc["components"][kind];
    if list.is_null() {
        *list = json!([]);
    }
    list.as_array_mut().unwrap().push(object);
}

/// Adds a supplemental attribute or plant of these components.
fn attribute(doc: &mut Value, kind: &str, fields: Value, components: &[i64]) {
    for component in components {
        let row = json!({"component_id": component, "component_type": "ThermalStandard",
            "attribute_id": fields["id"], "attribute_type": kind});
        push(doc, "supplemental_attribute_associations", row);
    }
    push(doc, "supplemental_attributes", fields);
}

fn thermal(doc: &Value, at: usize) -> i64 {
    id(&all(doc, "ThermalStandard")[at])
}

#[test]
fn a_generator_goes_with_its_rows_and_its_last_attribute() {
    let mut doc = clean_rich();
    let (first, second) = (thermal(&doc, 0), thermal(&doc, 1));
    let outage = |id: i64| json!({"id": id, "outage_status": 0.5});
    attribute(&mut doc, "FixedForcedOutage", outage(9201), &[first]);
    attribute(
        &mut doc,
        "FixedForcedOutage",
        outage(9202),
        &[first, second],
    );
    let (_dir, path, mut db) = inserted(&doc);

    let report = delete(&mut db, &[first], false);

    assert!(report.written);
    // The plant 9004 loses its only member.
    assert_eq!(removed_ids(&report), BTreeSet::from([first, 9004, 9201]));
    assert_eq!(
        rows_of(&report, "supplemental_attribute_associations").len(),
        3
    );
    assert_eq!(rows_of(&report, "service_associations").len(), 1);
    assert_eq!(rows_of(&report, "combined_cycle_associations").len(), 1);
    let series = rows_of(&report, "time_series_associations");
    assert_eq!(series.len(), 2);
    assert!(series.iter().all(|key| key["owner_id"] == json!(first)));
    let read = check(&path, &db);
    assert!(read["components"].to_string().contains("\"group_up\""));
    let attributes = read["supplemental_attributes"].as_array().unwrap();
    assert!(attributes.iter().any(|a| a["id"] == 9202));
    assert!(
        attributes
            .iter()
            .all(|a| a["id"] != 9201 && a["id"] != 9004)
    );
    assert_eq!(count(&path, "feature_sets"), 0);
}

#[test]
fn a_bus_in_use_is_refused_with_each_reference() {
    let doc = golden();
    let bus = all(&doc, "ThermalStandard")[0]["bus"].as_i64().unwrap();
    let (_dir, path, mut db) = inserted(&doc);
    let before = dump(&path);

    // Each required reference to the bus, from the document.
    let mut expected = BTreeSet::new();
    for (_, list) in doc["components"].as_object().unwrap() {
        for one in list.as_array().unwrap() {
            for field in ["bus", "from_id", "to_id", "star_bus"] {
                if one[field] == json!(bus) {
                    expected.insert((id(one), field.to_owned()));
                }
            }
        }
    }
    let references = refused(&mut db, &[bus]);
    assert!(references.iter().all(|r| r.to == bus));
    let found: BTreeSet<_> = references
        .iter()
        .map(|r| (r.from.id.unwrap(), r.field.clone()))
        .collect();
    assert_eq!(found, expected);
    assert_eq!(dump(&path), before);

    let message = db
        .delete(&[bus], false, Run::Preview)
        .unwrap_err()
        .to_string();
    assert!(message.contains("ThermalStandard"), "{message}");

    let report = delete(&mut db, &[bus], true);
    let removed = removed_ids(&report);
    for (user, _) in &expected {
        assert!(removed.contains(user), "{user}");
    }
    assert_eq!(count(&path, "entities") as usize, {
        let (_d, fresh, mut db) = new_db();
        db.insert_document(&doc, false).unwrap();
        count(&fresh, "entities") as usize - removed.len()
    });
    check(&path, &db);
}

#[test]
fn an_area_clears_the_field_and_deletes_no_bus() {
    let doc = golden();
    let area = id(&all(&doc, "Area")[0]);
    let users = all(&doc, "ACBus")
        .iter()
        .filter(|b| b["area"] == json!(area));
    let users: BTreeSet<i64> = users.map(id).collect();
    let (_dir, path, mut db) = inserted(&doc);

    let report = delete(&mut db, &[area], false);

    assert_eq!(removed_ids(&report), BTreeSet::from([area]));
    let changed = changes(&report);
    assert_eq!(changed.iter().map(|c| c.0).collect::<BTreeSet<_>>(), users);
    assert!(
        changed
            .iter()
            .all(|c| c.1 == "area" && c.2 == json!(area) && c.3.is_null())
    );
    check(&path, &db);
}

#[test]
fn a_cleared_field_gets_its_on_clear_values() {
    let mut doc = golden();
    let circuit = doc["components"]["TransformerCircuit"][0].clone();
    let bus = json!({"id": 9300, "name": "regulated", "number": 9300, "available": true});
    add(&mut doc, "ACBus", bus);
    let first = &mut doc["components"]["TransformerCircuit"][0];
    first["regulated_bus"] = json!(9300);
    first["regulated_bus_orientation"] = json!("FROM");
    let (_dir, path, mut db) = inserted(&doc);
    let before = db.read_document().unwrap();
    let orientation =
        object(&before, "TransformerCircuit", id(&circuit))["regulated_bus_orientation"].clone();

    let report = delete(&mut db, &[9300], false);

    let circuit = id(&circuit);
    assert_eq!(
        changes(&report),
        [
            (circuit, "regulated_bus".into(), json!(9300), Value::Null),
            (
                circuit,
                "regulated_bus_orientation".into(),
                orientation,
                json!("UNDEFINED")
            ),
        ]
    );
    check(&path, &db);
}

/// A line on the arc of the circuit of the first two-winding transformer.
fn line_beside_transformer(doc: &mut Value) -> (i64, i64, i64) {
    let transformer = all(doc, "TwoWindingTransformer")[0].clone();
    let circuit = transformer["circuit"].as_i64().unwrap();
    let arc = object(doc, "TransformerCircuit", circuit)["arc"].clone();
    let mut line = all(doc, "Line")[0].clone();
    line["id"] = json!(9400);
    line["name"] = json!("beside");
    line["arc"] = arc.clone();
    add(doc, "Line", line);
    (id(&transformer), circuit, arc.as_i64().unwrap())
}

#[test]
fn a_transformer_takes_its_circuit_and_leaves_a_shared_arc() {
    let mut doc = golden();
    let (transformer, circuit, arc) = line_beside_transformer(&mut doc);
    let (_dir, path, mut db) = inserted(&doc);

    let report = delete(&mut db, &[transformer], false);
    let removed = removed_ids(&report);
    assert!(removed.contains(&circuit) && removed.contains(&transformer));
    assert!(!removed.contains(&arc), "{removed:?}");
    check(&path, &db);

    // The line was the last user of the arc.
    let report = delete(&mut db, &[9400], false);
    assert_eq!(removed_ids(&report), BTreeSet::from([9400, arc]));
    check(&path, &db);
}

#[test]
fn a_circuit_that_two_transformers_share_refuses_the_delete_of_one() {
    let mut doc = golden();
    let two = all(&doc, "TwoWindingTransformer")[0].clone();
    let three = &mut doc["components"]["ThreeWindingTransformer"][0];
    three["primary_circuit"] = two["circuit"].clone();
    let three = id(three);
    let (_dir, path, mut db) = inserted(&doc);

    for (asked, other, field) in [
        (id(&two), three, "primary_circuit"),
        (three, id(&two), "circuit"),
    ] {
        let references = refused(&mut db, &[asked]);
        let found: Vec<_> = references
            .iter()
            .map(|r| (r.from.id.unwrap(), r.field.as_str()))
            .collect();
        assert_eq!(found, [(other, field)]);
    }
    let report = delete(&mut db, &[id(&two)], true);
    assert!(removed_ids(&report).contains(&three));
    check(&path, &db);
}

#[test]
fn several_objects_that_need_each_other_go_at_once() {
    let mut doc = golden();
    let two = id(&all(&doc, "TwoWindingTransformer")[0]);
    let three = &mut doc["components"]["ThreeWindingTransformer"][0];
    three["primary_circuit"] = all(&golden(), "TwoWindingTransformer")[0]["circuit"].clone();
    let three = id(three);
    let (_dir, path, mut db) = inserted(&doc);
    let report = delete(&mut db, &[three, two, two], false);
    assert!(removed_ids(&report).is_superset(&BTreeSet::from([two, three])));
    check(&path, &db);
}

#[test]
fn a_service_leaves_the_offers_that_name_it() {
    let mut doc = clean_rich();
    let generator = thermal(&doc, 0);
    doc["components"]["ThermalStandard"][0]["operation_cost"]["ancillary_service_offers"] =
        json!([9001, 9002]);
    let (_dir, path, mut db) = inserted(&doc);
    let read = db.read_document().unwrap();
    let old = object(&read, "ThermalStandard", generator)["operation_cost"].clone();

    let report = delete(&mut db, &[9001], false);

    let mut new = old.clone();
    new["ancillary_service_offers"] = json!([9002]);
    assert_eq!(
        changes(&report),
        [(generator, "operation_cost".into(), old, new)]
    );
    assert_eq!(rows_of(&report, "service_associations").len(), 2);
    check(&path, &db);
}

fn turbine(id: i64, name: &str, bus: &Value) -> Value {
    json!({"id": id, "name": name, "available": true, "bus": bus,
        "active_power_setpoint": 0.0, "reactive_power_setpoint": 0.0, "rating": 1.0,
        "active_power_limits": {"min": 0.0, "max": 1.0}, "base_power": 100.0,
        "power_units": "NATURAL_UNITS", "operation_cost": {"cost_type": "HYDRO_GEN",
        "fixed": 0.0, "variable_operation_cost": {"variable_cost_type": "COST", "power_units":
        "NATURAL_UNITS", "value_curve": {"curve_type": "INPUT_OUTPUT", "function_data":
        {"function_type": "LINEAR", "constant_term": 0.0, "proportional_term": 1.0}}}}})
}

#[test]
fn ids_leave_lists_and_json_data_of_each_kind() {
    let mut doc = golden();
    let (first, second) = (thermal(&doc, 0), thermal(&doc, 1));
    let bus = all(&doc, "ThermalStandard")[0]["bus"].clone();
    let load = id(&all(&doc, "StandardLoad")[0]);
    doc["components"]["Area"][0]["out_of_area_load_ids"] = json!([load]);
    add(&mut doc, "HydroTurbine", turbine(9501, "t1", &bus));
    add(&mut doc, "HydroTurbine", turbine(9502, "t2", &bus));
    add(
        &mut doc,
        "HydroReservoir",
        json!({"id": 9500, "name": "lake", "available": true,
            "storage_level_limits": {"min": 0.0, "max": 1.0}, "initial_level": 0.5,
            "inflow": 0.0, "outflow": 0.0, "intake_elevation": 1.0,
            "head_to_volume_factor": {"function_type": "LINEAR", "constant_term": 0.0,
                "proportional_term": 1.0},
            "operation_cost": {"cost_type": "HYDRO_RES"},
            "upstream_turbines": [9501, 9502]}),
    );
    attribute(
        &mut doc,
        "HydroPowerPlant",
        json!({"id": 9503, "name": "dam", "unit_group_map": {"1": [9501, 9502], "2": [9501]}}),
        &[second],
    );
    let firing =
        |unit: i64| json!({"unit_id": unit, "active_power_limits": {"min": 0.0, "max": 4.0}});
    attribute(
        &mut doc,
        "CombinedCycleBlock",
        json!({"id": 9504, "name": "cc", "configuration": "SingleShaftCombustionSteam",
            "duct_firing": [firing(first), firing(second)]}),
        &[second],
    );
    attribute(
        &mut doc,
        "FixedForcedOutage",
        json!({"id": 9505, "outage_status": 1.0, "monitored_components": [9501, second]}),
        &[second],
    );
    let (_dir, path, mut db) = inserted(&doc);

    let report = delete(&mut db, &[9501, load, first], false);

    let changed = changes(&report);
    let new_of = |id: i64, field: &str| {
        let found = changed.iter().find(|c| c.0 == id && c.1 == field);
        found
            .unwrap_or_else(|| panic!("{id} {field}: {changed:?}"))
            .3
            .clone()
    };
    assert_eq!(new_of(9500, "upstream_turbines"), json!([9502]));
    assert_eq!(
        new_of(9503, "unit_group_map"),
        json!({"1": [9502], "2": []})
    );
    assert_eq!(new_of(9504, "duct_firing").as_array().unwrap().len(), 1);
    assert_eq!(new_of(9505, "monitored_components"), json!([second]));
    let area = id(&all(&doc, "Area")[0]);
    assert_eq!(new_of(area, "out_of_area_load_ids"), json!([]));
    assert_eq!(changed.len(), 5);
    check(&path, &db);
}

#[test]
fn a_required_reference_in_json_data_takes_its_object() {
    let mut doc = golden();
    let generator = thermal(&doc, 0);
    let bus = json!({"id": 9300, "name": "regulated", "number": 9300, "available": true});
    add(&mut doc, "ACBus", bus);
    attribute(
        &mut doc,
        "HybridPowerPlant",
        json!({"id": 9600, "name": "hybrid", "bus": 9300}),
        &[generator],
    );
    let (_dir, path, mut db) = inserted(&doc);

    let references = refused(&mut db, &[9300]);
    assert_eq!(references.len(), 1);
    assert_eq!(references[0].from.name.as_deref(), Some("hybrid"));
    assert_eq!(references[0].field, "bus");

    let report = delete(&mut db, &[9300], true);
    assert_eq!(removed_ids(&report), BTreeSet::from([9300, 9600]));
    check(&path, &db);
}

/// The column takes NULL, but the schema requires the field.
#[test]
fn a_field_that_the_schema_requires_is_not_cleared() {
    let mut doc = golden();
    let bus =
        |id: i64| json!({"id": id, "name": format!("n{id}"), "number": id, "available": true});
    add(&mut doc, "ACBus", bus(9301));
    add(&mut doc, "ACBus", bus(9302));
    add(
        &mut doc,
        "NodalACTransportTechnology",
        json!({"id": 9800, "name": "tie", "available": true, "power_systems_type": "AC",
            "financial_data": {"capital_recovery_period": 30, "technology_base_year": 2030,
                "debt_fraction": 0.5, "debt_rate": 0.05, "return_on_equity": 0.1, "tax_rate": 0.2},
            "start_node": 9301, "end_node": 9302}),
    );
    let (_dir, path, mut db) = inserted(&doc);

    let references = refused(&mut db, &[9302]);
    assert_eq!(references.len(), 1);
    assert_eq!(
        (references[0].field.as_str(), references[0].to),
        ("end_node", 9302)
    );
    let report = delete(&mut db, &[9302], true);
    assert_eq!(removed_ids(&report), BTreeSet::from([9302, 9800]));
    check(&path, &db);
}

#[test]
fn names_leave_their_places_when_no_object_keeps_them() {
    let mut doc = clean_rich();
    let line = all(&doc, "Line")[0].clone();
    let name = line["name"].as_str().unwrap().to_owned();
    let (first, second) = (thermal(&doc, 0), thermal(&doc, 1));
    let names: Vec<Value> = [0, 1]
        .map(|at| all(&doc, "ThermalStandard")[at]["name"].clone())
        .into();
    let existing = json!([names[0], names[1]]);
    attribute(
        &mut doc,
        "ExistingDevices",
        json!({"id": 9700, "existing_devices": existing}),
        &[second],
    );
    attribute(
        &mut doc,
        "RetirementPotential",
        json!({"id": 9701, "eligible_generators": existing,
            "retirement_cost": {"curve_type": "INPUT_OUTPUT", "function_data":
                {"function_type": "LINEAR", "constant_term": 0.0, "proportional_term": 1.0}},
            "build_year": {names[0].as_str().unwrap(): 2000, names[1].as_str().unwrap(): 2001}}),
        &[second],
    );
    // A load with the name of the line: the name stays.
    doc["components"]["StandardLoad"][0]["name"] = json!(name);
    let load = id(&all(&doc, "StandardLoad")[0]);
    let (_dir, path, mut db) = inserted(&doc);

    let report = delete(&mut db, &[id(&line)], false);
    assert!(changes(&report).is_empty(), "{report:?}");

    let report = delete(&mut db, &[first], false);
    let changed = changes(&report);
    let new_of = |id: i64, field: &str| {
        let found = changed.iter().find(|c| c.0 == id && c.1 == field);
        found
            .unwrap_or_else(|| panic!("{id} {field}: {changed:?}"))
            .3
            .clone()
    };
    assert_eq!(new_of(9700, "existing_devices"), json!([names[1]]));
    assert_eq!(new_of(9701, "eligible_generators"), json!([names[1]]));
    assert_eq!(
        new_of(9701, "build_year"),
        json!({names[1].as_str().unwrap(): 2001})
    );
    assert_eq!(changed.len(), 3);

    // Now the load is the only object with the name of the line.
    let report = delete(&mut db, &[load], false);
    let changed = changes(&report);
    assert_eq!(changed.len(), 1, "{changed:?}");
    assert_eq!((changed[0].0, changed[0].3.clone()), (9003, json!({})));
    check(&path, &db);
}

#[test]
fn reservoir_connections_go_with_their_objects() {
    let mut doc = golden();
    let bus = all(&doc, "ThermalStandard")[0]["bus"].clone();
    add(&mut doc, "HydroTurbine", turbine(9501, "t1", &bus));
    add(&mut doc, "HydroTurbine", turbine(9502, "t2", &bus));
    let (_dir, path, mut db) = inserted(&doc);
    let sql = "INSERT INTO hydro_reservoir_connections VALUES (9501, 9502)";
    Connection::open(&path).unwrap().execute(sql, []).unwrap();

    let report = delete(&mut db, &[9502], false);

    assert_eq!(
        rows_of(&report, "hydro_reservoir_connections"),
        [&json!({"source_id": 9501, "sink_id": 9502})]
    );
    check(&path, &db);
}

#[test]
fn a_series_that_cost_data_of_a_kept_object_names_is_a_reference() {
    let mut doc = clean_rich();
    let (first, second) = (thermal(&doc, 0), thermal(&doc, 1));
    doc["components"]["ThermalStandard"][1]["operation_cost"]["fuel_curve_association_id"] =
        json!(3);
    let (_dir, path, mut db) = inserted(&doc);

    let references = refused(&mut db, &[first]);
    assert_eq!(references.len(), 1);
    assert_eq!(references[0].from.id, Some(second));
    assert_eq!(
        (references[0].field.as_str(), references[0].to),
        ("operation_cost", first)
    );

    let report = delete(&mut db, &[first], true);
    assert!(removed_ids(&report).contains(&second));
    check(&path, &db);
}

#[test]
fn a_series_that_cost_data_of_a_plant_names_is_a_reference() {
    let mut doc = clean_rich();
    let (first, second) = (thermal(&doc, 0), thermal(&doc, 1));
    attribute(
        &mut doc,
        "HybridPowerPlant",
        json!({"id": 9601, "name": "hybrid",
            "operation_cost": {"fuel_curve_association_id": 3}}),
        &[second],
    );
    let (_dir, path, mut db) = inserted(&doc);

    let references = refused(&mut db, &[first]);
    assert_eq!(references.len(), 1);
    assert_eq!(references[0].from.id, Some(9601));
    assert_eq!(references[0].to, first);

    check(&path, &db);
}

#[test]
fn a_series_reference_in_any_stored_data_is_a_reference() {
    let mut doc = clean_rich();
    let (first, second) = (thermal(&doc, 0), thermal(&doc, 1));
    attribute(
        &mut doc,
        "GeographicInfo",
        json!({"id": 9602, "geo_json": {"deep": [{"shape_association_id": 3}]}}),
        &[second],
    );
    let (_dir, _path, mut db) = inserted(&doc);

    let error = db.delete(&[first], false, Run::Write).unwrap_err();
    let message = error.to_string();
    let Error::Refused { references, .. } = error else {
        panic!("{message}");
    };
    assert_eq!(references[0].series.as_ref().unwrap().id, Some(3));
    assert!(message.contains("GeographicInfo id=9602"), "{message}");
    // The refusal names the series, not only its owner.
    assert!(
        message.contains(&format!(
            "-> {first} (time series id=3 name=max_active_power)"
        )),
        "{message}"
    );
}

/// The series is the only link from the reservoir to the set.
#[test]
fn an_object_that_only_a_series_links_goes_with_dependents() {
    let mut doc = clean_rich();
    let first = thermal(&doc, 0);
    add(
        &mut doc,
        "HydroReservoir",
        json!({"id": 9500, "name": "lake", "available": true,
            "storage_level_limits": {"min": 0.0, "max": 1.0}, "initial_level": 0.5,
            "inflow": 0.0, "outflow": 0.0, "intake_elevation": 1.0,
            "head_to_volume_factor": {"function_type": "LINEAR", "constant_term": 0.0,
                "proportional_term": 1.0},
            "operation_cost": {"cost_type": "HYDRO_RES", "fuel_curve_association_id": 3}}),
    );
    let (_dir, path, mut db) = inserted(&doc);

    let report = delete(&mut db, &[first], true);
    assert!(removed_ids(&report).contains(&9500));
    check(&path, &db);
}

#[test]
fn stored_series_values_refuse_the_delete() {
    let doc = clean_rich();
    let first = thermal(&doc, 0);
    let (_dir, path, mut db) = inserted(&doc);
    let conn = Connection::open(&path).unwrap();
    conn.execute("UPDATE time_series_stores SET values_prefix = 'ts_1_'", [])
        .unwrap();
    let before = dump(&path);

    let error = db.delete(&[first], true, Run::Write).unwrap_err();
    assert!(matches!(error, Error::Refused { .. }), "{error}");
    assert!(error.to_string().contains("values"), "{error}");
    assert_eq!(dump(&path), before);
}

#[test]
fn a_preview_reports_the_same_and_writes_nothing() {
    let doc = clean_rich();
    let area = id(&all(&doc, "Area")[0]);
    let ids = [thermal(&doc, 0), area, 9001];
    let (_dir, path, mut db) = inserted(&doc);
    let before = dump(&path);

    let preview = db.delete(&ids, true, Run::Preview).unwrap();
    assert!(!preview.written);
    assert_eq!(dump(&path), before);
    let mut written = delete(&mut db, &ids, true);
    written.written = false;
    assert_eq!(
        serde_json::to_value(&written).unwrap(),
        serde_json::to_value(&preview).unwrap()
    );
}

#[test]
fn an_unknown_id_is_not_found() {
    let (_dir, path, mut db) = inserted(&golden());
    let before = dump(&path);
    let area = id(&all(&golden(), "Area")[0]);
    let error = db
        .delete(&[area, 77777, 88888], true, Run::Write)
        .unwrap_err();
    assert!(
        matches!(&error, Error::NotFound(ids) if ids == &[77777, 88888]),
        "{error}"
    );
    assert_eq!(dump(&path), before);
}

#[test]
fn a_second_writer_gets_an_error_and_nothing_changes() {
    let doc = golden();
    let area = id(&all(&doc, "Area")[0]);
    let (_dir, path, mut db) = inserted(&doc);
    let other = Connection::open(&path).unwrap();
    other.execute_batch("BEGIN IMMEDIATE").unwrap();
    let error = db.delete(&[area], false, Run::Write).unwrap_err();
    assert!(matches!(error, Error::Busy), "{error:?}");
}

#[test]
#[ignore = "needs GRIDDB_CATS; run with --release"]
fn cats_deletes_one_object_in_time() {
    let cats = PathBuf::from(std::env::var("GRIDDB_CATS").unwrap());
    let (_dir, path, mut db) = new_db();
    db.insert_file(&cats, false).unwrap();
    let doc = read_json(&cats);
    let area = id(&all(&doc, "Area")[0]);
    let generator = thermal(&doc, 0);
    let bus = all(&doc, "ThermalStandard")[1]["bus"].as_i64().unwrap();
    for (what, ids, with_dependents) in [
        ("one generator", [generator], false),
        ("one bus with dependents", [bus], true),
        ("an area", [area], false),
    ] {
        let start = Instant::now();
        let report = db.delete(&ids, with_dependents, Run::Write).unwrap();
        let time = start.elapsed();
        println!(
            "CATS delete {what}: {time:?}, {} removed, {} changed",
            report.removed.len(),
            report.changed.len()
        );
        // The target is for one object. The other two deletes change many objects.
        if what == "one generator" {
            assert!(time.as_millis() < 100, "{what}: {time:?}");
        }
    }
    check(&path, &db);
}
