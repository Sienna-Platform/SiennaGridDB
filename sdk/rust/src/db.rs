use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, TransactionBehavior};
use serde_json::Value;

use crate::error::Db;
use crate::manifest::{Manifest, manifest};
use crate::{Error, InsertReport, Result, insert};

const SCHEMA: [&str; 4] = [
    include_str!("../../../schema/schema.sql"),
    include_str!("../../../schema/triggers.sql"),
    include_str!("../../../schema/unit_registry.sql"),
    include_str!("../../../schema/views.sql"),
];
/// How long a write waits for another program that writes.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// One SiennaGridDB database.
pub struct GridDb {
    pub(crate) conn: Connection,
}

impl GridDb {
    /// Makes a new database with the schema and the vocabulary. It never overwrites a file.
    pub fn create(path: &Path) -> Result<GridDb> {
        fs::File::create_new(path).map_err(|source| match source.kind() {
            std::io::ErrorKind::AlreadyExists => Error::Exists(path.to_owned()),
            _ => Error::Io {
                path: path.to_owned(),
                source,
            },
        })?;
        build(path).inspect_err(|_| {
            // The error of the build is the one to report.
            let _ = fs::remove_file(path);
        })
    }

    /// Opens a database that has the schema version and the application id of this crate.
    /// It keeps the journal mode of the database.
    pub fn open(path: &Path) -> Result<GridDb> {
        let conn = connect(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        check(&conn, path, manifest()?)?;
        Ok(GridDb { conn })
    }

    /// As [`GridDb::open`], but each write fails.
    pub fn open_read_only(path: &Path) -> Result<GridDb> {
        let conn = connect(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        check(&conn, path, manifest()?)?;
        Ok(GridDb { conn })
    }

    /// Inserts a whole SystemDocument in one transaction. With `strict`, data that the
    /// database cannot store is an error. Values of time series are not stored.
    pub fn insert_document(&mut self, doc: &Value, strict: bool) -> Result<InsertReport> {
        self.insert(doc, strict, None)
    }

    /// Inserts the document in a file, and records the time series file that it names,
    /// beside it, as the other SDKs do. Portfolios are not supported.
    pub fn insert_file(&mut self, path: &Path, strict: bool) -> Result<InsertReport> {
        let io = |source| Error::Io {
            path: path.to_owned(),
            source,
        };
        let doc = read_json(path)?;
        let named = |key: &str| {
            doc.get(key)
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
        };
        if named("base_system_file").is_some() {
            return Err(Error::Invalid(format!(
                "{}: base_system_file: portfolios are not supported",
                path.display()
            )));
        }
        let sidecar = match named("time_series_storage_file") {
            Some(name) => {
                let document = normalize(&std::path::absolute(path).map_err(io)?);
                // The name stays as the document writes it.
                let beside = document.with_file_name("").join(name);
                Some(beside.to_string_lossy().into_owned())
            }
            None => None,
        };
        self.insert(&doc, strict, sidecar.as_deref())
    }

    fn insert(&mut self, doc: &Value, strict: bool, sidecar: Option<&str>) -> Result<InsertReport> {
        let manifest = manifest()?;
        // Immediate: no other writer can take an id between a check and its insert.
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .db()?;
        let report = insert::document(&tx, manifest, doc, strict, sidecar)?;
        // Deferred foreign keys fail here; the drop of the transaction rolls back.
        tx.commit().within("the insert fails its commit checks")?;
        Ok(report)
    }
}

/// Reads a JSON file. It refuses an integer that does not fit in 64 bits.
pub fn read_json(path: &Path) -> Result<Value> {
    let text = fs::read(path).map_err(|source| Error::Io {
        path: path.to_owned(),
        source,
    })?;
    let value = serde_json::from_slice(&text).map_err(|source| Error::Json {
        path: path.to_owned(),
        source,
    })?;
    if let Some(number) = wide_integer(&text) {
        return Err(Error::Invalid(format!(
            "{}: the integer {number} does not fit in 64 bits",
            path.display()
        )));
    }
    Ok(value)
}

/// Removes `.` and `..` as text, as the Python SDK does for the directory of a document.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// The first integer of a JSON text that does not fit in 64 bits. The parser reads such an
/// integer as a float and loses digits without an error. `text` must be valid JSON.
fn wide_integer(text: &[u8]) -> Option<&str> {
    let mut i = 0;
    while i < text.len() {
        match text[i] {
            b'"' => {
                i += 1;
                while i < text.len() && text[i] != b'"' {
                    i += 1 + usize::from(text[i] == b'\\');
                }
                i += 1;
            }
            b'-' | b'0'..=b'9' => {
                let start = i;
                while i < text.len() && b"+-.eE0123456789".contains(&text[i]) {
                    i += 1;
                }
                let number = std::str::from_utf8(&text[start..i]).ok()?;
                if !number.contains(['.', 'e', 'E'])
                    && number.parse::<i64>().is_err()
                    && number.parse::<u64>().is_err()
                {
                    return Some(number);
                }
            }
            _ => i += 1,
        }
    }
    None
}

fn connect(path: &Path, mode: OpenFlags) -> Result<Connection> {
    // SQLite reads `:memory:` as no file, and may read `file:` as a URI.
    let path = if path.is_relative() {
        Path::new(".").join(path)
    } else {
        path.to_owned()
    };
    let conn = Connection::open_with_flags(path, mode | OpenFlags::SQLITE_OPEN_NO_MUTEX).db()?;
    configure(conn)
}

fn configure(conn: Connection) -> Result<Connection> {
    conn.busy_timeout(BUSY_TIMEOUT).db()?;
    // A document inserts in one transaction, so each row opens a statement journal;
    // on disk that file I/O dominates the insert.
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA temp_store = MEMORY;")
        .db()?;
    // The statements of each component type stay prepared.
    conn.set_prepared_statement_cache_capacity(256);
    Ok(conn)
}

fn set_wal(conn: &Connection) -> Result<()> {
    conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))
        .db()?;
    Ok(())
}

fn check(conn: &Connection, path: &Path, manifest: &Manifest) -> Result<()> {
    for (what, expected) in [
        ("user_version", manifest.schema_user_version),
        ("application_id", manifest.schema_application_id),
    ] {
        let found: i64 = conn
            .query_row(&format!("PRAGMA {what}"), [], |row| row.get(0))
            .within(path.display())?;
        if found != expected {
            return Err(Error::Version {
                path: path.to_owned(),
                what,
                found,
                expected,
            });
        }
    }
    Ok(())
}

fn build(path: &Path) -> Result<GridDb> {
    let mut conn = connect(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    set_wal(&conn)?;
    add_schema(&mut conn)?;
    Ok(GridDb { conn })
}

/// An empty database in memory.
pub(crate) fn in_memory() -> Result<Connection> {
    let mut conn = configure(Connection::open_in_memory().db()?)?;
    add_schema(&mut conn)?;
    Ok(conn)
}

fn add_schema(conn: &mut Connection) -> Result<()> {
    let manifest = manifest()?;
    // One transaction: without it, each statement of the schema is a commit of its own.
    let tx = conn.transaction().db()?;
    for script in SCHEMA {
        tx.execute_batch(script).db()?;
    }
    insert::seed_vocabulary(&tx, manifest)?;
    tx.commit().db()?;
    Ok(())
}
