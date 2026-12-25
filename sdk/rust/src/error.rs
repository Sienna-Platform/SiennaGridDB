use std::path::PathBuf;

use crate::{Item, Reference};

/// Why an operation did nothing. A failed write leaves the database as it was.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The change would break what stays. `references` names each place that stops it.
    #[error("{reason}{}", references_text(.references))]
    Refused {
        reason: String,
        references: Vec<Reference>,
    },
    /// A load refused: each item of the document that cannot replace what the database holds.
    #[error("the document cannot replace the database:{}", conflicts_text(.0))]
    Conflicts(Vec<Conflict>),
    /// Another program writes, or holds a lock. Try again later.
    #[error("the database is busy or locked by another program")]
    Busy,
    /// The document, or a row of it, cannot be stored.
    #[error("{0}")]
    Invalid(String),
    #[error(
        "{}: database has {what} {found}; this crate writes {expected}: \
         build the database again from its document",
        path.display()
    )]
    Version {
        path: PathBuf,
        what: &'static str,
        found: i64,
        expected: i64,
    },
    #[error("the database has no object with the id {}", list(.0))]
    NotFound(Vec<i64>),
    #[error("{} already exists; create never overwrites", .0.display())]
    Exists(PathBuf),
    #[error("SQLite: {0}")]
    Sqlite(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{}: {source}", path.display())]
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
}

/// One reason that stops a load.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[non_exhaustive]
pub struct Conflict {
    pub item: Item,
    pub reason: String,
}

/// The type, id and name of an item.
fn item_text(item: &Item) -> String {
    let id = item.id.map(|id| format!(" id={id}")).unwrap_or_default();
    let name = item.name.as_ref();
    let name = name.map(|n| format!(" name={n}")).unwrap_or_default();
    format!("{}{id}{name}", item.kind)
}

fn conflicts_text(conflicts: &[Conflict]) -> String {
    conflicts
        .iter()
        .map(|c| format!("\n  {}: {}", item_text(&c.item), c.reason))
        .collect()
}

fn references_text(references: &[Reference]) -> String {
    references
        .iter()
        .map(|r| {
            let series = r.series.as_ref().map(|s| {
                // The text of an item starts with its section, which says less here.
                let text = item_text(s);
                let text = text.strip_prefix(&s.kind).unwrap_or(&text);
                format!(" (time series{text})")
            });
            let series = series.unwrap_or_default();
            format!(
                "\n  {}: {} -> {}{series}",
                item_text(&r.from),
                r.field,
                r.to
            )
        })
        .collect()
}

fn list(ids: &[i64]) -> String {
    ids.iter()
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

pub type Result<T> = std::result::Result<T, Error>;

/// The SQLite result of a statement as a result of this crate.
pub(crate) trait Db<T> {
    fn db(self) -> Result<T>;
    /// As `db`, but an error that is not a lock names `what` failed.
    fn within(self, what: impl std::fmt::Display) -> Result<T>;
}

impl<T> Db<T> for rusqlite::Result<T> {
    fn db(self) -> Result<T> {
        self.map_err(|e| busy(&e).unwrap_or_else(|| Error::Sqlite(Box::new(e))))
    }

    fn within(self, what: impl std::fmt::Display) -> Result<T> {
        self.map_err(|e| busy(&e).unwrap_or_else(|| Error::Invalid(format!("{what}: {e}"))))
    }
}

fn busy(error: &rusqlite::Error) -> Option<Error> {
    use rusqlite::ErrorCode::{DatabaseBusy, DatabaseLocked};
    matches!(
        error.sqlite_error_code(),
        Some(DatabaseBusy | DatabaseLocked)
    )
    .then_some(Error::Busy)
}
