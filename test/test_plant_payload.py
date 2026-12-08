"""A plant's JSON payload keeps array order: canonical_json sorts object keys only."""

import sys

from conftest import REPO_ROOT

sys.path.insert(0, str(REPO_ROOT / "sdk" / "python" / "src"))
import sienna_griddb_tools as griddb  # noqa: E402


def test_unit_group_map_keeps_its_array_order(tmp_path):
    """The order of a unit group's ids is the commitment priority."""
    area_id, plant_id = 1, 2
    doc = {
        "components": {
            "Area": [
                {"id": area_id, "name": "area", "base_power": 100.0, "power_units": "NATURAL_UNITS"}
            ]
        },
        "supplemental_attributes": [
            {"id": plant_id, "name": "hydro plant", "unit_group_map": {"1": [11, 12, 13]}}
        ],
        "supplemental_attribute_associations": [
            {"component_id": area_id, "component_type": "Area",
             "attribute_id": plant_id, "attribute_type": "HydroPowerPlant"}
        ],
    }
    conn = griddb.create_database(str(tmp_path / "plant.sqlite"))
    try:
        report = griddb.insert_document(conn, doc, strict=True)
        assert report.inserted["plants"] == 1
        (unit_ids,) = conn.execute(
            """SELECT json_extract(value, '$.unit_group_map."1"') FROM plants WHERE id = ?""",
            (plant_id,),
        ).fetchone()
        assert unit_ids == "[11,12,13]"
    finally:
        conn.close()
