//! 🧱️ Declaration vocabulary of the core operators: channels, operator records and tagged value dictionaries.

use flow_extension_sdk::authoring::atom_of;
use neural_engine::{Atom, ChannelSpec, ColdDictionaryBuilder, Dictionary, EvalError, Operator, OperatorImpl, OperatorInfo, Registry, Value};

/// 🔌️ Declares a channel by code, abbreviation, name, full name and the value schemas it carries.
pub(crate) fn port([code, abbreviation, name, full_name]: [&str; 4], value_types: &[&str]) -> ChannelSpec {
    ChannelSpec::named(code, abbreviation, name, full_name).with_value_types(value_types)
}

/// 📇️ Registers one operator from its id, name, abbreviation, icon, palette group and summary.
pub(crate) fn declare(registry: &mut Registry, [id, name, abbreviation, icon, group, summary]: [&str; 6], inputs: Vec<ChannelSpec>, outputs: Vec<ChannelSpec>, operation: impl Operator + 'static) {
    let mut produces: Vec<String> = outputs.iter().flat_map(|channel| channel.value_types.iter().cloned()).collect();
    produces.sort();
    produces.dedup();
    let info = OperatorInfo { id: id.into(), extension: "primitive".into(), name: name.into(), abbreviation: abbreviation.into(), icon: format!("emoji:{icon}"), summary: summary.into(), inputs, outputs, group: vec![group.into()], ..Default::default() };
    registry.register_operator(info, vec![OperatorImpl { schemas: vec![], operator: Box::new(operation) }], &produces.iter().map(String::as_str).collect::<Vec<_>>());
}

/// 🏷️ Builds a dictionary of one value schema from its fields.
pub(crate) fn tagged<const N: usize>(schema: &str, fields: [(&str, Atom); N]) -> Value {
    let mut dictionary = ColdDictionaryBuilder::from_dictionary(Dictionary::with_schema(schema));
    for (key, atom) in fields { dictionary.insert(key.to_string(), Value::Atom(atom)); }
    Value::Dictionary(dictionary.finish())
}

/// 🔢️ Builds a finite number literal for a channel default.
pub(crate) fn number_default(value: f64) -> Value {
    tagged("number", [("value", Atom::Decimal(value))])
}

/// 🔤️ Builds a text literal for a channel default.
pub(crate) fn text_default(value: &str) -> Value {
    tagged("text", [("value", Atom::String(value.into()))])
}

/// 📥️ Borrows a present, non-null input.
pub(crate) fn present<'a>(input: &'a Dictionary, key: &str) -> Result<&'a Value, EvalError> {
    input.get(key).filter(|value| !value.is_null()).ok_or_else(|| EvalError::MissingInput(key.into()))
}

/// 🧷️ Borrows the text of a value of exactly one schema, written tagged or as a bare text.
pub(crate) fn schema_text<'a>(input: &'a Dictionary, key: &str, schema: &str) -> Result<&'a str, EvalError> {
    let value = present(input, key)?;
    let matches = value.as_dictionary().is_none_or(|dictionary| dictionary.schema() == Some(schema));
    atom_of(value).filter(|_| matches).and_then(Atom::as_str).ok_or_else(|| invalid(format!("{key} expects a {schema}")))
}

/// 🚫️ Refuses an input with a readable reason.
pub(crate) fn invalid(reason: impl Into<String>) -> EvalError {
    EvalError::InvalidInput(reason.into())
}
