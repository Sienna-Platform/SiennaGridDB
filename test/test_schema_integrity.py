"""Schema-integrity guards outside the unit registry: the entity supertype
triggers on discrete_controlled_ac_branches and the transformer tables, and the
transformer enum/pairwise CHECK constraints."""

import json
import re
import sqlite3

import pytest

from conftest import SCHEMA_DIR, SCHEMAS_PATH, load_schemas_json, make_entity


def make_bus(conn, bus_id, name):
    make_entity(conn, bus_id, "ac_buses", "ACBus", is_topology=1)
    conn.execute(
        "INSERT INTO ac_buses(id, name, number) VALUES (?, ?, ?)", (bus_id, name, bus_id)
    )
    return bus_id


def make_dc_bus(conn, bus_id, name):
    """Create a DC bus entity plus its row (entity_types.is_dc = 1)."""
    make_entity(conn, bus_id, "dc_buses", "DCBus", is_topology=1, is_dc=1)
    conn.execute(
        "INSERT INTO dc_buses(id, name, number) VALUES (?, ?, ?)", (bus_id, name, bus_id)
    )
    return bus_id


def make_arc(conn, arc_id, from_id, to_id):
    make_entity(conn, arc_id, "arcs", "Arc")
    conn.execute(
        "INSERT INTO arcs(id, from_id, to_id) VALUES (?, ?, ?)",
        (arc_id, from_id, to_id),
    )
    return arc_id


def make_circuit(conn, circuit_id, arc_id):
    make_entity(conn, circuit_id, "transformer_circuits", "TransformerCircuit")
    conn.execute(
        "INSERT INTO transformer_circuits(id, arc_id, rating, power_units, base_power) "
        "VALUES (?, ?, 100.0, 'COMPONENT_BASE', 100.0)",
        (circuit_id, arc_id),
    )
    return circuit_id


def _arc_between_new_buses(conn):
    return make_arc(conn, 3, make_bus(conn, 1, "b1"), make_bus(conn, 2, "b2"))


def _three_winding_topology(conn):
    """Star bus + three circuits (each terminal bus -> star bus)."""
    star_bus = make_bus(conn, 10, "star")
    circuits = []
    for i in range(3):
        base = 20 + i * 10
        terminal = make_bus(conn, base, f"bus{i}")
        arc_id = make_arc(conn, base + 1, terminal, star_bus)
        circuits.append(make_circuit(conn, base + 2, arc_id))
    return star_bus, circuits


# Entity supertype triggers, one guard + one cascade test per subtype table.
# Each insert callable provisions its own prerequisites and inserts a row with
# the given entity id.
def _insert_discrete_branch(conn, entity_id):
    arc_id = _arc_between_new_buses(conn)
    conn.execute(
        "INSERT INTO discrete_controlled_ac_branches"
        "(id, name, arc_id, r, x, rating, power_units, base_power) "
        "VALUES (?, 'row', ?, 0.0, 0.01, 100.0, 'COMPONENT_BASE', 100.0)",
        (entity_id, arc_id),
    )


def _insert_circuit(conn, entity_id):
    arc_id = _arc_between_new_buses(conn)
    conn.execute(
        "INSERT INTO transformer_circuits(id, arc_id, rating, power_units, base_power) "
        "VALUES (?, ?, 100.0, 'COMPONENT_BASE', 100.0)",
        (entity_id, arc_id),
    )


def _insert_two_terminal_hvdc(conn, entity_id):
    arc_id = _arc_between_new_buses(conn)
    conn.execute(
        "INSERT INTO two_terminal_hvdc_lines(id, name, arc_id, converter_type, rating, "
        "reactive_power_limits_from, reactive_power_limits_to, power_units, base_power) "
        "VALUES (?, 'row', ?, 'VSC', 100.0, json('{\"min\": -1.0, \"max\": 1.0}'), "
        "json('{\"min\": -1.0, \"max\": 1.0}'), 'COMPONENT_BASE', 100.0)",
        (entity_id, arc_id),
    )


def _insert_synchronous_condenser(conn, entity_id):
    bus = make_bus(conn, 1, "b1")
    conn.execute(
        "INSERT INTO synchronous_condensers(id, name, bus, rating, power_units, base_power) "
        "VALUES (?, 'row', ?, 2.0, 'COMPONENT_BASE', 2.0)",
        (entity_id, bus),
    )


def _insert_two_winding(conn, entity_id):
    circuit = make_circuit(conn, 4, _arc_between_new_buses(conn))
    conn.execute(
        "INSERT INTO two_winding_transformers(id, name, circuit) VALUES (?, 'row', ?)",
        (entity_id, circuit),
    )


def _insert_three_winding(conn, entity_id):
    star_bus, circuits = _three_winding_topology(conn)
    conn.execute(
        "INSERT INTO three_winding_transformers"
        "(id, name, primary_circuit, secondary_circuit, tertiary_circuit, star_bus) "
        "VALUES (?, 'row', ?, ?, ?, ?)",
        (entity_id, *circuits, star_bus),
    )


_ENTITY_TABLE_CASES = [
    (
        "discrete_controlled_ac_branches",
        "DiscreteControlledACBranch",
        _insert_discrete_branch,
    ),
    ("transformer_circuits", "TransformerCircuit", _insert_circuit),
    ("two_winding_transformers", "TwoWindingTransformer", _insert_two_winding),
    ("three_winding_transformers", "ThreeWindingTransformer", _insert_three_winding),
    ("two_terminal_hvdc_lines", "TwoTerminalGenericHVDCLine", _insert_two_terminal_hvdc),
    ("synchronous_condensers", "SynchronousCondenser", _insert_synchronous_condenser),
]
_ENTITY_TABLE_IDS = [case[0] for case in _ENTITY_TABLE_CASES]


@pytest.mark.parametrize(
    "table, entity_type, insert_row", _ENTITY_TABLE_CASES, ids=_ENTITY_TABLE_IDS
)
def test_requires_matching_entity(fresh_db, table, entity_type, insert_row):
    """The supertype guard: a row cannot be parented by an entities row whose
    entity_table points at a different subtype table."""
    other = "arcs" if table != "arcs" else "transmission_lines"
    make_entity(fresh_db, 99, other)
    with pytest.raises(sqlite3.IntegrityError, match=f"entity_table {table}"):
        insert_row(fresh_db, 99)


@pytest.mark.parametrize(
    "table, entity_type, insert_row", _ENTITY_TABLE_CASES, ids=_ENTITY_TABLE_IDS
)
def test_delete_cleans_entity(fresh_db, table, entity_type, insert_row):
    """Deleting a subtype row must not orphan its entities row."""
    make_entity(fresh_db, 99, table, entity_type)
    insert_row(fresh_db, 99)
    fresh_db.execute(f"DELETE FROM {table} WHERE id = 99")
    (count,) = fresh_db.execute(
        "SELECT COUNT(*) FROM entities WHERE id = 99"
    ).fetchone()
    assert count == 0


@pytest.mark.parametrize(
    "table, entity_type, insert_row", _ENTITY_TABLE_CASES, ids=_ENTITY_TABLE_IDS
)
def test_a_child_id_cannot_change(fresh_db, table, entity_type, insert_row):
    """The new id would point the row at an entities row of another subtype."""
    make_entity(fresh_db, 99, table, entity_type)
    insert_row(fresh_db, 99)
    make_entity(fresh_db, 98, "loads", "PowerLoad")
    with pytest.raises(sqlite3.IntegrityError, match=f"{table}.id cannot change"):
        fresh_db.execute(f"UPDATE {table} SET id = 98 WHERE id = 99")


def test_every_entity_table_has_supertype_triggers(db):
    """Every table whose id references entities must carry both boilerplate
    triggers."""
    tables = [
        row[0]
        for row in db.execute(
            "SELECT name FROM sqlite_master WHERE type = 'table' "
            "AND sql LIKE '%PRIMARY KEY REFERENCES entities (id)%'"
        )
    ]
    triggers = {
        row[0]
        for row in db.execute("SELECT name FROM sqlite_master WHERE type = 'trigger'")
    }
    assert tables, "no entity-subtype tables found"
    missing = [
        name
        for table in tables
        for name in (f"check_{table}_entity_exists", f"delete_{table}_entity")
        if name not in triggers
    ]
    assert missing == []


@pytest.mark.parametrize(
    "column, value", [("entity_table", "loads"), ("entity_type", "DCBus")]
)
def test_entity_identity_is_fixed_after_insert(fresh_db, column, value):
    """Triggers keyed on an entity's table or type (the AC/DC bus domain, say)
    check a row only when it is written, so neither may change afterwards."""
    make_bus(fresh_db, 1, "ac")
    with pytest.raises(sqlite3.IntegrityError, match="cannot change after insert"):
        fresh_db.execute(f"UPDATE entities SET {column} = ? WHERE id = 1", (value,))
    fresh_db.execute("UPDATE entities SET entity_type = entity_type WHERE id = 1")


# Transformer CHECK constraints
def test_two_winding_transformer_rejects_three_winding_shunt_location(fresh_db):
    """shunt_location is the TwoWindingTransformerShuntLocation enum; STAR only
    exists on the three-winding enum."""
    circuit = make_circuit(fresh_db, 4, _arc_between_new_buses(fresh_db))
    make_entity(fresh_db, 5, "two_winding_transformers", "TwoWindingTransformer")
    with pytest.raises(sqlite3.IntegrityError, match="shunt_location"):
        fresh_db.execute(
            "INSERT INTO two_winding_transformers(id, name, circuit, shunt_location) "
            "VALUES (5, 'xf2w', ?, 'STAR')",
            (circuit,),
        )


def test_three_winding_transformer_requires_distinct_circuits(fresh_db):
    star_bus, circuits = _three_winding_topology(fresh_db)
    make_entity(fresh_db, 60, "three_winding_transformers", "ThreeWindingTransformer")
    with pytest.raises(sqlite3.IntegrityError):
        fresh_db.execute(
            "INSERT INTO three_winding_transformers"
            "(id, name, primary_circuit, secondary_circuit, tertiary_circuit, star_bus) "
            "VALUES (60, 'xf3w', ?, ?, ?, ?)",
            (circuits[0], circuits[0], circuits[2], star_bus),
        )


def test_three_winding_transformer_pairwise_fields_all_or_none(fresh_db):
    """The nine pairwise measured-impedance fields (r/x pairs + base powers) must be set
    together or all be absent."""
    star_bus, circuits = _three_winding_topology(fresh_db)
    make_entity(fresh_db, 60, "three_winding_transformers", "ThreeWindingTransformer")
    with pytest.raises(sqlite3.IntegrityError):
        fresh_db.execute(
            "INSERT INTO three_winding_transformers"
            "(id, name, primary_circuit, secondary_circuit, tertiary_circuit, "
            "star_bus, r_12) VALUES (60, 'xf3w', ?, ?, ?, ?, 0.01)",
            (*circuits, star_bus),
        )
    fresh_db.execute(
        "INSERT INTO three_winding_transformers"
        "(id, name, primary_circuit, secondary_circuit, tertiary_circuit, star_bus, "
        "r_12, x_12, r_23, x_23, r_31, x_31, "
        "base_power_12, base_power_23, base_power_31) "
        "VALUES (60, 'xf3w', ?, ?, ?, ?, "
        "0.01, 0.1, 0.02, 0.2, 0.03, 0.3, 100.0, 100.0, 100.0)",
        (*circuits, star_bus),
    )


def test_transformer_circuit_control_fields_roundtrip(fresh_db):
    """Control fields persist, including the corrected ASYMMETRIC_* objective
    spelling; an unknown objective is rejected by the CHECK."""
    arc_id = _arc_between_new_buses(fresh_db)
    make_entity(fresh_db, 4, "transformer_circuits", "TransformerCircuit")
    fresh_db.execute(
        "INSERT INTO transformer_circuits"
        "(id, arc_id, tap, alpha, r, x, control_objective, phase_angle_limits, rating, power_units, base_power) "
        "VALUES (4, ?, 1.05, 0.1, 0.001, 0.05, 'ASYMMETRIC_ACTIVE_POWER_FLOW', "
        "json('{\"min\": -0.5, \"max\": 0.5}'), 250.0, 'COMPONENT_BASE', 100.0)",
        (arc_id,),
    )
    row = fresh_db.execute(
        "SELECT tap, control_objective, json_extract(phase_angle_limits, '$.max') "
        "FROM transformer_circuits WHERE id = 4"
    ).fetchone()
    assert row == (1.05, "ASYMMETRIC_ACTIVE_POWER_FLOW", 0.5)

    make_entity(fresh_db, 5, "transformer_circuits", "TransformerCircuit")
    with pytest.raises(sqlite3.IntegrityError, match="control_objective"):
        fresh_db.execute(
            "INSERT INTO transformer_circuits(id, arc_id, control_objective, rating, power_units, base_power) "
            "VALUES (5, ?, 'ASSYMETRIC_ACTIVE_POWER_FLOW', 100.0, 'COMPONENT_BASE', 100.0)",
            (arc_id,),
        )


# Transformer enum drift gate: the CHECK IN-lists in schema.sql hardcode enum
# members $ref'd from SiennaSchemas Operations/common.json by the transformer
# schemas. Editing an enum there without updating schema.sql (or vice versa)
# fails here; the schema files are the source of truth.
_TRANSFORMER_ENUM_COLUMNS = [
    ("two_winding_transformers", "shunt_location",
     "TwoWindingTransformerShuntLocation"),
    ("three_winding_transformers", "shunt_location",
     "ThreeWindingTransformerShuntLocation"),
    ("transformer_circuits", "control_objective", "TransformerControlObjective"),
]


@pytest.mark.parametrize("table, column, definition", _TRANSFORMER_ENUM_COLUMNS)
def test_transformer_enum_checks_match_schema(db, table, column, definition):
    common = load_schemas_json("Operations/common.json")
    schema_members = common["$defs"][definition]["enum"]
    (table_sql,) = db.execute(
        "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?", (table,)
    ).fetchone()
    match = re.search(column + r"\s+IN\s+\(([^)]*)\)", table_sql)
    assert match, f"no CHECK IN-list for {table}.{column}"
    check_members = re.findall(r"'([^']*)'", match.group(1))
    assert check_members == schema_members, (
        f"{table}.{column} enum drift: CHECK has {check_members} but "
        f"{definition} in Operations/common.json has {schema_members}"
    )


# Feature-set key reservation drift gate: feature_sets.key's CHECK NOT IN-list
# hand-copies TimeSeriesFeatures.propertyNames.not.enum in SiennaSchemas'
# TimeSeries/common.json (infrastore enforces the same list in
# validate_features). Editing one list without the other fails here.
def test_feature_set_key_check_matches_wire_reservation(db):
    common_path = SCHEMAS_PATH / "TimeSeries" / "common.json"
    if not common_path.exists():
        pytest.skip("SiennaSchemas sibling checkout not found")
    common = load_schemas_json("TimeSeries/common.json")
    schema_names = set(
        common["$defs"]["TimeSeriesFeatures"]["propertyNames"]["not"]["enum"]
    )
    (table_sql,) = db.execute(
        "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'feature_sets'"
    ).fetchone()
    match = re.search(r"key\s+NOT\s+IN\s*\(([^)]*)\)", table_sql)
    assert match, "no CHECK NOT IN-list for feature_sets.key"
    check_names = set(re.findall(r"'([^']*)'", match.group(1)))
    only_in_db = check_names - schema_names
    only_in_schemas = schema_names - check_names
    assert not only_in_db and not only_in_schemas, (
        f"feature_sets.key CHECK drifted from TimeSeriesFeatures.propertyNames: "
        f"in schema.sql but not the wire schemas {sorted(only_in_db)}; "
        f"in the wire schemas but not schema.sql {sorted(only_in_schemas)}"
    )


def test_supplemental_attribute_association_identity_unique(fresh_db):
    """Identity is the (component_id, attribute_id) pair (infrastore mirror):
    attaching the same attribute to the same component again is rejected."""
    make_entity(fresh_db, 1, "thermal_generators", "ThermalStandard")
    make_entity(fresh_db, 2, "supplemental_attributes", "GeographicInfo")
    fresh_db.execute(
        "INSERT INTO supplemental_attributes(id, TYPE, value) VALUES (2, 'GeographicInfo', '{}')"
    )
    fresh_db.execute(
        "INSERT INTO supplemental_attribute_associations("
        "component_id, component_type, attribute_id, attribute_type) "
        "VALUES (1, 'ThermalStandard', 2, 'GeographicInfo')"
    )
    with pytest.raises(sqlite3.IntegrityError, match="UNIQUE"):
        fresh_db.execute(
            "INSERT INTO supplemental_attribute_associations("
            "component_id, component_type, attribute_id, attribute_type) "
            "VALUES (1, 'ThermalStandard', 2, 'GeographicInfo')"
        )


def _attach(conn, attribute_id, attribute_type):
    conn.execute(
        "INSERT INTO supplemental_attribute_associations("
        "component_id, component_type, attribute_id, attribute_type) "
        "VALUES (1, (SELECT entity_type FROM entities WHERE id = 1), ?, ?)",
        (attribute_id, attribute_type),
    )


def _plant(conn, plant_id=3):
    make_entity(conn, plant_id, entity_table="plants")
    conn.execute(
        "INSERT INTO plants(id, name, TYPE, value) VALUES (?, 'cc1', 'CombinedCycleBlock', '{}')",
        (plant_id,),
    )


def test_supplemental_attribute_association_accepts_plant(fresh_db):
    """Plant-type attributes live in plants, and the association catalog lists
    them like any other supplemental attribute."""
    make_entity(fresh_db, 1)
    _plant(fresh_db)
    _attach(fresh_db, 3, "CombinedCycleBlock")
    (count,) = fresh_db.execute(
        "SELECT COUNT(*) FROM supplemental_attribute_associations"
    ).fetchone()
    assert count == 1


def test_supplemental_attribute_association_accepts_supplemental_attribute(fresh_db):
    make_entity(fresh_db, 1)
    make_entity(fresh_db, 2, "supplemental_attributes", "Substation")
    fresh_db.execute(
        "INSERT INTO supplemental_attributes(id, TYPE, value) VALUES (2, 'Substation', '{}')"
    )
    _attach(fresh_db, 2, "Substation")


def test_supplemental_attribute_association_rejects_non_attribute(fresh_db):
    """attribute_id references entities, so the trigger is what keeps a
    component id out of it."""
    make_entity(fresh_db, 1)
    make_entity(fresh_db, 2)
    with pytest.raises(sqlite3.IntegrityError, match="supplemental_attributes or plants"):
        _attach(fresh_db, 2, "thing_type")


def test_supplemental_attribute_association_update_rejects_non_attribute(fresh_db):
    make_entity(fresh_db, 1)
    _plant(fresh_db)
    _attach(fresh_db, 3, "CombinedCycleBlock")
    make_entity(fresh_db, 4)
    with pytest.raises(sqlite3.IntegrityError, match="supplemental_attributes or plants"):
        fresh_db.execute(
            "UPDATE supplemental_attribute_associations SET attribute_id = 4, attribute_type = 'thing_type'"
        )


def test_deleting_plant_removes_its_associations(fresh_db):
    make_entity(fresh_db, 1)
    _plant(fresh_db)
    _attach(fresh_db, 3, "CombinedCycleBlock")
    fresh_db.execute("DELETE FROM plants WHERE id = 3")
    (count,) = fresh_db.execute(
        "SELECT COUNT(*) FROM supplemental_attribute_associations"
    ).fetchone()
    assert count == 0


# AC/DC bus domain
# tmodel_hvdc_lines is a DC-network branch between DC buses, reached from the AC
# side through interconnecting_converters. Point-to-point HVDC
# (two_terminal_hvdc_lines) and every AC branch run between AC topologies. The
# two families were interchangeable before these triggers existed.
def _ac_arc(conn):
    return make_arc(conn, 3, make_bus(conn, 1, "ac1"), make_bus(conn, 2, "ac2"))


def _dc_arc(conn):
    return make_arc(conn, 6, make_dc_bus(conn, 4, "dc1"), make_dc_bus(conn, 5, "dc2"))


def test_tmodel_hvdc_line_requires_dc_buses(fresh_db):
    make_entity(fresh_db, 99, "tmodel_hvdc_lines", "TModelHVDCLine")
    with pytest.raises(sqlite3.IntegrityError, match="must connect DC buses"):
        fresh_db.execute(
            "INSERT INTO tmodel_hvdc_lines(id, name, arc_id, r) VALUES (99, 'dc', ?, 0.1)",
            (_ac_arc(fresh_db),),
        )


def test_tmodel_hvdc_line_accepts_dc_buses(fresh_db):
    make_entity(fresh_db, 99, "tmodel_hvdc_lines", "TModelHVDCLine")
    fresh_db.execute(
        "INSERT INTO tmodel_hvdc_lines(id, name, arc_id, r, l, c, base_current) "
        "VALUES (99, 'dc', ?, 0.1, 0.0, 0.0, 100.0)",
        (_dc_arc(fresh_db),),
    )


def test_two_terminal_hvdc_line_rejects_dc_buses(fresh_db):
    """A point-to-point HVDC line terminates on AC buses; its DC side is internal."""
    make_entity(fresh_db, 99, "two_terminal_hvdc_lines", "TwoTerminalVSCLine")
    with pytest.raises(sqlite3.IntegrityError, match="must connect AC topologies"):
        fresh_db.execute(
            "INSERT INTO two_terminal_hvdc_lines(id, name, arc_id) VALUES (99, 'p2p', ?)",
            (_dc_arc(fresh_db),),
        )


def test_transmission_line_rejects_dc_buses(fresh_db):
    make_entity(fresh_db, 99, "transmission_lines", "Line")
    with pytest.raises(sqlite3.IntegrityError, match="must connect AC topologies"):
        fresh_db.execute(
            "INSERT INTO transmission_lines(id, name, arc_id, continuous_rating, r, x) "
            "VALUES (99, 'l', ?, 100.0, 0.01, 0.1)",
            (_dc_arc(fresh_db),),
        )


def test_arc_domain_trigger_fires_on_update(fresh_db):
    """Re-pointing an existing row's arc is checked too, not just the insert."""
    make_entity(fresh_db, 99, "tmodel_hvdc_lines", "TModelHVDCLine")
    fresh_db.execute(
        "INSERT INTO tmodel_hvdc_lines(id, name, arc_id, r, l, c, base_current) "
        "VALUES (99, 'dc', ?, 0.1, 0.0, 0.0, 100.0)",
        (_dc_arc(fresh_db),),
    )
    with pytest.raises(sqlite3.IntegrityError, match="must connect DC buses"):
        fresh_db.execute(
            "UPDATE tmodel_hvdc_lines SET arc_id = ? WHERE id = 99", (_ac_arc(fresh_db),)
        )


def test_arc_endpoint_update_keeps_the_branch_domain(fresh_db):
    """Moving the arc under an AC line onto a DC bus is checked on arcs too."""
    make_entity(fresh_db, 99, "transmission_lines", "Line")
    arc = _ac_arc(fresh_db)
    fresh_db.execute(
        "INSERT INTO transmission_lines(id, name, arc_id, continuous_rating, r, x, base_power, "
        "power_units, angle_limits) VALUES (99, 'l', ?, 100.0, 0.01, 0.1, 100.0, "
        "'COMPONENT_BASE', '{\"min\": -1.0, \"max\": 1.0}')",
        (arc,),
    )
    dc = make_dc_bus(fresh_db, 50, "dc")
    with pytest.raises(sqlite3.IntegrityError, match="endpoints must connect AC topologies"):
        fresh_db.execute("UPDATE arcs SET from_id = ? WHERE id = ?", (dc, arc))
    other_ac = make_bus(fresh_db, 51, "ac3")
    fresh_db.execute("UPDATE arcs SET from_id = ? WHERE id = ?", (other_ac, arc))


def test_interconnecting_converter_bridges_ac_and_dc(fresh_db):
    ac, dc = make_bus(fresh_db, 1, "ac"), make_dc_bus(fresh_db, 2, "dc")
    make_entity(fresh_db, 99, "interconnecting_converters", "InterconnectingConverter")
    fresh_db.execute(
        "INSERT INTO interconnecting_converters(id, name, bus, dc_bus, dc_control, ac_control, "
        "rating, active_power_limits, power_units, base_power) "
        "VALUES (99, 'c', ?, ?, 'UNDEFINED', 'UNDEFINED', 100.0, "
        "json('{\"min\": 0.0, \"max\": 1.0}'), 'COMPONENT_BASE', 100.0)",
        (ac, dc),
    )


@pytest.mark.parametrize(
    "bus_kinds", [("ac", "ac"), ("dc", "dc"), ("dc", "ac")], ids=["ac-ac", "dc-dc", "swapped"]
)
def test_interconnecting_converter_rejects_wrong_domains(fresh_db, bus_kinds):
    """bus must be AC and dc_bus DC -- including the swapped case, which a plain
    pair of foreign keys would happily accept."""
    make = {"ac": make_bus, "dc": make_dc_bus}
    first = make[bus_kinds[0]](fresh_db, 1, "b1")
    second = make[bus_kinds[1]](fresh_db, 2, "b2")
    make_entity(fresh_db, 99, "interconnecting_converters", "InterconnectingConverter")
    with pytest.raises(sqlite3.IntegrityError, match="must be an AC topology"):
        fresh_db.execute(
            "INSERT INTO interconnecting_converters(id, name, bus, dc_bus) "
            "VALUES (99, 'c', ?, ?)",
            (first, second),
        )


# Identifier attributes
# The unit triggers treat any numeric or structured JSON value as physical.
# References and curves are not, so attribute_identifiers exempts them instead of
# forcing a made-up unit onto them. generate_sql_schema.py writes one row per
# (component, property) for every unitless structured attribute-channel property.
IDENTIFIER_CASES = [
    ("upstream_turbines", "HydroReservoir"),
    ("loss_function", "InterconnectingConverter"),
    ("loss", "TwoTerminalLCCLine"),
]


def _attr_owner(conn, entity_type):
    (table,) = conn.execute(
        "SELECT entity_table FROM entity_type_tables WHERE entity_type = ?", (entity_type,)
    ).fetchone()
    make_entity(conn, 1, table, entity_type)
    return 1


# An id array lists rows of its target table, so the listed 8901 must exist there.
ID_ARRAY_TARGETS = {"upstream_turbines": ("hydro_generators", "HydroTurbine")}


@pytest.mark.parametrize("name, entity_type", IDENTIFIER_CASES)
def test_identifier_attribute_needs_no_unit(fresh_db, name, entity_type):
    owner = _attr_owner(fresh_db, entity_type)
    if name in ID_ARRAY_TARGETS:
        make_entity(fresh_db, 8901, *ID_ARRAY_TARGETS[name])
    fresh_db.execute(
        "INSERT INTO attributes(entity_id, TYPE, name, value) VALUES (?, ?, ?, '8901')",
        (owner, entity_type, name),
    )


def test_non_identifier_numeric_attribute_still_needs_a_unit(fresh_db):
    """The exemption is scoped to the listed (TYPE, name) pairs, not to integers in general."""
    owner = _attr_owner(fresh_db, "ACBus")
    with pytest.raises(sqlite3.IntegrityError, match="needs a vocabulary-valid unit"):
        fresh_db.execute(
            "INSERT INTO attributes(entity_id, TYPE, name, value) "
            "VALUES (?, 'ACBus', 'not_an_identifier', '8901')",
            (owner,),
        )


def test_identifier_exemption_is_scoped_by_type(fresh_db):
    """'upstream_turbines' is exempt on HydroReservoir but not on a TYPE that never routes it."""
    owner = _attr_owner(fresh_db, "ThermalStandard")
    with pytest.raises(sqlite3.IntegrityError, match="needs a vocabulary-valid unit"):
        fresh_db.execute(
            "INSERT INTO attributes(entity_id, TYPE, name, value) "
            "VALUES (?, 'ThermalStandard', 'upstream_turbines', '8901')",
            (owner,),
        )


def test_identifier_exemption_survives_update(fresh_db):
    owner = _attr_owner(fresh_db, "HydroReservoir")
    make_entity(fresh_db, 2, "hydro_generators", "HydroTurbine")
    make_entity(fresh_db, 3, "hydro_generators", "HydroTurbine")
    fresh_db.execute(
        "INSERT INTO attributes(entity_id, TYPE, name, value) "
        "VALUES (?, 'HydroReservoir', 'upstream_turbines', '[2]')",
        (owner,),
    )
    fresh_db.execute("UPDATE attributes SET value = '[3]' WHERE name = 'upstream_turbines'")


def test_dc_flag_requires_topology_type(fresh_db):
    """is_dc is only meaningful for a topology type."""
    with pytest.raises(sqlite3.IntegrityError, match="is_dc"):
        fresh_db.execute(
            "INSERT INTO entity_types(name, is_topology, is_dc) VALUES ('Bogus', 0, 1)"
        )




def test_rename_column_works_before_any_time_series_export(fresh_db):
    """No view reads the ts_all_* tables an export creates: ALTER TABLE re-checks every view."""
    fresh_db.execute("ALTER TABLE plants RENAME COLUMN name TO plant_name")


# Parents that are never deleted: the sealed registry and the type vocabulary.
UNINDEXED_FK_PARENTS = {"quantity_kinds", "entity_types"}


def test_every_foreign_key_column_leads_an_index(db):
    """A delete of a parent row scans each child table without an index on the FK column."""
    missing = []
    tables = [r[0] for r in db.execute("SELECT name FROM sqlite_master WHERE type = 'table'")]
    for table in tables:
        leading = {
            next(db.execute(f"PRAGMA index_info('{idx[1]}')"))[2]
            for idx in db.execute(f"PRAGMA index_list('{table}')")
        }
        leading |= {r[1] for r in db.execute(f"PRAGMA table_info('{table}')") if r[5] == 1}
        for fk in db.execute(f"PRAGMA foreign_key_list('{table}')"):
            if fk[2] not in UNINDEXED_FK_PARENTS and fk[3] not in leading:
                missing.append(f"{table}.{fk[3]}")
    assert missing == []


def test_lookup_vocabularies_are_seeded(db):
    """A database built from the SQL alone holds the rows the insert SDKs would seed."""
    vocab = json.loads((SCHEMA_DIR / "insert_manifest.json").read_text(encoding="utf-8"))["vocabulary"]
    entity_types = {
        (name, bool(top), bool(dc))
        for name, top, dc in db.execute("SELECT name, is_topology, is_dc FROM entity_types")
    }
    assert entity_types == {(t["name"], t["is_topology"], t["is_dc"]) for t in vocab["entity_types"]}
    for table, names in vocab.items():
        if table != "entity_types":
            assert sorted(r[0] for r in db.execute(f"SELECT name FROM {table}")) == names


@pytest.mark.parametrize("base_power", [0.0, -5.0])
def test_load_base_power_must_be_positive(fresh_db, base_power):
    bus = make_bus(fresh_db, 1, "b1")
    make_entity(fresh_db, 2, "loads", "PowerLoad")
    with pytest.raises(sqlite3.IntegrityError, match="CHECK"):
        fresh_db.execute(
            "INSERT INTO loads(id, name, balancing_topology, base_power, power_units) "
            "VALUES (2, 'l', ?, ?, 'NATURAL_UNITS')",
            (bus, base_power),
        )


def test_hydro_connection_requires_hydro_endpoints(fresh_db):
    make_bus(fresh_db, 1, "b1")
    make_bus(fresh_db, 2, "b2")
    with pytest.raises(sqlite3.IntegrityError, match="must connect hydro_reservoirs"):
        fresh_db.execute(
            "INSERT INTO hydro_reservoir_connections(source_id, sink_id) VALUES (1, 2)"
        )


def _series(conn, owner_id, owner_type, owner_category="Component", series_type="SingleTimeSeries"):
    conn.execute(
        "INSERT INTO time_series_associations(owner_id, owner_type, owner_category, "
        "time_series_type, name, uri, features_hash) VALUES (?, ?, ?, ?, 's', 'u', ?)",
        (owner_id, owner_type, owner_category, series_type, "0" * 64),
    )


def test_time_series_owner_type_must_be_the_entity_type(fresh_db):
    make_entity(fresh_db, 1, "loads", "PowerLoad")
    with pytest.raises(sqlite3.IntegrityError, match="owner_type must be the owner's entity_type"):
        _series(fresh_db, 1, "ThermalStandard")
    _series(fresh_db, 1, "PowerLoad")


def test_a_component_series_owner_is_not_a_supplemental_attribute(fresh_db):
    make_entity(fresh_db, 1, "supplemental_attributes", "GeographicInfo")
    fresh_db.execute(
        "INSERT INTO supplemental_attributes(id, TYPE, value) VALUES (1, 'GeographicInfo', '{}')"
    )
    with pytest.raises(sqlite3.IntegrityError, match="Component owner cannot be"):
        _series(fresh_db, 1, "GeographicInfo")
    _series(fresh_db, 1, "GeographicInfo", owner_category="SupplementalAttribute")


def test_scenarios_series_requires_scenario_count(fresh_db):
    make_entity(fresh_db, 1, "loads", "PowerLoad")
    with pytest.raises(sqlite3.IntegrityError, match="CHECK"):
        _series(fresh_db, 1, "PowerLoad", series_type="Scenarios")


def test_remote_regulated_bus_is_another_existing_bus(fresh_db):
    """remote_regulated_bus names a bus other than the device's own, and that bus
    cannot be deleted while a device regulates it."""
    own, remote = make_bus(fresh_db, 1, "own"), make_bus(fresh_db, 2, "remote")
    insert = (
        "INSERT INTO switched_admittance(id, name, bus, remote_regulated_bus, Y_increase) "
        "VALUES (?, ?, ?, ?, '[]')"
    )
    for eid in (10, 11, 12):
        make_entity(fresh_db, eid, "switched_admittance", "SwitchedAdmittance")
    fresh_db.execute(insert, (10, "sa", own, remote))
    with pytest.raises(sqlite3.IntegrityError, match="CHECK"):
        fresh_db.execute(insert, (11, "self", own, own))
    with pytest.raises(sqlite3.IntegrityError, match="FOREIGN KEY"):
        fresh_db.execute(insert, (12, "missing", own, 999))
    with pytest.raises(sqlite3.IntegrityError, match="FOREIGN KEY"):
        fresh_db.execute("DELETE FROM ac_buses WHERE id = ?", (remote,))


def test_series_stores_per_unit_of(fresh_db):
    make_entity(fresh_db, 1, "loads", "PowerLoad")
    _series(fresh_db, 1, "PowerLoad")
    fresh_db.execute("UPDATE time_series_associations SET per_unit_of = 'max_active_power'")
    assert fresh_db.execute("SELECT per_unit_of FROM time_series_associations").fetchone() == (
        "max_active_power",
    )


def test_user_version_encodes_the_schema_release(fresh_db):
    tag = (SCHEMA_DIR.parent / ".schema-version").read_text().strip()
    # Same parse as bump_version.py: a pre-release suffix (v0.6.0-rc.1) is ignored.
    major, minor, patch = (int(part) for part in re.match(r"v(\d+)\.(\d+)\.(\d+)", tag).groups())
    found = fresh_db.execute("PRAGMA user_version").fetchone()[0]
    assert found == major * 10000 + minor * 100 + patch


@pytest.mark.parametrize(
    "table, column, not_null, default",
    [
        ("two_winding_transformers", "admittance_units", 1, "'COMPONENT_BASE'"),
        ("three_winding_transformers", "admittance_units", 1, "'COMPONENT_BASE'"),
        ("balancing_topologies", "power_units", 1, None),
        ("discrete_controlled_ac_branches", "available", 1, "1"),
    ],
)
def test_revision_1_columns(db, table, column, not_null, default):
    columns = {r[1]: r for r in db.execute(f"PRAGMA table_info({table})")}
    assert (columns[column][3], columns[column][4]) == (not_null, default)


def test_two_winding_transformer_admittance_units(fresh_db):
    make_entity(fresh_db, 99, "two_winding_transformers", "TwoWindingTransformer")
    _insert_two_winding(fresh_db, 99)
    query = "SELECT admittance_units FROM two_winding_transformers"
    assert fresh_db.execute(query).fetchone() == ("COMPONENT_BASE",)
    fresh_db.execute("UPDATE two_winding_transformers SET admittance_units = 'NATURAL_UNITS'")
    assert fresh_db.execute(query).fetchone() == ("NATURAL_UNITS",)
    with pytest.raises(sqlite3.IntegrityError, match="CHECK constraint failed"):
        fresh_db.execute("UPDATE two_winding_transformers SET admittance_units = 'SIEMENS'")


def test_three_winding_transformer_admittance_units(fresh_db):
    make_entity(fresh_db, 99, "three_winding_transformers", "ThreeWindingTransformer")
    _insert_three_winding(fresh_db, 99)
    fresh_db.execute("UPDATE three_winding_transformers SET admittance_units = 'COMPONENT_MVAR'")
    with pytest.raises(sqlite3.IntegrityError, match="CHECK constraint failed"):
        fresh_db.execute("UPDATE three_winding_transformers SET admittance_units = 'SIEMENS'")


def test_load_zone_power_units(fresh_db):
    make_entity(fresh_db, 1, "balancing_topologies", "LoadZone")
    fresh_db.execute(
        "INSERT INTO balancing_topologies (id, name, power_units) VALUES (1, 'z', 'NATURAL_UNITS')"
    )
    with pytest.raises(sqlite3.IntegrityError, match="CHECK constraint failed"):
        fresh_db.execute("UPDATE balancing_topologies SET power_units = 'MW'")


def test_discrete_branch_available(fresh_db):
    make_entity(fresh_db, 99, "discrete_controlled_ac_branches", "DiscreteControlledACBranch")
    _insert_discrete_branch(fresh_db, 99)
    query = "SELECT available FROM discrete_controlled_ac_branches"
    assert fresh_db.execute(query).fetchone() == (1,)
    with pytest.raises(sqlite3.IntegrityError, match="CHECK constraint failed"):
        fresh_db.execute("UPDATE discrete_controlled_ac_branches SET available = 2")


def test_system_settings_takes_one_row(fresh_db):
    fresh_db.execute("INSERT INTO system_settings (id, name, frequency) VALUES (1, 's', 60.0)")
    for row_id in (1, 2):
        with pytest.raises(sqlite3.IntegrityError):
            fresh_db.execute("INSERT INTO system_settings (id) VALUES (?)", (row_id,))


def test_system_settings_frequency_is_positive_and_registered(fresh_db):
    with pytest.raises(sqlite3.IntegrityError, match="CHECK constraint failed"):
        fresh_db.execute("INSERT INTO system_settings (id, frequency) VALUES (1, 0)")
    assert fresh_db.execute(
        "SELECT quantity_kind, unit FROM unit_conventions "
        "WHERE table_name = 'system_settings' AND column_name = 'frequency'"
    ).fetchall() == [("Frequency", "Hz")]


def test_application_id_names_the_database_revision(fresh_db):
    assert fresh_db.execute("PRAGMA application_id").fetchone() == (0x53470001,)
