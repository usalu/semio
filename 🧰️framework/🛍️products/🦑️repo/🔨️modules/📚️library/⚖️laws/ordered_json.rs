//! 📘️ JSON value order and repeated-member behavior shared by repository source laws.

use std::{collections::HashMap, fmt};

use serde::{
    de::{MapAccess, SeqAccess, Visitor},
    Deserialize, Deserializer,
};

pub(super) enum Value {
    String(String),
    Unsigned(u64),
    Boolean(bool),
    Object(Vec<(String, Value)>),
    Array(Vec<Value>),
    Other,
}

impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Ordered;

        impl<'de> Visitor<'de> for Ordered {
            type Value = Value;
            fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                out.write_str("a JSON value")
            }
            fn visit_bool<E: serde::de::Error>(self, value: bool) -> Result<Value, E> {
                Ok(Value::Boolean(value))
            }
            fn visit_unit<E: serde::de::Error>(self) -> Result<Value, E> {
                Ok(Value::Other)
            }
            fn visit_i64<E: serde::de::Error>(self, _: i64) -> Result<Value, E> {
                Ok(Value::Other)
            }
            fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Value, E> {
                Ok(Value::Unsigned(value))
            }
            fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<Value, E> {
                let whole = (0.0..u64::MAX as f64).contains(&value) && value.fract() == 0.0;
                Ok(if whole { Value::Unsigned(value as u64) } else { Value::Other })
            }
            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Value, E> {
                Ok(Value::String(value.to_owned()))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut source: A) -> Result<Value, A::Error> {
                let mut values = Vec::new();
                while let Some(value) = source.next_element()? {
                    values.push(value);
                }
                Ok(Value::Array(values))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut source: A) -> Result<Value, A::Error> {
                let mut members = Vec::new();
                let mut indexes: HashMap<String, usize> = HashMap::new();
                while let Some((key, value)) = source.next_entry::<String, Value>()? {
                    if let Some(&index) = indexes.get(&key) {
                        members[index] = (key, value);
                    } else {
                        indexes.insert(key.clone(), members.len());
                        members.push((key, value));
                    }
                }
                members.sort_by_cached_key(|(key, _)| key.parse::<u32>().ok().filter(|index| index.to_string() == *key).unwrap_or(u32::MAX));
                Ok(Value::Object(members))
            }
        }

        deserializer.deserialize_any(Ordered)
    }
}
