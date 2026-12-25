"""Load the bundled insert manifest and precompute per-type lookups."""

import json
from functools import lru_cache
from importlib import resources


def data_text(name):
    return resources.files("sienna_griddb_tools").joinpath("data", name).read_text("utf-8")


@lru_cache(maxsize=1)
def load_manifest():
    manifest = json.loads(data_text("insert_manifest.json"))
    for type_name, plan in manifest["components"].items():
        plan["type_name"] = type_name
        plan["known_fields"] = (
            {b["path"].split(".")[0] for b in plan["bindings"]}
            | {a["field"] for a in plan["attributes"]}
        )
        # The keys of each field that is split over columns, such as Y.
        parts = {}
        for field, _, part in (b["path"].partition(".") for b in plan["bindings"]):
            if part:
                parts.setdefault(field, set()).add(part)
        plan["parts"] = parts
    for plan in [*manifest["associations"], manifest["time_series"]]:
        plan["known_fields"] = {b["path"] for b in plan["bindings"]}
    return manifest
