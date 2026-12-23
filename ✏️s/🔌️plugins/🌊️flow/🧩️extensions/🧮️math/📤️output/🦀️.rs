//! 📤️ Typed outputs of the retained kernels and the checked readers of the structured Math values.

use flow_extension_sdk::authoring::atom_of;
use neural_engine::{Dictionary, EvalError, Value, SCHEMA_KEY};
use semio_framework_value::{DslValue, Number};

/// 🚫️ Refusal of a result that is infinite or undefined.
pub(super) fn finite(value: f64) -> Result<f64, EvalError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(EvalError::InvalidInput("the result is not a finite number".into()))
    }
}

fn typed<const N: usize>(schema: &str, fields: [(&str, f64); N]) -> Result<DslValue, EvalError> {
    let mut entries = vec![(SCHEMA_KEY.to_owned(), DslValue::String(schema.to_owned()))];
    for (key, value) in fields {
        entries.push((key.to_owned(), DslValue::Number(Number::Float(finite(value)?))));
    }
    Ok(DslValue::Object(entries))
}

/// 🔢️ A typed number.
pub(super) fn number(value: f64) -> Result<DslValue, EvalError> {
    typed("number", [("value", value)])
}

/// 🧭️ A typed point or vector.
pub(super) fn coordinates(schema: &str, [x, y, z]: [f64; 3]) -> Result<DslValue, EvalError> {
    typed(schema, [("x", x), ("y", y), ("z", z)])
}

/// ↔️ A typed domain.
pub(super) fn domain(from: f64, to: f64) -> Result<DslValue, EvalError> {
    typed("domain", [("from", from), ("to", to)])
}

/// 📃️ A typed list with the keys `0`, `1`, …
pub(super) fn list(items: impl IntoIterator<Item = Result<DslValue, EvalError>>) -> Result<DslValue, EvalError> {
    let mut entries = vec![(SCHEMA_KEY.to_owned(), DslValue::String("list".to_owned()))];
    for (index, item) in items.into_iter().enumerate() {
        entries.push((index.to_string(), item?));
    }
    Ok(DslValue::Object(entries))
}

/// 📤️ The output object of an operator from its channels.
pub(super) fn channels<const N: usize>(channels: [(&str, DslValue); N]) -> DslValue {
    DslValue::Object(channels.into_iter().map(|(name, value)| (name.to_owned(), value)).collect())
}

fn structure<'a>(input: &'a Dictionary, key: &str, expected: &str) -> Result<&'a Dictionary, EvalError> {
    let value = input.get(key).filter(|value| !value.is_null()).ok_or_else(|| EvalError::MissingInput(key.into()))?;
    value.as_dictionary().ok_or_else(|| EvalError::InvalidInput(format!("{key} expects {expected}")))
}

fn field(dictionary: &Dictionary, field: &str, key: &str, expected: &str) -> Result<f64, EvalError> {
    dictionary.get(field).and_then(atom_of).and_then(neural_engine::Atom::as_f64).filter(|number| number.is_finite()).ok_or_else(|| EvalError::InvalidInput(format!("{key} expects {expected}")))
}

/// 🧭️ Reads a point or vector with its schema.
pub(super) fn read_coordinates<'a>(input: &'a Dictionary, key: &str) -> Result<(&'a str, [f64; 3]), EvalError> {
    const EXPECTED: &str = "a point or vector";
    let dictionary = structure(input, key, EXPECTED)?;
    let value = [field(dictionary, "x", key, EXPECTED)?, field(dictionary, "y", key, EXPECTED)?, field(dictionary, "z", key, EXPECTED)?];
    Ok((dictionary.schema().filter(|schema| *schema == "point").unwrap_or("vector"), value))
}

/// ↔️ Reads the two bounds of a domain.
pub(super) fn read_domain(input: &Dictionary, key: &str) -> Result<(f64, f64), EvalError> {
    const EXPECTED: &str = "a domain";
    let dictionary = structure(input, key, EXPECTED)?;
    Ok((field(dictionary, "from", key, EXPECTED)?, field(dictionary, "to", key, EXPECTED)?))
}

/// 📃️ Borrows a list dictionary.
pub(super) fn read_list<'a>(input: &'a Dictionary, key: &str) -> Result<&'a Dictionary, EvalError> {
    let value = input.get(key).filter(|value| !value.is_null()).ok_or_else(|| EvalError::MissingInput(key.into()))?;
    value.as_dictionary().filter(|list| list.schema() == Some("list")).ok_or_else(|| EvalError::InvalidInput(format!("{key} expects a list")))
}

/// 🔢️ Reads one number of a list item.
pub(super) fn item_number(value: &Value, index: &str) -> Result<f64, EvalError> {
    atom_of(value).and_then(neural_engine::Atom::as_f64).filter(|number| number.is_finite()).ok_or_else(|| EvalError::InvalidInput(format!("list item {index} is not a finite number")))
}
