//! The parts of the insert manifest that this crate reads.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::{Error, Result};

/// The table of the plants, which the manifest does not list.
pub(crate) const PLANTS: &str = "plants";

#[derive(Deserialize)]
pub(crate) struct Manifest {
    pub schema_user_version: i64,
    pub schema_application_id: i64,
    pub vocabulary: Vocabulary,
    pub components: BTreeMap<String, Component>,
    pub attribute_sql: String,
    pub supplemental_attributes: Supplemental,
    pub associations: Vec<Association>,
    pub time_series: TimeSeries,
    pub unsupported_sections: BTreeMap<String, String>,
    pub settings: Settings,
    pub document_fields: Vec<String>,
    /// Each top-level key that a document can have.
    pub document_keys: Vec<String>,
    /// Each field that the document schema requires, with its empty value.
    pub document_skeleton: serde_json::Map<String, serde_json::Value>,
    pub references: Vec<Reference>,
    pub list_references: Vec<ListReference>,
    pub json_references: Vec<JsonReference>,
    pub name_references: Vec<NameReference>,
    /// The columns whose object belongs to the row and is deleted with it.
    pub owned: Vec<Owned>,
    /// The tables whose objects go with their last user. A table uses the ones after it.
    pub shared: Vec<String>,
}

#[derive(Deserialize)]
pub(crate) struct Owned {
    pub table: String,
    pub column: String,
}

#[derive(Deserialize)]
pub(crate) struct NameReference {
    pub component: String,
    pub path: String,
    /// `keys` or `values`
    pub names: String,
}

#[derive(Deserialize)]
pub(crate) struct Reference {
    pub table: String,
    pub column: String,
    /// The table of the referred object.
    pub target: String,
    /// The column is NOT NULL.
    pub required: bool,
}

#[derive(Deserialize)]
pub(crate) struct ListReference {
    pub component: String,
    pub field: String,
}

#[derive(Deserialize)]
pub(crate) struct JsonReference {
    pub component: String,
    pub path: String,
}

/// The value that the database stores for an absent field, for each path.
pub(crate) type Defaults = BTreeMap<String, serde_json::Value>;

#[derive(Deserialize)]
pub(crate) struct Vocabulary {
    pub entity_types: Vec<EntityType>,
    /// {table: names} for each other vocabulary table.
    #[serde(flatten)]
    pub names: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
pub(crate) struct EntityType {
    pub name: String,
    pub is_topology: bool,
    pub is_dc: bool,
}

#[derive(Deserialize)]
pub(crate) struct Component {
    pub rank: i64,
    pub table: String,
    /// The column of each binding.
    pub columns: Vec<String>,
    pub defaults: Defaults,
    /// The paths in JSON data whose numbers are integers; `*` is each item or value.
    pub integers: Vec<String>,
    pub entity_sql: String,
    pub row_sql: String,
    pub bindings: Vec<Binding>,
    pub attributes: Vec<Attribute>,
    /// The fields that SiennaSchemas requires.
    pub required: Vec<String>,
    /// {field: {other field: value}}: what to write when `field` is cleared.
    #[serde(default)]
    pub on_clear: BTreeMap<String, serde_json::Map<String, serde_json::Value>>,
}

impl Component {
    /// The field that is bound to a column, if one is.
    pub fn field_of(&self, column: &str) -> Option<&str> {
        let at = self.columns.iter().position(|c| c == column)?;
        Some(&self.bindings.get(at)?.path)
    }

    /// The column of a field, if it has one.
    pub fn column_of(&self, field: &str) -> Option<(&str, Encoding)> {
        let at = self.bindings.iter().position(|b| b.path == field)?;
        Some((self.columns.get(at)?, self.bindings.get(at)?.encode))
    }

    /// Whether a column or an attribute row takes the field, whole or split.
    pub fn has_field(&self, field: &str) -> bool {
        let head = |b: &Binding| b.path.split('.').next() == Some(field);
        self.attributes.iter().any(|a| a.field == field) || self.bindings.iter().any(head)
    }
}

#[derive(Deserialize)]
pub(crate) struct Binding {
    pub path: String,
    pub encode: Encoding,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Encoding {
    Int,
    Real,
    Text,
    Bool,
    Json,
    FeaturesHash,
}

#[derive(Deserialize)]
pub(crate) struct Attribute {
    pub field: String,
    pub unit_field: Option<String>,
    /// The unit for each value of `unit_field`, or for "" when there is none.
    pub arms: BTreeMap<String, Unit>,
    pub exempt: bool,
}

impl Attribute {
    /// The unit that the object's own value of `unit_field` selects.
    pub fn unit(&self, object: &serde_json::Value) -> Option<&Unit> {
        let key = match self.unit_field.as_deref() {
            Some(field) if !field.is_empty() => object.get(field)?.as_str()?,
            _ => "",
        };
        self.arms.get(key)
    }

    /// Whether the database takes this value: a number needs a unit.
    pub fn stores(&self, object: &serde_json::Value, value: &serde_json::Value) -> bool {
        self.unit(object).is_some() || self.exempt || value.is_string() || value.is_boolean()
    }
}

#[derive(Deserialize)]
pub(crate) struct Unit {
    pub unit: Option<String>,
    pub quantity_kind: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct Supplemental {
    pub plant_types: Vec<String>,
    pub plant_sql: String,
    pub attribute_sql: String,
    pub integers: BTreeMap<String, Vec<String>>,
    pub required: BTreeMap<String, Vec<String>>,
    pub fields: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
pub(crate) struct Association {
    pub section: String,
    pub row_sql: String,
    pub bindings: Vec<Binding>,
    pub references: Vec<String>,
    pub columns: Vec<String>,
}

impl Supplemental {
    /// The table that holds the objects of this type.
    pub fn table_of(&self, kind: &str) -> &'static str {
        if self.plant_types.iter().any(|t| t == kind) {
            PLANTS
        } else {
            "supplemental_attributes"
        }
    }
}

impl Association {
    /// The columns that hold object ids.
    pub fn reference_columns(&self) -> Vec<&str> {
        self.bindings
            .iter()
            .zip(&self.columns)
            .filter(|(b, _)| self.references.contains(&b.path))
            .map(|(_, c)| c.as_str())
            .collect()
    }
}

#[derive(Deserialize)]
pub(crate) struct TimeSeries {
    pub columns: Vec<String>,
    /// {column: SQL expression} where the read differs from the column.
    pub read_columns: BTreeMap<String, String>,
    pub defaults: Defaults,
    pub integers: Vec<String>,
    pub section: String,
    pub row_sql: String,
    pub bindings: Vec<Binding>,
    pub references: Vec<String>,
    pub unsupported_types: BTreeMap<String, String>,
    pub feature_sql: String,
    pub id_offset_sql: String,
    pub named_ids_sql: String,
    pub store_sql: String,
    pub store_rows_sql: String,
}

#[derive(Deserialize)]
pub(crate) struct Settings {
    pub row_sql: String,
    pub bindings: Vec<Binding>,
}

pub(crate) fn manifest() -> Result<&'static Manifest> {
    static MANIFEST: OnceLock<std::result::Result<Manifest, String>> = OnceLock::new();
    MANIFEST
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../../schema/insert_manifest.json"))
                .map_err(|e| format!("the bundled insert manifest: {e}"))
        })
        .as_ref()
        .map_err(|message| Error::Invalid(message.clone()))
}
