//! 🌉️ DSL value bridge: the conversions between JSON values and domain-neutral DSL values. See [`super`].

use super::*;

pub fn from_dsl_value(value: &DslValue) -> Value {
    match value {
        DslValue::Null => Value::Null,
        DslValue::Bool(b) => Value::Bool(*b),
        DslValue::Number(number) => Value::Number(dsl_number(number)),
        DslValue::String(s) => Value::String(s.clone()),
        DslValue::Bytes(bytes) => Value::String(semio_framework_value::bytes::encode_base64(bytes.as_slice())),
        DslValue::Array(items) => Value::Array(items.iter().map(from_dsl_value).collect()),
        DslValue::Object(entries) => Value::Object(entries.iter().map(|(key, value)| (key.clone(), from_dsl_value(value))).collect()),
    }
}

fn dsl_number(number: &semio_framework_value::Number) -> Number {
    match number {
        semio_framework_value::Number::UInt(value) => Number::UInt(*value),
        semio_framework_value::Number::Int(value) => Number::Int(*value),
        semio_framework_value::Number::Float(value) => Number::Float(*value),
    }
}

/// 📥️ Converts an owned DSL value by transferring its strings and object keys.
impl From<DslValue> for Value {
    fn from(value: DslValue) -> Self {
        match value {
            DslValue::Null => Self::Null,
            DslValue::Bool(value) => Self::Bool(value),
            DslValue::Number(number) => Self::Number(dsl_number(&number)),
            DslValue::String(text) => Self::String(text),
            DslValue::Bytes(bytes) => Self::String(semio_framework_value::bytes::encode_base64(bytes.as_slice())),
            DslValue::Array(items) => Self::Array(items.into_iter().map(Self::from).collect()),
            DslValue::Object(entries) => Self::Object(into_owned_object(entries)),
        }
    }
}

fn into_owned_object(mut entries: Vec<(String, DslValue)>) -> Object {
    if entries.len() <= 16 {
        return entries.into_iter().map(|(key, value)| (key, Value::from(value))).collect();
    }
    let mut last_by_first = vec![None; entries.len()];
    let mut first_by_key = std::collections::HashMap::with_capacity(entries.len());
    for (ordinal, (key, _)) in entries.iter().enumerate() {
        let first = *first_by_key.entry(key.as_str()).or_insert(ordinal);
        last_by_first[first] = Some(ordinal);
    }
    drop(first_by_key);
    for (first, last) in last_by_first.iter().enumerate() {
        if let Some(last) = *last {
            if first != last {
                let (earlier, later) = entries.split_at_mut(last);
                std::mem::swap(&mut earlier[first].1, &mut later[0].1);
            }
        }
    }
    Object(entries.into_iter().zip(last_by_first).filter_map(|((key, value), selected)| {
        selected.map(|_| (key, Value::from(value)))
    }).collect())
}

pub fn to_dsl_value(value: &Value) -> DslValue {
    match value {
        Value::Null => DslValue::Null,
        Value::Bool(b) => DslValue::Bool(*b),
        Value::Number(n) => DslValue::Number(match n {
            Number::UInt(value) => semio_framework_value::Number::UInt(*value),
            Number::Int(value) => semio_framework_value::Number::Int(*value),
            Number::Float(value) => semio_framework_value::Number::Float(*value),
        }),
        Value::String(s) => DslValue::String(s.clone()),
        Value::Array(items) => DslValue::Array(items.iter().map(to_dsl_value).collect()),
        Value::Object(entries) => DslValue::object(entries.iter().map(|(key, value)| (key.to_string(), to_dsl_value(value)))),
    }
}

impl ToValue for Value {
    fn to_value(&self) -> DslValue {
        to_dsl_value(self)
    }
}

impl FromValue for Value {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        Ok(Self::from(value))
    }
}

impl ToValue for Object {
    fn to_value(&self) -> DslValue {
        DslValue::object(self.iter().map(|(key, value)| (key.to_string(), value.to_value())))
    }
}
