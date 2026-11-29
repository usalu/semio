//! 🔬️ Replace each authored binary64 scalar in a typed snapshot fixture.
use semio_framework_value::{DslValue, FromValue, Number, ToValue};

/// 🧬️ Preserve integer, enum and relationship values while replacing the exact binary64 words.
pub fn with_binary64_word<T: ToValue + FromValue>(fixture: &T, bits: u64) -> T {
    fn replace(value: &mut DslValue, word: f64) {
        match value {
            DslValue::Number(Number::Float(number)) => *number = word,
            DslValue::Array(rows) => rows.iter_mut().for_each(|row| replace(row, word)),
            DslValue::Object(fields) => fields.iter_mut().for_each(|(_, field)| replace(field, word)),
            _ => {}
        }
    }
    let mut value = fixture.to_value();
    replace(&mut value, f64::from_bits(bits));
    T::from_value(value).unwrap()
}
