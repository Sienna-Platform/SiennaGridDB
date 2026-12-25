"""Tests for scripts/insert_manifest.py (SDK component -> INSERT manifest)."""

import sqlite3
import subprocess
import sys

import pytest

from conftest import SCHEMA_DIR, SCHEMAS_PATH, SCRIPTS_DIR, load_schemas_json

sys.path.insert(0, str(SCRIPTS_DIR))
from check_units_sync import build_db
from insert_manifest import (
    ManifestError,
    build_manifest,
    component_entry,
    compute_ranks,
    default_literal,
    integer_paths,
    load_inputs,
    render,
)
from generate_sql_schema import resolve_ref, supplemental_schemas


@pytest.fixture(scope="module")
def manifest():
    return build_manifest(str(SCHEMAS_PATH))


@pytest.fixture(scope="module")
def component_files():
    tables = load_inputs()["schema_map"]
    return {c["component"]: c["file"] for comps in tables.values() for c in comps}


def test_every_schema_property_is_classified_exactly_once(manifest, component_files):
    for name, entry in manifest["components"].items():
        props = set(load_schemas_json(component_files[name])["properties"])
        roots = {b["path"].split(".")[0] for b in entry["bindings"]}
        attrs = {a["field"] for a in entry["attributes"]}
        groups = [roots, attrs, set(entry["skip"])]
        assert set().union(*groups) == props, name
        assert sum(len(g) for g in groups) == len(props), f"{name}: overlapping classes"


def test_first_binding_is_the_id(manifest):
    for name, entry in manifest["components"].items():
        assert entry["bindings"][0] == {"path": "id", "encode": "int"}, name


def test_placeholders_match_bindings(manifest):
    for name, entry in manifest["components"].items():
        assert entry["row_sql"].count("?") == len(entry["bindings"]), name
        assert entry["entity_sql"].count("?") == 1, name
    for section in manifest["associations"]:
        assert section["row_sql"].count("?") == len(section["bindings"])


def test_every_statement_prepares_on_a_fresh_database(manifest, db):
    statements = [manifest["attribute_sql"]]
    statements += (
        manifest["supplemental_attributes"]["plant_sql"],
        manifest["supplemental_attributes"]["attribute_sql"],
    )
    for entry in manifest["components"].values():
        statements += [entry["entity_sql"], entry["row_sql"]]
    statements += [s["row_sql"] for s in manifest["associations"]]
    for sql in statements:
        db.execute("EXPLAIN " + sql, [None] * sql.count("?"))


def test_ranks_respect_foreign_keys(manifest, db):
    rank_by_table = {e["table"]: e["rank"] for e in manifest["components"].values()}
    for table, rank in rank_by_table.items():
        for row in db.execute(f"PRAGMA foreign_key_list('{table}')"):
            ref = row[2]
            if ref in rank_by_table and ref != table:
                assert rank > rank_by_table[ref], f"{table} -> {ref}"


def test_fk_cycle_is_an_error():
    conn = sqlite3.connect(":memory:")
    conn.executescript(
        "CREATE TABLE a (id INTEGER PRIMARY KEY, b_id INTEGER REFERENCES b (id));"
        "CREATE TABLE b (id INTEGER PRIMARY KEY, a_id INTEGER REFERENCES a (id));"
    )
    with pytest.raises(ManifestError, match="cycle"):
        compute_ranks(conn, {"a": [], "b": []})


def test_schema_default_wins_over_db_default():
    assert default_literal({"default": 5}, {"default": "7"}) == "5"
    assert default_literal({"default": "OT"}, {"default": None}) == "'OT'"
    assert default_literal({}, {"default": "7"}) == "7"
    assert default_literal({}, {"default": None}) is None


def test_defaulted_columns_coalesce(manifest):
    sql = manifest["components"]["ThermalStandard"]["row_sql"]
    assert "COALESCE(?, 'OT')" in sql
    assert "COALESCE(?, 'OTHER')" in sql


def test_constants_are_inlined(manifest):
    assert manifest["components"]["TwoTerminalLCCLine"]["row_sql"].endswith("'LCC')")
    assert manifest["components"]["TwoTerminalVSCLine"]["row_sql"].endswith("'VSC')")


def test_derived_columns_bind_json_paths(manifest):
    paths = [b["path"] for b in manifest["components"]["AreaInterchange"]["bindings"]]
    assert "flow_limits.from_to" in paths
    assert "flow_limits.to_from" in paths


def _area_interchange_entry(inputs):
    conn = build_db(SCHEMA_DIR)
    comp = {"component": "AreaInterchange", "file": "Operations/Branch/AreaInterchange.json"}
    return component_entry(conn, str(SCHEMAS_PATH), inputs, "transmission_interchanges", comp, 0, {})


def test_not_null_column_without_source_blocks_generation():
    inputs = load_inputs()
    cfg = inputs["codegen"]["transmission_interchanges"]
    del cfg["decomposed"]
    cfg["skip"] = [*cfg.get("skip", []), "flow_limits"]
    with pytest.raises(ManifestError, match="max_flow_from"):
        _area_interchange_entry(inputs)


def test_property_with_no_disposition_blocks_generation():
    inputs = load_inputs()
    del inputs["codegen"]["transmission_interchanges"]["decomposed"]
    with pytest.raises(ManifestError, match=r"AreaInterchange\.flow_limits"):
        _area_interchange_entry(inputs)


def _attributes(manifest, component):
    return {a["field"]: a for a in manifest["components"][component]["attributes"]}


def test_attribute_units(manifest):
    """Each attribute carries the arms generate_sql_schema.py registers: a fixed
    unit under "", or one arm per value of the row's own unit field."""
    lcc = _attributes(manifest, "TwoTerminalLCCLine")
    assert lcc["rectifier_rc"]["unit_field"] is None
    assert lcc["rectifier_rc"]["arms"] == {"": {"unit": "ohm", "quantity_kind": "Resistance"}}
    vsc = _attributes(manifest, "TwoTerminalVSCLine")
    assert vsc["reactive_power_setpoint_to"]["unit_field"] == "power_units"
    assert vsc["reactive_power_setpoint_to"]["arms"] == {
        "COMPONENT_BASE": {"unit": "pu", "quantity_kind": "ReactivePower"},
        "NATURAL_UNITS": {"unit": "MVAr", "quantity_kind": "ReactivePower"},
    }
    reservoir = _attributes(manifest, "HydroReservoir")
    assert reservoir["upstream_turbines"]["exempt"] is True
    assert reservoir["upstream_turbines"]["arms"] == {}


def test_attribute_arms_match_the_registry(manifest, db):
    """The runtimes write exactly the (unit, quantity_kind) pairs the registry
    holds for the name, so the attributes unit trigger never rejects them."""
    registered = set(db.execute(
        "SELECT column_name, unit, quantity_kind FROM unit_conventions "
        "WHERE table_name = 'attributes'"
    ).fetchall())
    for name, entry in manifest["components"].items():
        for attr in entry["attributes"]:
            for arm in attr["arms"].values():
                key = (attr["field"], arm["unit"], arm["quantity_kind"])
                assert key in registered, f"{name}: {key}"


def test_vocabulary(manifest):
    types = {t["name"]: t for t in manifest["vocabulary"]["entity_types"]}
    assert types["ACBus"]["is_topology"] is True
    assert types["DCBus"]["is_dc"] is True
    assert "ImpedanceCorrectionData" in types
    assert "OT" in manifest["vocabulary"]["prime_mover_types"]
    assert "OTHER" in manifest["vocabulary"]["fuels"]


def test_unsupported_sections(manifest):
    assert set(manifest["unsupported_sections"]) == {
        "aggregation",
        "data_source",
        "ext",
        "investment_schedule",
        "requirements_associations",
        "voltage_control_associations",
    }


def test_time_series_entry(manifest):
    """The association id binds to id, the feature map to its hash, owner_id is the reference."""
    ts = manifest["time_series"]
    columns = ts["row_sql"].split("(")[1].split(")")[0].split(", ")
    paths = {b["path"]: (c, b["encode"]) for b, c in zip(ts["bindings"], columns)}
    assert paths["association_id"] == ("id", "int")
    assert paths["features"] == ("features_hash", "features_hash")
    assert ts["references"] == ["owner_id"]
    # Each export view unites infrastore's per-store views, which GridDB's views read.
    assert all('"{prefix}all_' in arm for arm in ts["export_views"].values())
    assert all("time_series_export_series" in sql for sql in ts["views_sql"])
    assert set(ts["unsupported_types"]) == {
        "DeterministicSingleTimeSeries",
        "NonSequentialTimeSeries",
    }


def test_association_references_are_the_foreign_key_columns(manifest):
    """SDKs skip a row whose reference names a component with no table."""
    refs = {a["section"]: a["references"] for a in manifest["associations"]}
    assert refs["supplemental_attribute_associations"] == ["component_id", "attribute_id"]
    assert refs["combined_cycle_associations"] == ["plant_id", "entity_id"]


def test_render_is_deterministic():
    assert render(build_manifest(str(SCHEMAS_PATH))) == render(
        build_manifest(str(SCHEMAS_PATH))
    )


def test_checked_in_manifest_is_current():
    result = subprocess.run(
        [
            sys.executable,
            str(SCRIPTS_DIR / "generate_insert_manifest.py"),
            "--schemas-path",
            str(SCHEMAS_PATH),
            "--check",
        ],
        capture_output=True,
        text=True,
    )
    assert result.returncode == 0, result.stderr



# ---------------------------------------------------------------- read and delete keys


def test_application_id(manifest, db):
    assert manifest["schema_application_id"] == db.execute("PRAGMA application_id").fetchone()[0]
    assert manifest["schema_application_id"] == 1397161985


def test_columns_match_bindings(manifest, db):
    assert len(manifest["components"]) == 53
    for name, entry in manifest["components"].items():
        assert len(entry["columns"]) == len(entry["bindings"]), name
        real = {r[1] for r in db.execute(f"PRAGMA table_info('{entry['table']}')")}
        assert set(entry["columns"]) | set(entry["constants"]) <= real, name
        names = entry["row_sql"].split("(", 1)[1].split(")")[0].split(", ")
        assert names == entry["columns"] + sorted(entry["constants"]), name
    for section in [*manifest["associations"], manifest["time_series"]]:
        names = section["row_sql"].split("(", 1)[1].split(")")[0].split(", ")
        assert names == section["columns"], section["section"]
        assert len(section["columns"]) == len(section["bindings"])


def test_defaults(manifest):
    components = manifest["components"]
    assert components["Line"]["defaults"]["parameter_units"] == "COMPONENT_BASE"
    assert components["Line"]["defaults"]["available"] is True
    assert components["Line"]["defaults"]["g"] == {"from": 0, "to": 0}
    assert components["ThermalStandard"]["defaults"]["time_at_status"] == 600000.0
    assert manifest["time_series"]["defaults"]["element_shape"] == []
    for name, entry in components.items():
        coalesced = entry["row_sql"].count("COALESCE(")
        assert len(entry["defaults"]) == coalesced, name


def test_constants(manifest):
    components = manifest["components"]
    assert components["TwoTerminalLCCLine"]["constants"] == {"converter_type": "LCC"}
    assert components["Line"]["constants"] == {}


def test_required(manifest):
    """A required field whose column takes NULL: only this list says it is required."""
    components = manifest["components"]
    assert "start_node" in components["NodalACTransportTechnology"]["required"]
    assert "remote_regulated_bus" not in components["ThermalStandard"]["required"]
    assert "eligible_generators" in manifest["supplemental_attributes"]["required"][
        "RetirementPotential"
    ]


def test_supplemental_fields(manifest):
    """An update refuses a field that is not in this list."""
    fields = manifest["supplemental_attributes"]["fields"]
    assert {"id", "name", "unit_group_map"} <= set(fields["HydroPowerPlant"])
    for kind, required in manifest["supplemental_attributes"]["required"].items():
        assert set(required) <= set(fields[kind]), kind


def test_integers(manifest):
    components = manifest["components"]
    thermal = components["ThermalStandard"]["integers"]
    assert "operation_cost.variable_operation_cost.energy_input_cost.association_id" in thermal
    assert "operation_cost.ancillary_service_offers.*" in thermal
    assert "operation_cost.fixed" not in thermal
    assert "bus" not in thermal  # an integer column, not a path inside JSON
    assert "remote_regulated_bus_from" in components["TwoTerminalVSCLine"]["integers"]
    plants = manifest["supplemental_attributes"]["integers"]
    assert "unit_group_map.*.*" in plants["HydroPowerPlant"]
    assert plants["GeographicInfo"] == []
    assert manifest["time_series"]["integers"] == ["array_shape.*", "element_shape.*"]
    for entry in components.values():
        assert entry["integers"] == sorted(entry["integers"])


def test_an_integer_and_a_number_on_one_path_is_an_error():
    branches = {"oneOf": [{"type": "integer"}, {"type": "number"}]}
    with pytest.raises(ManifestError, match="x: integer in one branch"):
        integer_paths(str(SCHEMAS_PATH), {"x": branches}, "Core/common.json", "T")


def test_read_columns(manifest, db):
    """The read expression gives back each spelling the insert accepts."""
    expression = manifest["time_series"]["read_columns"]["unit_system"]
    for value in load_schemas_json("Core/common.json")["$defs"]["UnitSystem"]["enum"]:
        sql = f"SELECT {expression} FROM (SELECT lower(?) AS unit_system)"
        assert db.execute(sql, [value]).fetchone()[0] == value


def test_references(manifest, db):
    refs = {(r["table"], r["column"]): r for r in manifest["references"]}
    assert refs["ac_buses", "area"] == {
        "table": "ac_buses", "column": "area", "target": "planning_regions", "required": False,
    }
    assert refs["thermal_generators", "balancing_topology"]["required"] is True
    assert refs["virtual_participants", "settlement_point_id"]["target"] == "entities"
    # Each foreign key to an object, from each table that holds objects. A new one
    # that goes to a table without objects must be added here.
    tables = {r[1] for r in db.execute("SELECT * FROM entity_type_tables")}
    not_objects = {"prime_mover_types", "fuels", "storage_technology_types", "entity_types"}
    expected = set()
    for table in tables:
        for row in db.execute(f"PRAGMA foreign_key_list('{table}')"):
            if row[3] != "id" and row[2] not in not_objects:
                assert row[2] in tables | {"entities"}, (table, row[3])
                expected.add((table, row[3]))
    assert set(refs) == expected


def test_on_clear(manifest):
    on_clear = {n: e["on_clear"] for n, e in manifest["components"].items() if e["on_clear"]}
    assert on_clear == {
        "TransformerCircuit": {
            "regulated_bus": {"regulated_bus_orientation": "UNDEFINED"},
        },
    }


def test_each_schema_rule_on_a_reference_is_in_on_clear(manifest, component_files):
    """A rule that names a reference must tell what to reset when the reference is cleared."""
    columns = {(r["table"], r["column"]) for r in manifest["references"]}
    found = 0
    for name, rel_file in component_files.items():
        entry = manifest["components"][name]
        references = {
            b["path"]
            for b, c in zip(entry["bindings"], entry["columns"])
            if (entry["table"], c) in columns
        }
        for _, node in _nodes(load_schemas_json(rel_file), rel_file):
            condition = node.get("if", {})
            tested = set(condition.get("properties", {})) | set(condition.get("required", []))
            for field in tested & references:
                assert condition["properties"][field] == {"type": "null"}, (name, field)
                assert "else" not in node and set(node["then"]) == {"properties"}, (name, field)
                for other, rule in node["then"]["properties"].items():
                    assert set(rule) == {"const"}, (name, field, other)
                    assert entry["on_clear"][field][other] == rule["const"], (name, field)
                    found += 1
    assert found == 1


def test_each_table_with_a_reference_is_accounted_for(db):
    """A table outside entity_type_tables that refers to an object is a row table. The
    manifest has a section for it, or it holds nothing that a document has."""
    objects = {r[1] for r in db.execute("SELECT * FROM entity_type_tables")}
    found = set()
    for (table,) in db.execute("SELECT name FROM sqlite_master WHERE type = 'table'"):
        targets = {r[2] for r in db.execute(f"PRAGMA foreign_key_list('{table}')")}
        if table not in objects and targets & (objects | {"entities"}):
            found.add(table)
    config = load_inputs()["config"]
    assert found == {s for s, _ in config["association_sections"]} | {
        config["time_series"]["section"],
        "attributes",  # the attribute channel of the components
        "hydro_reservoir_connections",  # no document section, no SDK writes it
    }


def test_owned(manifest):
    assert manifest["owned"] == [
        {"table": "three_winding_transformers", "column": "primary_circuit"},
        {"table": "three_winding_transformers", "column": "secondary_circuit"},
        {"table": "three_winding_transformers", "column": "tertiary_circuit"},
        {"table": "two_winding_transformers", "column": "circuit"},
    ]


def test_shared_and_document_fields(manifest):
    assert manifest["shared"] == ["arcs", "plants", "supplemental_attributes"]
    assert manifest["document_fields"] == [
        "name", "description", "frequency", "time_series_storage_file",
    ]


def test_settings_statement_writes_one_row(manifest, db):
    settings = manifest["settings"]
    assert [b["path"] for b in settings["bindings"]] == manifest["document_fields"]
    assert db.execute(settings["row_sql"], ["a", None, 60.0, None]).rowcount == 1
    assert db.execute(settings["row_sql"], ["b", None, 50.0, None]).rowcount == 0
    with pytest.raises(sqlite3.IntegrityError):
        db.execute(settings["row_sql"], ["c", None, 0.0, None])


def test_list_references(manifest):
    rows = {(r["component"], r["field"]): r["target"] for r in manifest["list_references"]}
    assert rows["HydroReservoir", "upstream_turbines"] == "hydro_generators"
    assert rows["Area", "out_of_area_load_ids"] == "loads"
    assert rows["TwoTerminalVSCLine", "remote_regulated_bus_to"] == "ac_buses"
    assert len(rows) == 6


# The completeness proof. Every place in SiennaSchemas that can hold a reference to
# another object is either named by the manifest or listed below with its meaning.

# Integers that are not the id of an object.
NOT_IDS = {
    "build_year.*", "planned_retirement_year.*", "new_construction_year",  # years
    "financial_data.capital_recovery_period", "financial_data.technology_base_year",
    "lifetime", "cycle_limits", "load_balance_time_horizon",
    "inverter_bridges", "rectifier_bridges", "number_of_tap_positions",  # counts
    "number_engaged.*", "number_of_steps.*", "start_types",
    "number", "table_number",  # numbers of the source data; nothing refers to them
    "operation_cost.curve_style", "operation_cost.curve_multistep",  # 0 or 1
    "spread_bid.curve_style", "spread_bid.curve_multistep",
    "direction_mapping.*",  # the direction; the key is a name_references entry
}
# Text lists and maps with free keys that name no object.
NOT_NAMES = {
    "extra", "fields", "geo_json",  # provenance, field names, GeoJSON
    "capacity_limits", "capacity_limits_charge", "capacity_limits_discharge",
    "capacity_limits_energy",  # keys are numbers
    "cofire_level_limits", "cofire_start_limits",  # keys are fuels
    "unit_group_map",  # keys are group numbers; the values are json_references
}


def _nodes(node, rel_file, path=(), seen=frozenset()):
    """Each (path, node) of a schema, through every keyword that adds a property."""
    yield ".".join(path), node
    if "$ref" in node and (node["$ref"], rel_file) not in seen:
        target, target_file = resolve_ref(str(SCHEMAS_PATH), node["$ref"], rel_file)
        yield from _nodes(target, target_file, path, seen | {(node["$ref"], rel_file)})
    for key in ("oneOf", "anyOf", "allOf"):
        for branch in node.get(key, []):
            yield from _nodes(branch, rel_file, path, seen)
    for key in ("if", "then", "else"):
        if key in node:
            yield from _nodes(node[key], rel_file, path, seen)
    for name, prop in node.get("properties", {}).items():
        yield from _nodes(prop, rel_file, (*path, name), seen)
    for key in ("items", "additionalProperties"):
        if isinstance(node.get(key), dict):
            yield from _nodes(node[key], rel_file, (*path, "*"), seen)


def _object_schemas(component_files):
    """{type: schema file} of every type that GridDB stores as an object."""
    files = dict(component_files)
    supplemental = supplemental_schemas(str(SCHEMAS_PATH), load_inputs()["config"])
    files.update((name, rel_file) for name, (_, rel_file) in supplemental.items())
    return files


def test_the_walk_knows_every_schema_keyword():
    """A keyword that adds properties and that _nodes does not follow would hide one."""
    unknown = {"patternProperties", "prefixItems", "dependentSchemas", "$dynamicRef", "contains"}
    for path in SCHEMAS_PATH.rglob("*.json"):
        text = path.read_text(encoding="utf-8")
        assert not [k for k in unknown if f'"{k}"' in text], path


def test_every_object_id_in_the_schemas_is_known(manifest, component_files):
    json_refs = {(r["component"], r["path"]) for r in manifest["json_references"]}
    lists = {(r["component"], r["field"]) for r in manifest["list_references"]}
    columns = {(r["table"], r["column"]) for r in manifest["references"]}
    seen_refs, unknown = set(), []
    for name, rel_file in _object_schemas(component_files).items():
        entry = manifest["components"].get(name)
        bound = {}
        if entry:
            bound = {
                b["path"]: (entry["table"], c)
                for b, c in zip(entry["bindings"], entry["columns"])
            }
        for path, node in _nodes(load_schemas_json(rel_file), rel_file):
            types = node.get("type")
            if "integer" not in (types if isinstance(types, list) else [types]):
                continue
            if (name, path) in json_refs:
                seen_refs.add((name, path))
            elif not (
                path == "id"
                or path.split(".")[-1].endswith("association_id")  # a time series
                or bound.get(path) in columns
                or (name, path.removesuffix(".*")) in lists
                or (entry and path.split(".")[0] in entry["skip"])
                or path in NOT_IDS
            ):
                unknown.append((name, path))
    assert unknown == []
    assert seen_refs == json_refs, "a json_references path that no schema has"


def test_every_reference_column_holds_an_id(manifest, component_files):
    """The other direction: a bound reference column is an integer in the schema."""
    columns = {(r["table"], r["column"]) for r in manifest["references"]}
    for name, entry in manifest["components"].items():
        for binding, column in zip(entry["bindings"], entry["columns"]):
            if (entry["table"], column) in columns:
                assert binding["encode"] == "int", (name, column)


def test_every_object_name_in_the_schemas_is_known(manifest, component_files):
    """Text lists and maps with free keys can name objects; each one is classified."""
    names = {(r["component"], r["path"]) for r in manifest["name_references"]}
    seen, unknown = set(), []
    for name, rel_file in _object_schemas(component_files).items():
        for path, node in _nodes(load_schemas_json(rel_file), rel_file):
            if "additionalProperties" in node and node["additionalProperties"] is not False:
                key = path
            elif node.get("type") == "array" and node.get("items", {}).get("type") == "string":
                key = f"{path}.*"
            else:
                continue
            if (name, key) in names:
                seen.add((name, key))
            elif path not in NOT_NAMES and not path.endswith("function_data"):
                unknown.append((name, path))
    assert unknown == []
    assert seen == names


def test_association_ids_are_known(manifest):
    """Each id in an association row is a reference, the id of the row, or a count."""
    for section in [*manifest["associations"], manifest["time_series"]]:
        ids = {b["path"] for b in section["bindings"] if b["encode"] == "int"}
        rest = ids - set(section["references"])
        assert rest <= {
            "group_index", "hrsg_index", "association_id", "length", "count", "scenario_count",
        }, section["section"]


def test_document_skeleton_holds_each_required_field_empty(manifest):
    skeleton = manifest["document_skeleton"]
    release = manifest["schema_user_version"]
    assert skeleton["schema_version"] == f"{release // 10000}.{release // 100 % 100}.{release % 100}"
    assert skeleton["components"] == {}
    assert skeleton["service_associations"] == []
    assert skeleton["time_series_storage_file"] is None
    assert "name" not in skeleton
    assert "trading_hub_associations" not in skeleton


def test_document_keys_are_the_properties_of_both_document_schemas(manifest):
    expected = set()
    for file in ("Core/SystemDocument.json", "Investments/PortfolioDocument.json"):
        expected |= set(load_schemas_json(file)["properties"])
    assert manifest["document_keys"] == sorted(expected)


def test_each_document_key_is_stored_or_reported(manifest):
    # A new key of SiennaSchemas must get a place in the database or an unsupported reason.
    stored = {"components", "supplemental_attributes", "time_series_associations"}
    stored |= {a["section"] for a in manifest["associations"]}
    stored |= set(manifest["document_fields"])
    # Read by the SDKs themselves.
    stored |= {"schema_version", "base_system_file"}
    assert set(manifest["document_keys"]) - stored == set(manifest["unsupported_sections"])
