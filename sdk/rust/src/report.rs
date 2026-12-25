use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

/// Whether a change is written, or only reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Run {
    Write,
    Preview,
}

/// An object, or a row that has no id of its own.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Item {
    /// The type of an object, or the section or table of a row.
    pub kind: String,
    pub id: Option<i64>,
    pub name: Option<String>,
    /// The fields that identify a row.
    pub key: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct FieldChange {
    pub field: String,
    pub old: Option<Value>,
    pub new: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Changed {
    pub item: Item,
    pub fields: Vec<FieldChange>,
}

/// A reference that stops a change.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Reference {
    pub from: Item,
    pub field: String,
    /// The id of the referred object. For a time series: the id of its owner.
    pub to: i64,
    /// The time series, if the reference names one.
    pub series: Option<Item>,
}

/// What a change did, or, for a preview, would do.
#[derive(Debug, Default, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct ChangeReport {
    pub added: Vec<Item>,
    pub changed: Vec<Changed>,
    pub removed: Vec<Item>,
    pub absent: Vec<Item>,
    pub not_stored: InsertReport,
    pub written: bool,
}

/// What an insert wrote, and what it could not. The JSON form is that of the other SDKs.
#[derive(Debug, Default, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct InsertReport {
    pub inserted: BTreeMap<String, u64>,
    pub skipped_fields: BTreeMap<String, BTreeMap<String, u64>>,
    pub unsupported: BTreeMap<String, u64>,
}

impl InsertReport {
    pub(crate) fn add_inserted(&mut self, key: &str) {
        *self.inserted.entry(key.to_owned()).or_default() += 1;
    }

    pub(crate) fn add_skipped(&mut self, type_name: &str, field: &str) {
        let fields = self.skipped_fields.entry(type_name.to_owned()).or_default();
        *fields.entry(field.to_owned()).or_default() += 1;
    }

    pub(crate) fn add_unsupported(&mut self, key: &str, n: usize) {
        *self.unsupported.entry(key.to_owned()).or_default() += n as u64;
    }
}
