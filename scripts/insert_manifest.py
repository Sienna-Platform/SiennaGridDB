#!/usr/bin/env python3
"""Build the GridDB insert manifest: SDK component -> predictable INSERT SQL.

Pure functions over the repo's mapping files, the SiennaSchemas components, and a
throwaway in-memory database built from schema/schema.sql + triggers.sql +
unit_registry.sql (the database is the source of truth for columns, defaults, and
foreign keys -- no DDL parsing). generate_insert_manifest.py is the CLI.
"""

import graphlib
import json
import os
import sqlite3

from _common import load_json, sql_literal
from check_units_sync import build_db
from generate_sql_schema import (
    attribute_rows,
    load_units_index,
    resolve_ref,
    schema_doc,
    sql_type_for,
    supplemental_schemas,
    vocabulary,
)

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SCHEMA_DIR = os.path.join(REPO_ROOT, "schema")
# Each store's values are infrastore's SQLite export under this prefix plus "<store id>_".
TIME_SERIES_TABLE_PREFIX = "ts_"
# One arm per exported store; the SDKs rebuild each view as the UNION ALL of the arms,
# which time_series_views.sql reads.
TIME_SERIES_EXPORT_VIEWS = {
    "time_series_export_series": (
        "SELECT {store_id} AS store_id, partition_name, array_id, id, owner_id, name, "
        'time_reference FROM "{prefix}all_series"'
    ),
    "time_series_export_values": (
        "SELECT {store_id} AS store_id, partition_name, array_id, timestamp, issue_time, "
        'percentile, scenario, value FROM "{prefix}all_values"'
    ),
}
# The SDKs move a document's series ids past this, every id the table ever held.
TIME_SERIES_ID_OFFSET_SQL = (
    "SELECT max(coalesce((SELECT seq FROM sqlite_sequence "
    "WHERE name = 'time_series_associations'), 0), "
    "coalesce((SELECT max(id) FROM time_series_associations), 0))"
)

# The series ids that a stored payload names and no series has; a new series must not get one.
TIME_SERIES_NAMED_IDS_SQL = (
    "SELECT CAST(association_id AS INTEGER) FROM dangling_time_series_references"
)

ENCODING_BY_KIND = {
    "integer": "int",
    "number": "real",
    "boolean": "bool",
    "string": "text",
    "json": "json",
}
# A decomposed part is a number or a structured value.
ENCODING_BY_SQL_TYPE = {"INTEGER": "int", "REAL": "real", "TEXT": "json"}


class ManifestError(Exception):
    """The mapping inputs cannot produce a valid manifest."""


def table_columns(conn, table):
    """{column: {"type", "notnull", "default", "hidden"}} in declaration order."""
    rows = conn.execute(f"PRAGMA table_xinfo('{table}')").fetchall()
    if not rows:
        raise ManifestError(f"table {table} does not exist in schema.sql")
    return {
        row[1]: {"type": row[2], "notnull": bool(row[3]), "default": row[4], "hidden": row[6] != 0}
        for row in rows
    }


def load_inputs(schema_dir=SCHEMA_DIR):
    return {
        "schema_map": load_json(os.path.join(schema_dir, "schema_map.json"))["tables"],
        "codegen": load_json(os.path.join(schema_dir, "sql_codegen_map.json"))["tables"],
        "config": load_json(os.path.join(schema_dir, "insert_config.json")),
    }


def attribute_plan(name, comp, prop_name, prop, schemas_root, units_index, unit_override):
    """How the runtimes write one attribute-channel field.

    Mirrors the conventions generate_sql_schema.py registers for the field:
    `arms` maps the value of `unit_field` (or "" for a fixed unit) to its unit
    and quantity kind, and `exempt` marks a unitless structured value that
    attribute_identifiers lets through with no unit.
    """
    entry = {"node": prop, "file": comp["file"], "owners": [name]}
    convs, owners, problems = attribute_rows(
        prop_name, entry, schemas_root, units_index, unit_override
    )
    if problems:
        raise ManifestError("; ".join(problems))
    if any("discriminator_column_2" in c for c in convs):
        raise ManifestError(f"{name}.{prop_name}: a second unit discriminator is not supported")
    unit_field = convs[0].get("discriminator_column") if convs else None
    arms = {
        c.get("discriminator_value", ""): {"unit": c["unit"], "quantity_kind": c["quantity_kind"]}
        for c in convs
    }
    return {"field": prop_name, "unit_field": unit_field, "arms": arms, "exempt": bool(owners)}


def number_types(node, schemas_root, rel_file, path, found, seen=frozenset()):
    """Fills found with {dotted path: the number types that the schema allows there},
    for node and all below it. `*` stands for each item of a list or value of a map."""
    declared = node.get("type")
    declared = declared if isinstance(declared, list) else [declared]
    numbers = {t for t in declared if t in ("integer", "number")}
    if numbers:
        found.setdefault(path, set()).update(numbers)

    def walk(child, child_path, file=rel_file, visited=seen):
        number_types(child, schemas_root, file, child_path, found, visited)

    ref = node.get("$ref")
    if ref is not None and (ref, rel_file) not in seen:
        target, target_file = resolve_ref(schemas_root, ref, rel_file)
        walk(target, path, target_file, seen | {(ref, rel_file)})
    for key in ("oneOf", "anyOf", "allOf"):
        for branch in node.get(key, []):
            walk(branch, path)
    for key in ("if", "then", "else"):
        if key in node:
            walk(node[key], path)
    below = f"{path}." if path else ""
    for name, prop in node.get("properties", {}).items():
        walk(prop, below + name)
    for key in ("items", "additionalProperties"):
        if isinstance(node.get(key), dict):
            walk(node[key], below + "*")


def integer_paths(schemas_root, props, rel_file, name):
    """The paths at or below the properties whose number is an integer."""
    found = {}
    for path, prop in props.items():
        number_types(prop, schemas_root, rel_file, path, found)
    for path, types in sorted(found.items()):
        if len(types) > 1:
            raise ManifestError(f"{name}.{path}: integer in one branch and number in another")
    return sorted(path for path, types in found.items() if types == {"integer"})


def on_clear(schema):
    """{field: {other field: value}} that the schema requires when the field is null,
    from its `if type null / then const` rules."""
    resets = {}
    for rule in schema.get("allOf", []):
        for field, test in rule.get("if", {}).get("properties", {}).items():
            if test == {"type": "null"}:
                resets.setdefault(field, {}).update(
                    (other, then["const"])
                    for other, then in rule["then"]["properties"].items()
                    if "const" in then
                )
    return resets


def default_value(conn, literal, encoding):
    """The JSON value of the SQL literal that COALESCE stores."""
    value = conn.execute(f"SELECT {literal}").fetchone()[0]
    if encoding == "json":
        return json.loads(value)
    return {"bool": bool, "real": float, "int": int, "text": str}[encoding](value)


def object_references(conn, tables):
    """Each foreign key from a table of objects to an object, but not the row's own id."""
    references = []
    for table in sorted(tables):
        columns = table_columns(conn, table)
        for row in conn.execute(f"PRAGMA foreign_key_list('{table}')"):
            target, column = row[2], row[3]
            if column != "id" and (target in tables or target == "entities"):
                references.append({
                    "table": table, "column": column, "target": target,
                    "required": columns[column]["notnull"],
                })
    return sorted(references, key=lambda r: (r["table"], r["column"]))


def fk_columns(conn, table):
    return {row[3] for row in conn.execute(f"PRAGMA foreign_key_list('{table}')")}


def compute_ranks(conn, tables):
    deps = {
        t: {r[2] for r in conn.execute(f"PRAGMA foreign_key_list('{t}')") if r[2] in tables and r[2] != t}
        for t in tables
    }
    ranks = {}
    try:
        for table in graphlib.TopologicalSorter(deps).static_order():
            ranks[table] = max((ranks[d] + 1 for d in deps[table]), default=0)
    except graphlib.CycleError as err:
        raise ManifestError("foreign-key cycle: " + " -> ".join(err.args[1])) from err
    return ranks


def default_literal(prop, column):
    """SiennaSchemas default first, then the DB DEFAULT, else None."""
    if prop.get("default") is not None:
        return sql_literal(prop["default"])
    return column["default"]


def component_entry(conn, schemas_root, inputs, table, comp, rank, units_index):
    cfg = inputs["codegen"].get(table, {})
    config = inputs["config"]
    renames = {p: o["column"] for p, o in cfg.get("columns", {}).items() if "column" in o}
    attribute_channel = set(cfg.get("attribute_channel", []))
    skip = set(cfg.get("skip", []))
    name = comp["component"]
    constants = config["constants"].get(name, {})
    columns = table_columns(conn, table)
    schema = schema_doc(schemas_root, comp["file"])
    props = schema.get("properties", {})
    if "id" not in props:
        raise ManifestError(f"{name} has no id property")
    decomposed = {p: t for p, t in cfg.get("decomposed", {}).items() if p in props}

    bound = {}
    attributes = []
    skipped = []
    for prop_name, prop in props.items():
        column = renames.get(prop_name, prop_name)
        if column in columns and not columns[column]["hidden"]:
            kind = sql_type_for(prop, schemas_root, comp["file"])[0]
            bound[column] = {
                "path": prop_name,
                "encode": ENCODING_BY_KIND[kind],
                "default": default_literal(prop, columns[column]),
            }
        elif prop_name in decomposed:
            continue
        elif prop_name in attribute_channel:
            attributes.append(
                attribute_plan(
                    name, comp, prop_name, prop, schemas_root, units_index,
                    cfg.get("attribute_units", {}).get(prop_name),
                )
            )
        elif prop_name in skip:
            skipped.append(prop_name)
        else:
            raise ManifestError(
                f"{name}.{prop_name} has no column, attribute channel, decomposed, or skip entry"
            )
    for targets in decomposed.values():
        for column, path in targets.items():
            bound[column] = {
                "path": path,
                "encode": ENCODING_BY_SQL_TYPE[columns[column]["type"]],
                "default": columns[column]["default"],
            }

    for column, info in columns.items():
        if info["hidden"] or column in bound or column in constants:
            continue
        if info["notnull"] and info["default"] is None:
            raise ManifestError(
                f"{name}: {table}.{column} is NOT NULL with no default and no SDK source"
            )

    ordered = ["id"] + [c for c in columns if c in bound and c != "id"]
    placeholders = []
    bindings = []
    defaults = {}
    for column in ordered:
        spec = bound[column]
        bindings.append({"path": spec["path"], "encode": spec["encode"]})
        if column != "id" and spec["default"] is not None:
            placeholders.append(f"COALESCE(?, {spec['default']})")
            defaults[spec["path"]] = default_value(conn, spec["default"], spec["encode"])
        else:
            placeholders.append("?")
    # The values that the database holds as JSON text or as attribute rows.
    stored_as_json = {b["path"] for b in bindings if b["encode"] == "json"}
    stored_as_json |= {a["field"] for a in attributes}
    roots = {p.split(".")[0] for p in stored_as_json}
    integers = [
        found
        for found in integer_paths(schemas_root, {p: props[p] for p in roots}, comp["file"], name)
        if any(found == p or found.startswith(f"{p}.") for p in stored_as_json)
    ]
    bound_columns = list(ordered)
    for column, value in sorted(constants.items()):
        ordered.append(column)
        placeholders.append(sql_literal(value))
    row_sql = (
        f"INSERT INTO {table} ({', '.join(ordered)}) VALUES ({', '.join(placeholders)})"
    )
    entity_sql = (
        "INSERT INTO entities (id, entity_table, entity_type) "
        f"VALUES (?, {sql_literal(table)}, {sql_literal(name)})"
    )
    return {
        "table": table,
        "rank": rank,
        "entity_sql": entity_sql,
        "row_sql": row_sql,
        "bindings": bindings,
        "attributes": sorted(attributes, key=lambda a: a["field"]),
        "skip": sorted(skipped),
        "columns": bound_columns,
        "constants": constants,
        "defaults": defaults,
        "integers": integers,
        "required": sorted(schema.get("required", [])),
        "on_clear": on_clear(schema),
    }


def association_entry(conn, schemas_root, section, rel_file):
    columns = table_columns(conn, section)
    props = schema_doc(schemas_root, rel_file)["properties"]
    names = [p for p in props if p in columns]
    missing = sorted(set(props) - set(names))
    if missing:
        raise ManifestError(f"{section}: schema properties with no column: {missing}")
    bindings = [
        {
            "path": p,
            "encode": ENCODING_BY_KIND[sql_type_for(props[p], schemas_root, rel_file)[0]],
        }
        for p in names
    ]
    row_sql = f"INSERT INTO {section} ({', '.join(names)}) VALUES ({', '.join('?' for _ in names)})"
    fk = fk_columns(conn, section)
    references = [p for p in names if p in fk]
    return {
        "section": section, "row_sql": row_sql, "bindings": bindings, "references": references,
        "columns": names,
    }


def resolved_encoding(prop, schemas_root, rel_file):
    """A wire property's encoding, following $refs down to plain string types."""
    while "$ref" in prop:
        prop, rel_file = resolve_ref(schemas_root, prop["$ref"], rel_file)
    return ENCODING_BY_KIND[sql_type_for(prop, schemas_root, rel_file)[0]]


def time_series_views(schema_dir):
    """The CREATE VIEW statements over infrastore's export, one per entry."""
    statements, pending = [], ""
    with open(os.path.join(schema_dir, "time_series_views.sql"), encoding="utf-8") as f:
        for line in f:
            pending += line
            if sqlite3.complete_statement(pending):
                statements.append(pending.strip())
                pending = ""
    return statements


def time_series_entry(conn, schemas_root, spec, schema_dir):
    """Association INSERT over the union of the storable series types' wire
    properties, plus the feature-set INSERT the SDKs pair with it and the views
    they create after copying the export in."""
    section = spec["section"]
    columns = table_columns(conn, section)
    props = {}
    defaults = {}
    for branch in schema_doc(schemas_root, spec["file"])["oneOf"]:
        node, rel_file = resolve_ref(schemas_root, branch["$ref"], spec["file"])
        if node["properties"]["time_series_type"]["const"] in spec["unsupported_types"]:
            continue
        for name, prop in node["properties"].items():
            props.setdefault(name, (prop, rel_file))
            defaults.setdefault(name, set()).add(json.dumps(prop.get("default")))
    by_column = {}
    literals = {}
    for name, (prop, rel_file) in props.items():
        column = spec["columns"].get(name, name)
        if column not in columns:
            raise ManifestError(f"{section}: wire property {name} has no column")
        encoding = spec["encodings"].get(name) or resolved_encoding(prop, schemas_root, rel_file)
        value = spec["placeholders"].get(name, "?")
        # A default the series types disagree on, like time_series_type's, is none.
        default = default_literal(prop if len(defaults[name]) == 1 else {}, columns[column])
        if default is not None:
            value = f"COALESCE({value}, {default})"
            literals[column] = default
        by_column[column] = ({"path": name, "encode": encoding}, value)
    names = [c for c in columns if c in by_column]
    values = [by_column[c][1] for c in names]
    bindings = [by_column[c][0] for c in names]
    defaults = {}
    integers = []
    for column, binding in zip(names, bindings):
        prop, rel_file = props[binding["path"]]
        if binding["encode"] == "json":
            integers += integer_paths(schemas_root, {binding["path"]: prop}, rel_file, section)
        if column in literals:
            defaults[binding["path"]] = default_value(conn, literals[column], binding["encode"])
    fk = fk_columns(conn, section)
    return {
        "section": section,
        "row_sql": f"INSERT INTO {section} ({', '.join(names)}) VALUES ({', '.join(values)})",
        "bindings": bindings,
        "references": [b["path"] for b, c in zip(bindings, names) if c in fk],
        "columns": names,
        "read_columns": spec["read_columns"],
        "defaults": defaults,
        "integers": sorted(integers),
        # DO NOTHING on the key only: OR IGNORE would also swallow the reserved-key CHECK.
        "feature_sql": (
            "INSERT INTO feature_sets (features_hash, key, value_kind, value_int, "
            "value_float, value_bool, value_str) VALUES (?, ?, ?, ?, ?, ?, ?) "
            "ON CONFLICT (features_hash, key) DO NOTHING"
        ),
        "unsupported_types": spec["unsupported_types"],
        "id_offset_sql": TIME_SERIES_ID_OFFSET_SQL,
        "named_ids_sql": TIME_SERIES_NAMED_IDS_SQL,
        "store_sql": "INSERT INTO time_series_stores (id_offset, sidecar) VALUES (?, ?)",
        # Tagged by the ids this document's insert just wrote, given as a JSON array.
        "store_rows_sql": (
            "UPDATE time_series_associations SET store_id = ? "
            "WHERE id IN (SELECT value FROM json_each(?))"
        ),
        "values_prefix_sql": "UPDATE time_series_stores SET values_prefix = ? WHERE id = ?",
        "exported_stores_sql": (
            "SELECT id, values_prefix FROM time_series_stores "
            "WHERE values_prefix IS NOT NULL ORDER BY id"
        ),
        "table_prefix": TIME_SERIES_TABLE_PREFIX,
        "export_views": TIME_SERIES_EXPORT_VIEWS,
        "views_sql": time_series_views(schema_dir),
    }


def settings_entry(conn):
    """INSERT of the one system_settings row; the first document that is stored keeps it."""
    columns = table_columns(conn, "system_settings")
    names = [c for c in columns if c != "id"]
    row_sql = (
        f"INSERT INTO system_settings (id, {', '.join(names)}) "
        f"VALUES (1, {', '.join('?' for _ in names)}) "
        # DO NOTHING on the key only: OR IGNORE would also swallow the frequency CHECK.
        "ON CONFLICT (id) DO NOTHING"
    )
    encodings = {"TEXT": "text", "REAL": "real"}
    bindings = [{"path": c, "encode": encodings[columns[c]["type"]]} for c in names]
    return {"row_sql": row_sql, "bindings": bindings}


def document_skeleton(schemas_path, user_version):
    """{field: empty value} for each field that SystemDocument requires."""
    schema = schema_doc(schemas_path, "Core/SystemDocument.json")
    empty = {"object": {}, "array": []}
    skeleton = {}
    for name in schema["required"]:
        kind = schema["properties"][name]["type"]
        # A field that can be null has no other empty value.
        skeleton[name] = empty.get(kind) if isinstance(kind, str) else None
    release = (user_version // 10000, user_version // 100 % 100, user_version % 100)
    skeleton["schema_version"] = ".".join(map(str, release))
    return skeleton


def document_keys(schemas_path):
    """Each top-level key of an operations document or a portfolio document."""
    files = ("Core/SystemDocument.json", "Investments/PortfolioDocument.json")
    return sorted({k for f in files for k in schema_doc(schemas_path, f)["properties"]})


def build_manifest(schemas_path, schema_dir=SCHEMA_DIR):
    inputs = load_inputs(schema_dir)
    config = inputs["config"]
    conn = build_db(schema_dir)
    tables = inputs["schema_map"]
    ranks = compute_ranks(conn, tables)
    units_index = load_units_index(schemas_path)
    components = {}
    for table in sorted(tables):
        for comp in tables[table]:
            components[comp["component"]] = component_entry(
                conn, schemas_path, inputs, table, comp, ranks[table], units_index
            )
    for entry in components.values():
        sql = entry["row_sql"]
        conn.execute("EXPLAIN " + sql, [None] * sql.count("?"))
    associations = [
        association_entry(conn, schemas_path, section, rel_file)
        for section, rel_file in config["association_sections"]
    ]
    time_series = time_series_entry(conn, schemas_path, config["time_series"], schema_dir)
    for sql in (time_series["row_sql"], time_series["feature_sql"]):
        conn.execute("EXPLAIN " + sql, [None] * sql.count("?"))
    supplemental = supplemental_schemas(schemas_path, config)
    object_tables = set(tables) | {"plants", "supplemental_attributes"}
    codegen = inputs["codegen"]
    references = object_references(conn, object_tables)
    list_references = [
        {"component": name, "field": field, "target": target}
        for name, entry in sorted(components.items())
        for field, target in sorted(codegen[entry["table"]].get("attribute_references", {}).items())
        if field in {a["field"] for a in entry["attributes"]}
    ]
    user_version = conn.execute("PRAGMA user_version").fetchone()[0]
    return {
        "document_skeleton": document_skeleton(schemas_path, user_version),
        "document_keys": document_keys(schemas_path),
        "schema_application_id": conn.execute("PRAGMA application_id").fetchone()[0],
        "document_fields": [c for c in table_columns(conn, "system_settings") if c != "id"],
        "settings": settings_entry(conn),
        "references": references,
        "list_references": list_references,
        "json_references": sorted(
            (
                {"component": component, "path": path}
                for path, names in config["json_references"].items()
                for component in names
            ),
            key=lambda r: (r["component"], r["path"]),
        ),
        "name_references": config["name_references"],
        # A delete trigger deletes the circuits with the transformer that names them.
        "owned": [
            {"table": r["table"], "column": r["column"]}
            for r in references
            if r["target"] == "transformer_circuits"
        ],
        "shared": ["arcs", "plants", "supplemental_attributes"],
        "schema_user_version": user_version,
        "vocabulary": vocabulary(inputs["config"], components, schemas_path),
        "components": components,
        "attribute_sql": (
            "INSERT INTO attributes (entity_id, TYPE, name, value, unit, quantity_kind) "
            "VALUES (?, ?, ?, ?, ?, ?)"
        ),
        "supplemental_attributes": {
            "plant_types": sorted(config["plant_attribute_types"]),
            "plant_sql": "INSERT INTO plants (id, name, TYPE, value) VALUES (?, ?, ?, ?)",
            "attribute_sql": (
                "INSERT INTO supplemental_attributes (id, TYPE, value) VALUES (?, ?, ?)"
            ),
            "integers": {
                name: integer_paths(
                    schemas_path,
                    {p: n for p, n in schema["properties"].items() if p != "id"},
                    rel_file,
                    name,
                )
                for name, (schema, rel_file) in supplemental.items()
            },
            "required": {
                name: sorted(schema.get("required", []))
                for name, (schema, _) in supplemental.items()
            },
            "fields": {
                name: sorted(schema["properties"]) for name, (schema, _) in supplemental.items()
            },
        },
        "associations": associations,
        "time_series": time_series,
        "unsupported_sections": config["unsupported_sections"],
    }


def render(document):
    return json.dumps(document, indent=2, sort_keys=True) + "\n"
