//! 🩻️ JSON request values with unambiguous object members.

use serde::de::{self, DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{map::Entry, Map, Number, Value};
use std::{cell::Cell, fmt};

pub(super) enum DecodeError {
    Syntax,
    TrailingData,
    DuplicateMember,
}

pub(super) fn decode(payload: &[u8]) -> Result<Value, DecodeError> {
    let duplicate = Cell::new(false);
    let mut parser = serde_json::Deserializer::from_slice(payload);
    let document = RequestValue(&duplicate).deserialize(&mut parser).map_err(|_| {
        if duplicate.get() { DecodeError::DuplicateMember } else { DecodeError::Syntax }
    })?;
    parser.end().map_err(|_| DecodeError::TrailingData)?;
    Ok(document)
}

#[derive(Clone, Copy)]
struct RequestValue<'a>(&'a Cell<bool>);

impl<'de> DeserializeSeed<'de> for RequestValue<'_> {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for RequestValue<'_> {
    type Value = Value;

    fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("a JSON value")
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Value, E> { Ok(value.into()) }
    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Value, E> { Ok(value.into()) }
    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Value, E> { Ok(value.into()) }
    fn visit_str<E: de::Error>(self, value: &str) -> Result<Value, E> { Ok(value.into()) }
    fn visit_string<E: de::Error>(self, value: String) -> Result<Value, E> { Ok(value.into()) }
    fn visit_unit<E: de::Error>(self) -> Result<Value, E> { Ok(Value::Null) }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Value, E> {
        Number::from_f64(value).map(Value::Number).ok_or_else(|| E::custom("invalid JSON number"))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<Value, A::Error> {
        let mut values = Vec::new();
        while let Some(value) = sequence.next_element_seed(self)? {
            values.push(value);
        }
        Ok(Value::Array(values))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut members = Map::new();
        while let Some(name) = map.next_key::<String>()? {
            let Entry::Vacant(entry) = members.entry(name) else {
                self.0.set(true);
                return Err(de::Error::custom("duplicate request member"));
            };
            entry.insert(map.next_value_seed(self)?);
        }
        Ok(Value::Object(members))
    }
}
