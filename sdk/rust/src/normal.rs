//! The normal form of an object or row: no `null` fields, the defaults of the database
//! filled in, and each number written as its type says. Two objects are equal if their
//! normal forms are equal.

use serde_json::{Map, Number, Value};

use crate::Result;
use crate::encode::{float_of, int_of};
use crate::insert::value_at;
use crate::manifest::{Binding, Component, Defaults, Encoding, Manifest, manifest};

/// The normal form of `object`. `kind` is a component type, a supplemental attribute
/// type or an association section.
pub fn normal_form(kind: &str, object: &Value) -> Result<Value> {
    Ok(normal(manifest()?, kind, object))
}

pub(crate) fn normal(manifest: &Manifest, kind: &str, object: &Value) -> Value {
    let none = Defaults::new();
    let supplemental = &manifest.supplemental_attributes;
    let association = manifest.associations.iter().find(|a| a.section == kind);
    let series = &manifest.time_series;
    let out = if let Some(plan) = manifest.components.get(kind) {
        component(plan, object)
    } else if let Some(integers) = supplemental.integers.get(kind) {
        present(object)
            .map(|(field, value)| {
                let value = if field == "id" {
                    integer(value)
                } else {
                    typed(value, Encoding::Json, field, integers)
                };
                (field.clone(), value)
            })
            .collect()
    } else if let Some(plan) = association {
        fields(&plan.bindings, &none, &[], object)
    } else if series.section == kind {
        fields(&series.bindings, &series.defaults, &series.integers, object)
    } else {
        present(object)
            .map(|(field, value)| (field.clone(), value.clone()))
            .collect()
    };
    Value::Object(out)
}

/// The fields of an object that are not `null`.
fn present(object: &Value) -> impl Iterator<Item = (&String, &Value)> {
    object
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, value)| !value.is_null())
}

/// The fields that have a column, and the attributes that the database takes.
fn component(plan: &Component, object: &Value) -> Map<String, Value> {
    let mut out = fields(&plan.bindings, &plan.defaults, &plan.integers, object);
    for attribute in &plan.attributes {
        if let Some(value) = object.get(&attribute.field).filter(|v| !v.is_null())
            && attribute.stores(object, value)
        {
            let value = typed(value, Encoding::Json, &attribute.field, &plan.integers);
            out.insert(attribute.field.clone(), value);
        }
    }
    out
}

/// The fields of the bindings. A path with dots makes the objects above its value.
fn fields(
    bindings: &[Binding],
    defaults: &Defaults,
    integers: &[String],
    object: &Value,
) -> Map<String, Value> {
    let mut out = Map::new();
    for binding in bindings {
        let found = value_at(object, &binding.path)
            .filter(|v| !v.is_null())
            .or_else(|| defaults.get(&binding.path));
        if let Some(value) = found {
            let value = typed(value, binding.encode, &binding.path, integers);
            set(&mut out, &binding.path, value);
        }
    }
    out
}

pub(crate) fn set(out: &mut Map<String, Value>, path: &str, value: Value) {
    match path.split_once('.') {
        None => {
            out.insert(path.to_owned(), value);
        }
        Some((head, rest)) => {
            let node = out.entry(head).or_insert_with(|| Value::Object(Map::new()));
            if let Value::Object(map) = node {
                set(map, rest, value);
            }
        }
    }
}

/// `value`, the value at `path`, with each number written as its type says.
pub(crate) fn typed(value: &Value, encoding: Encoding, path: &str, integers: &[String]) -> Value {
    match (encoding, value) {
        (Encoding::Int, _) => integer(value),
        (Encoding::Real, Value::Number(n)) => float(n),
        (Encoding::Json, _) => walk(value, &mut path.split('.').collect(), integers),
        _ => value.clone(),
    }
}

fn walk<'a>(value: &'a Value, path: &mut Vec<&'a str>, integers: &[String]) -> Value {
    let mut below = |key: &'a str, value: &'a Value| {
        path.push(key);
        let out = walk(value, path, integers);
        path.pop();
        out
    };
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| (key.clone(), below(key, value)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(|v| below("*", v)).collect()),
        Value::Number(n) => {
            let is_integer = integers.iter().any(|pattern| {
                let mut parts = pattern.split('.');
                path.iter()
                    .all(|key| parts.next().is_some_and(|p| p == "*" || p == *key))
                    && parts.next().is_none()
            });
            if is_integer { integer(value) } else { float(n) }
        }
        other => other.clone(),
    }
}

fn integer(value: &Value) -> Value {
    int_of(value).map_or_else(|| value.clone(), Value::from)
}

/// With a point. `-0.0` is `0.0`, as the database stores it. An integer that a float
/// does not hold stays an integer.
fn float(number: &Number) -> Value {
    match float_of(number) {
        Some(0.0) => Value::from(0.0),
        Some(float) => Value::from(float),
        None => Value::Number(number.clone()),
    }
}
