//! Create a SiennaGridDB SQLite database, insert SiennaSchemas documents, read them back, change and delete objects.
//!
//! The crate interprets `schema/insert_manifest.json`; it holds no list of tables or fields.
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)
)]

mod db;
mod delete;
mod encode;
mod error;
mod insert;
mod load;
mod manifest;
mod normal;
mod read;
mod report;

pub use db::{GridDb, read_json};
pub use error::{Conflict, Error, Result};
pub use load::LoadOptions;
pub use normal::normal_form;
pub use read::Selection;
pub use report::{ChangeReport, Changed, FieldChange, InsertReport, Item, Reference, Run};
