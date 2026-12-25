"""Create, open, and seed GridDB databases."""

import os
import pathlib
import sqlite3

from .errors import GridDBToolsError
from .manifest import data_text, load_manifest

MIN_SQLITE = (3, 45, 0)
SCHEMA_FILES = ("schema.sql", "triggers.sql", "unit_registry.sql", "views.sql")


def _connect(path, *, create):
    if sqlite3.sqlite_version_info < MIN_SQLITE:
        raise GridDBToolsError(
            f"SQLite {sqlite3.sqlite_version} is older than the required 3.45.0"
        )
    if create:
        conn = sqlite3.connect(path, isolation_level=None)
    else:
        # mode=rw: a mistyped path fails instead of leaving an empty database behind.
        uri = pathlib.Path(path).absolute().as_uri() + "?mode=rw"
        try:
            conn = sqlite3.connect(uri, uri=True, isolation_level=None)
        except sqlite3.OperationalError as exc:
            raise GridDBToolsError(f"{path}: {exc}") from exc
    conn.execute("PRAGMA foreign_keys = ON")
    # A document inserts in one savepoint, so every row opens a statement journal;
    # on disk that file I/O dominates the insert. Set at open: no temp tables yet.
    conn.execute("PRAGMA temp_store = MEMORY")
    return conn


def open_database(path):
    conn = _connect(path, create=False)
    found = conn.execute("PRAGMA user_version").fetchone()[0]
    expected = load_manifest()["schema_user_version"]
    if found != expected:
        conn.close()
        raise GridDBToolsError(
            f"{path} has user_version {found}; this package writes schema version {expected}"
        )
    mismatch = application_id_mismatch(conn)
    if mismatch:
        conn.close()
        raise GridDBToolsError(f"{path}: {mismatch}")
    return conn


def application_id_mismatch(conn):
    """Why this package cannot write the database, or "" when it can."""
    found = conn.execute("PRAGMA application_id").fetchone()[0]
    expected = load_manifest()["schema_application_id"]
    if found == expected:
        return ""
    return (
        f"database has application_id {found}; this package writes {expected}: "
        "build the database again from its document"
    )


def seed_vocabulary(conn):
    vocab = load_manifest()["vocabulary"]
    conn.executemany(
        "INSERT OR IGNORE INTO entity_types (name, is_topology, is_dc) VALUES (?, ?, ?)",
        [
            (t["name"], int(t["is_topology"]), int(t["is_dc"]))
            for t in vocab["entity_types"]
        ],
    )
    for table, names in vocab.items():
        if table == "entity_types":
            continue
        conn.executemany(
            f"INSERT OR IGNORE INTO {table} (name) VALUES (?)", [(n,) for n in names]
        )


def create_database(path):
    if os.path.exists(path):
        raise FileExistsError(
            f"{path} already exists; create_database never overwrites"
        )
    conn = _connect(path, create=True)
    for name in SCHEMA_FILES:
        conn.executescript(data_text(name))
    seed_vocabulary(conn)
    return conn
