//! 🔢️ Lossless mapping between a norm snapshot and the semio value graph.

use semio_framework_value::{DslValue, FromValue, Number, ToValue};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry, SemioValueSnapshot, STDIO_SEMIOVALUE_DOCUMENT_SCHEMA};

const MAX_DEPTH: usize = 64;

/// 📤️ The value graph of `from`.
pub fn export<S: ToValue>(from: &S) -> Result<SemioValueSnapshot, String> {
    Ok(SemioValueSnapshot { schema: STDIO_SEMIOVALUE_DOCUMENT_SCHEMA.into(), root: semio_value(&from.to_value(), "")?, nodes: Vec::new() })
}

/// 📥️ The snapshot a value graph states completely and exactly, or the named inputs that prevent it.
pub fn import<S: ToValue + FromValue>(snapshot: &SemioValueSnapshot) -> Result<S, String> {
    if !snapshot.nodes.is_empty() {
        return Err("referenced value nodes cannot be carried into a norm snapshot".into());
    }
    let input = dsl_value(&snapshot.root, "", 0)?;
    let output = S::from_value(input.clone()).map_err(|error| format!("norm input refused: {error}"))?;
    let mut changes = Vec::new();
    compare(&input, &output.to_value(), "", &mut changes);
    if changes.is_empty() {
        Ok(output)
    } else {
        Err(changes.join("; "))
    }
}

/// 🧭️ The JSON Pointer of member `key` below `path`.
pub fn pointer(path: &str, key: &str) -> String {
    format!("{path}/{}", key.replace('~', "~0").replace('/', "~1"))
}

/// 🍃️ The value graph node of one value, refusing non-finite numbers.
pub fn semio_value(value: &DslValue, path: &str) -> Result<SemioValue, String> {
    Ok(match value {
        DslValue::Null => SemioValue::Null,
        DslValue::Bool(value) => SemioValue::Bool { value: *value },
        DslValue::Number(Number::UInt(value)) => SemioValue::Int { lexeme: value.to_string() },
        DslValue::Number(Number::Int(value)) => SemioValue::Int { lexeme: value.to_string() },
        DslValue::Number(Number::Float(value)) if value.is_finite() => SemioValue::Float { lexeme: format!("{value:?}") },
        DslValue::Number(Number::Float(value)) => return Err(format!("non-finite number {value} at {path}")),
        DslValue::String(value) => SemioValue::Str { value: value.clone() },
        DslValue::Bytes(value) => SemioValue::Bytes { value: value.clone() },
        DslValue::Array(items) => SemioValue::List { items: items.iter().enumerate().map(|(index, item)| semio_value(item, &format!("{path}/{index}"))).collect::<Result<_, _>>()? },
        DslValue::Object(members) => SemioValue::Map { entries: members.iter().map(|(key, member)| Ok(SemioValueEntry { key: key.clone(), value: semio_value(member, &pointer(path, key))? })).collect::<Result<_, String>>()? },
    })
}

fn dsl_value(value: &SemioValue, path: &str, depth: usize) -> Result<DslValue, String> {
    if depth > MAX_DEPTH {
        return Err(format!("value nesting exceeds {MAX_DEPTH} at {path}"));
    }
    Ok(match value {
        SemioValue::Null => DslValue::Null,
        SemioValue::Bool { value } => DslValue::Bool(*value),
        SemioValue::Int { lexeme } => DslValue::Number(integer(lexeme).ok_or_else(|| format!("integer {lexeme:?} at {path} cannot be carried exactly"))?),
        SemioValue::Float { lexeme } => DslValue::Number(Number::Float(float(lexeme).ok_or_else(|| format!("number {lexeme:?} at {path} cannot be carried exactly"))?)),
        SemioValue::Str { value } => DslValue::String(value.clone()),
        SemioValue::Bytes { value } => DslValue::Bytes(value.clone()),
        SemioValue::List { items } => DslValue::Array(items.iter().enumerate().map(|(index, item)| dsl_value(item, &format!("{path}/{index}"), depth + 1)).collect::<Result<_, _>>()?),
        SemioValue::Map { entries } => {
            let mut seen = std::collections::BTreeSet::new();
            let mut members = Vec::with_capacity(entries.len());
            for entry in entries {
                let at = pointer(path, &entry.key);
                if !seen.insert(entry.key.as_str()) {
                    return Err(format!("input {at} is stated twice"));
                }
                members.push((entry.key.clone(), dsl_value(&entry.value, &at, depth + 1)?));
            }
            DslValue::Object(members)
        }
        SemioValue::Ref { .. } => return Err(format!("reference at {path} cannot be carried into a norm snapshot")),
    })
}

fn integer(lexeme: &str) -> Option<Number> {
    let number = if lexeme.starts_with('-') { Number::Int(lexeme.parse().ok()?) } else { Number::UInt(lexeme.parse().ok()?) };
    let printed = match number {
        Number::Int(value) => value.to_string(),
        Number::UInt(value) => value.to_string(),
        Number::Float(_) => return None,
    };
    (printed == lexeme).then_some(number)
}

fn float(lexeme: &str) -> Option<f64> {
    let value: f64 = lexeme.parse().ok().filter(|value: &f64| value.is_finite())?;
    (decimal(lexeme)? == decimal(&format!("{value:?}"))?).then_some(value)
}

fn decimal(text: &str) -> Option<(bool, String, i64)> {
    let (negative, text) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let (mantissa, exponent) = match text.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => (mantissa, exponent.parse::<i64>().ok()?),
        None => (text, 0),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if !whole.bytes().chain(fraction.bytes()).all(|byte| byte.is_ascii_digit()) || whole.len() + fraction.len() == 0 {
        return None;
    }
    let digits = format!("{whole}{fraction}");
    let digits = digits.trim_start_matches('0');
    let significant = digits.trim_end_matches('0');
    if significant.is_empty() {
        return Some((negative, String::new(), 0));
    }
    let exponent = exponent.checked_sub(i64::try_from(fraction.len()).ok()?)?.checked_add(i64::try_from(digits.len() - significant.len()).ok()?)?;
    Some((negative, significant.to_string(), exponent))
}

fn whole(number: Number) -> Option<i128> {
    match number {
        Number::UInt(value) => Some(value.into()),
        Number::Int(value) => Some(value.into()),
        Number::Float(value) => (value.fract() == 0.0 && value.abs() < 1.8446744073709552e19 && !(value == 0.0 && value.is_sign_negative())).then_some(value as i128),
    }
}

fn same_number(left: Number, right: Number) -> bool {
    match (left, right) {
        (Number::Float(left), Number::Float(right)) => left.to_bits() == right.to_bits(),
        _ => matches!((whole(left), whole(right)), (Some(left), Some(right)) if left == right),
    }
}

fn compare(input: &DslValue, output: &DslValue, path: &str, changes: &mut Vec<String>) {
    match (input, output) {
        (DslValue::Object(given), DslValue::Object(kept)) => {
            let given_by: std::collections::BTreeMap<&str, &DslValue> = given.iter().map(|(key, value)| (key.as_str(), value)).collect();
            let kept_by: std::collections::BTreeMap<&str, &DslValue> = kept.iter().map(|(key, value)| (key.as_str(), value)).collect();
            for (key, value) in &kept_by {
                match given_by.get(key) {
                    Some(source) => compare(source, value, &pointer(path, key), changes),
                    None if matches!(value, DslValue::Null) => {}
                    None => changes.push(format!("missing input {}", pointer(path, key))),
                }
            }
            for (key, value) in &given_by {
                if !kept_by.contains_key(key) && !matches!(value, DslValue::Null) {
                    changes.push(format!("unknown input {}", pointer(path, key)));
                }
            }
        }
        (DslValue::Array(given), DslValue::Array(kept)) if given.len() == kept.len() => {
            for (index, (source, value)) in given.iter().zip(kept).enumerate() {
                compare(source, value, &format!("{path}/{index}"), changes);
            }
        }
        (DslValue::Number(given), DslValue::Number(kept)) if same_number(*given, *kept) => {}
        (given, kept) if given == kept && !matches!(given, DslValue::Number(_)) => {}
        _ => changes.push(format!("input {path} would change")),
    }
}
