//! ✍️ Authoring vocabulary of extension operators: one macro for operators that finish in one call, and the checked readers and builders of the shared value schemas.
//! @see ./🧪️tests/🧫️fixtures/🔣️.json

use neural_engine::{Atom, ColdDictionaryBuilder, Dictionary, EvalError, Value};

#[doc(hidden)]
pub mod support {
    pub use neural_engine::{admit_direct, direct_route_bytes, Dictionary, EvalError, Operator, OperatorPlanAdmission};
    pub use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, ValueError};
}

/// ⚡️ Declares an operator whose evaluation is one short call, admitted as an announced, cancellable job so none answers inside the turn that asked; an operator whose work grows with its input beyond a few milliseconds implements `Operator` with a stepped job instead.
#[macro_export]
macro_rules! immediate_operator {
    ($(#[$meta:meta])* $name:ident, |$input:ident| $body:expr) => {
        $(#[$meta])*
        pub struct $name;
        impl $crate::authoring::support::Operator for $name {
            fn evaluate(&self, $input: &$crate::authoring::support::Dictionary) -> Result<$crate::authoring::support::Dictionary, $crate::authoring::support::EvalError> {
                $body
            }
            fn step_plan(&self, input: $crate::authoring::support::Dictionary, grant: $crate::authoring::support::RetainedCloneGrant) -> Result<($crate::authoring::support::OperatorPlanAdmission, $crate::authoring::support::RetainedCloneProgress), ($crate::authoring::support::EvalError, $crate::authoring::support::Dictionary)> {
                $crate::authoring::support::admit_direct(Box::new($name), input, grant)
            }
            fn next_plan_copy_byte_demand(&self, _: &$crate::authoring::support::Dictionary) -> Result<usize, $crate::authoring::support::ValueError> { Ok(0) }
            fn next_plan_capacity_byte_demand(&self, _: &$crate::authoring::support::Dictionary, _: usize) -> Result<usize, $crate::authoring::support::ValueError> { Ok($crate::authoring::support::direct_route_bytes(size_of::<Self>())) }
            fn next_plan_release_byte_demand(&self, _: &$crate::authoring::support::Dictionary) -> Result<usize, $crate::authoring::support::ValueError> { Ok(0) }
            fn next_plan_depth_demand(&self, _: &$crate::authoring::support::Dictionary) -> Result<usize, $crate::authoring::support::ValueError> { Ok(1) }
        }
    };
}

fn scalar<'a>(input: &'a Dictionary, key: &str, expected: &str) -> Result<&'a Atom, EvalError> {
    let value = input.get(key).filter(|value| !value.is_null()).ok_or_else(|| EvalError::MissingInput(key.into()))?;
    atom_of(value).ok_or_else(|| EvalError::InvalidInput(format!("{key} expects {expected}")))
}

/// ⚛️ Borrows the atom of a scalar value, written bare or as `{"$schema": …, "value": …}`.
pub fn atom_of(value: &Value) -> Option<&Atom> {
    match value {
        Value::Atom(atom) => Some(atom),
        Value::Dictionary(dictionary) => dictionary.get("value").and_then(Value::as_atom),
    }
}

/// 🔢️ Reads a finite number.
pub fn read_number(input: &Dictionary, key: &str) -> Result<f64, EvalError> {
    scalar(input, key, "a number")?.as_f64().filter(|number| number.is_finite()).ok_or_else(|| EvalError::InvalidInput(format!("{key} expects a finite number")))
}

/// 🔟️ Reads a whole number that a decimal represents exactly.
pub fn read_integer(input: &Dictionary, key: &str) -> Result<i64, EvalError> {
    if let Atom::Integer(integer) = scalar(input, key, "a whole number")? { return Ok(*integer); }
    let number = read_number(input, key)?;
    if number.fract() == 0.0 && number.abs() <= 9_007_199_254_740_992.0 { Ok(number as i64) } else { Err(EvalError::InvalidInput(format!("{key} expects a whole number"))) }
}

/// 🔤️ Reads a text.
pub fn read_text<'a>(input: &'a Dictionary, key: &str) -> Result<&'a str, EvalError> {
    scalar(input, key, "a text")?.as_str().ok_or_else(|| EvalError::InvalidInput(format!("{key} expects a text")))
}

/// ☑️ Reads a boolean.
pub fn read_boolean(input: &Dictionary, key: &str) -> Result<bool, EvalError> {
    scalar(input, key, "a boolean")?.as_bool().ok_or_else(|| EvalError::InvalidInput(format!("{key} expects a boolean")))
}

/// 📃️ Reads the items of a list in index order.
pub fn read_items<'a>(input: &'a Dictionary, key: &str) -> Result<Vec<&'a Value>, EvalError> {
    let value = input.get(key).filter(|value| !value.is_null()).ok_or_else(|| EvalError::MissingInput(key.into()))?;
    let list = value.as_dictionary().filter(|dictionary| dictionary.schema() == Some("list")).ok_or_else(|| EvalError::InvalidInput(format!("{key} expects a list")))?;
    let mut items: Vec<(usize, &Value)> = list.iter().filter_map(|(key, value)| Some((key.parse().ok()?, value))).collect();
    items.sort_unstable_by_key(|(index, _)| *index);
    Ok(items.into_iter().map(|(_, value)| value).collect())
}

fn scalar_dictionary(schema: &str, atom: Atom) -> Value {
    Value::Dictionary(Dictionary::with_schema(schema).insert("value", Value::Atom(atom)))
}

/// 🔢️ Builds a number and refuses infinities and undefined results instead of passing them on.
pub fn number(value: f64) -> Result<Value, EvalError> {
    if value.is_finite() { Ok(scalar_dictionary("number", Atom::Decimal(value))) } else { Err(EvalError::InvalidInput("the result is not a finite number".into())) }
}

/// 🔤️ Builds a text.
pub fn text(value: impl Into<String>) -> Value {
    scalar_dictionary("text", Atom::String(value.into()))
}

/// ☑️ Builds a boolean.
pub fn boolean(value: bool) -> Value {
    scalar_dictionary("boolean", Atom::Boolean(value))
}

/// 📃️ Builds a list with the keys `0`, `1`, …
pub fn list(items: impl IntoIterator<Item = Value>) -> Value {
    let mut list = ColdDictionaryBuilder::from_dictionary(Dictionary::with_schema("list"));
    for (index, item) in items.into_iter().enumerate() { list.insert(index.to_string(), item); }
    Value::Dictionary(list.finish())
}

/// 📤️ Builds the output dictionary of an operator from its channels.
pub fn outputs<const N: usize>(channels: [(&str, Value); N]) -> Dictionary {
    let mut output = ColdDictionaryBuilder::new();
    for (name, value) in channels { output.insert(name.to_string(), value); }
    output.finish()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
