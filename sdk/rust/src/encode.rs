//! The manifest encodings: a JSON value -> a SQLite parameter.

use std::fmt::Write;

use rusqlite::types::Value as Sql;
use serde_json::{Map, Number, Value};
use sha2::{Digest, Sha256};

use crate::manifest::Encoding;

/// Absent and `null` stay SQL NULL.
pub(crate) fn encode(encoding: Encoding, value: Option<&Value>) -> Result<Sql, String> {
    let Some(value) = value.filter(|v| !v.is_null()) else {
        return Ok(Sql::Null);
    };
    let wrong = |what: &str| format!("expected {what}, got {value}");
    match encoding {
        Encoding::Int => int_of(value)
            .map(Sql::Integer)
            .ok_or_else(|| wrong("an integer")),
        Encoding::Real => value
            .as_number()
            .and_then(float_of)
            .map(|f| Sql::Real(unsigned_zero(f)))
            .ok_or_else(|| wrong("a number that a 64-bit float holds")),
        Encoding::Text => value
            .as_str()
            .map(|s| Sql::Text(s.to_owned()))
            .ok_or_else(|| wrong("a string")),
        Encoding::Bool => value
            .as_bool()
            .map(|b| Sql::Integer(b.into()))
            .ok_or_else(|| wrong("a boolean")),
        Encoding::Json => Ok(Sql::Text(canonical_json(value))),
        Encoding::FeaturesHash => value
            .as_object()
            .ok_or_else(|| wrong("a feature map"))
            .and_then(features_hash)
            .map(Sql::Text),
    }
}

/// `0.0` for `-0.0`: SQLite versions disagree on whether they keep the sign.
pub(crate) fn unsigned_zero(x: f64) -> f64 {
    x + 0.0
}

/// The integer of an integer, or of a number without a fraction, that fits in 64 bits.
pub(crate) fn int_of(value: &Value) -> Option<i64> {
    let Value::Number(number) = value else {
        return None;
    };
    if let Some(i) = number.as_i64() {
        return Some(i);
    }
    let limit = 2f64.powi(63);
    number
        .as_f64()
        .filter(|f| number.is_f64() && f.fract() == 0.0 && *f >= -limit && *f < limit)
        .map(|f| f as i64)
}

/// The float of a number, when the float is the same number: a float, or an integer
/// that the float holds or writes with the same digits.
pub(crate) fn float_of(number: &Number) -> Option<f64> {
    let float = number.as_f64()?;
    if number.is_f64() {
        return Some(float);
    }
    let same = number.as_i128() == Some(float as i128)
        || canonical_json(&Value::from(float)) == number.to_string();
    same.then_some(float)
}

/// RFC 8785 text, as the other SDKs write it: keys in UTF-16 code-unit order, numbers as
/// ECMAScript writes them, no whitespace. An integer keeps all its digits.
pub(crate) fn canonical_json(value: &Value) -> String {
    let mut out = String::new();
    write_json(&mut out, value);
    out
}

fn write_json(out: &mut String, value: &Value) {
    match value {
        Value::Number(n) => match n.as_f64() {
            Some(f) if n.is_f64() => write_float(out, f),
            _ => out.push_str(&n.to_string()),
        },
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(out, item);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            let mut entries: Vec<_> = map.iter().collect();
            entries.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
            for (i, (key, item)) in entries.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                // The text of a JSON string is the same as in RFC 8785.
                let _ = write!(out, "{}:", Value::from(key.as_str()));
                write_json(out, item);
            }
            out.push('}');
        }
        other => {
            let _ = write!(out, "{other}");
        }
    }
}

/// ECMAScript Number::toString. A JSON value holds finite numbers only.
fn write_float(out: &mut String, x: f64) {
    if x == 0.0 {
        out.push('0');
        return;
    }
    if x < 0.0 {
        out.push('-');
    }
    // The shortest digits that give x back, as `d.ddde<exponent>`.
    let text = format!("{:e}", x.abs());
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let digits = mantissa.replace('.', "");
    let k = digits.len() as i32;
    // n: where the decimal point is, relative to the first digit.
    let n = exponent.parse::<i32>().unwrap_or(0) + 1;
    let zeros = |n: i32| "0".repeat(n.max(0) as usize);
    let _ = if k <= n && n <= 21 {
        write!(out, "{digits}{}", zeros(n - k))
    } else if 0 < n && n <= 21 {
        write!(out, "{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        write!(out, "0.{}{digits}", zeros(-n))
    } else if k == 1 {
        write!(out, "{digits}e{:+}", n - 1)
    } else {
        write!(out, "{}.{}e{:+}", &digits[..1], &digits[1..], n - 1)
    };
}

/// infrastore's features_hash, lowercase hex. Keys go in UTF-8 byte order; an integer
/// hashes as Int, a number with a point as Float.
pub(crate) fn features_hash(features: &Map<String, Value>) -> Result<String, String> {
    let mut entries: Vec<_> = features.iter().collect();
    entries.sort_by_key(|(key, _)| key.as_str());
    let mut digest = Sha256::new();
    digest.update(b"features\0");
    digest.update((entries.len() as u64).to_le_bytes());
    let text = |digest: &mut Sha256, s: &str| {
        digest.update((s.len() as u64).to_le_bytes());
        digest.update(s);
    };
    for (key, value) in entries {
        text(&mut digest, key);
        match value {
            Value::Bool(b) => digest.update([b'b', u8::from(*b)]),
            Value::Number(n) if n.is_f64() => {
                digest.update(b"f");
                digest.update(n.as_f64().unwrap_or_default().to_le_bytes());
            }
            Value::Number(n) => {
                let i = n
                    .as_i64()
                    .ok_or_else(|| format!("feature integer {n} does not fit in 64 bits"))?;
                digest.update(b"i");
                digest.update(i.to_le_bytes());
            }
            Value::String(s) => {
                digest.update(b"s");
                text(&mut digest, s);
            }
            other => {
                return Err(format!(
                    "expected an int, float, bool or string feature, got {other}"
                ));
            }
        }
    }
    Ok(digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vectors(text: &str) -> Vec<Value> {
        let file: Value = serde_json::from_str(text).unwrap();
        file["vectors"].as_array().unwrap().clone()
    }

    #[test]
    fn canonical_json_vectors() {
        let text = include_str!("../../../test/canonical_json_vectors.json");
        for vector in vectors(text) {
            let input: Value = serde_json::from_str(vector["input"].as_str().unwrap()).unwrap();
            assert_eq!(canonical_json(&input), vector["expected"].as_str().unwrap());
        }
    }

    #[test]
    fn features_hash_vectors() {
        let text = include_str!("../../../test/features_hash_vectors.json");
        for vector in vectors(text) {
            let features = vector["features"].as_object().unwrap();
            assert_eq!(
                features_hash(features).unwrap(),
                vector["hash"].as_str().unwrap(),
                "{features:?}"
            );
        }
    }
}
