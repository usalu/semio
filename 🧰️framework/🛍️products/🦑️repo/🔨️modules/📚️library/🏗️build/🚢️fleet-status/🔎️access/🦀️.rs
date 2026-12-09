//! 🔎️ Read access to ordered JSON that mirrors property access in JavaScript: a missing key reads as `undefined`, a wrong type as its neutral value.

use semio_framework_io_ordered_json::Json;

static NULL: Json = Json::Null;

/// 🔎️ `value.key`, `value[index]` and the coercions the aggregation needs.
pub trait Q {
    fn at(&self, key: &str) -> &Json;
    fn has(&self, key: &str) -> bool;
    fn num(&self) -> f64;
    fn text(&self) -> &str;
    fn list(&self) -> &[Json];
    fn flag(&self) -> bool;
    fn is_number(&self) -> bool;
    fn is_defined(&self, key: &str) -> bool;
    fn show(&self) -> String;
    fn show_or(&self, fallback: &str) -> String;
}

impl Q for Json {
    fn at(&self, key: &str) -> &Json { self.get(key).unwrap_or(&NULL) }
    fn has(&self, key: &str) -> bool { self.get(key).is_some_and(|value| !value.is_null()) }
    fn is_defined(&self, key: &str) -> bool { self.get(key).is_some() }
    fn num(&self) -> f64 { self.as_f64().unwrap_or(0.0) }
    fn text(&self) -> &str { self.as_str().unwrap_or("") }
    fn list(&self) -> &[Json] { self.as_array() }
    fn flag(&self) -> bool { self.as_bool().unwrap_or(false) }
    fn is_number(&self) -> bool { self.as_f64().is_some() }
    fn show(&self) -> String { self.display().unwrap_or_default() }
    fn show_or(&self, fallback: &str) -> String { if self.is_null() { fallback.to_owned() } else { self.show() } }
}

/// 🔢️ A JavaScript number as JSON: integral values are written as integers.
pub fn n(value: f64) -> Json {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9e15 { Json::Int(value as i64) } else { Json::Float(value) }
}

/// 🔢️ `Math.round`.
pub fn round(value: f64) -> f64 { (value + 0.5).floor() }

/// 🧱️ An object literal that keeps the written order.
#[macro_export]
macro_rules! obj {
    ($($key:expr => $value:expr),* $(,)?) => { semio_framework_io_ordered_json::Json::Obj(vec![$(($key.to_string(), semio_framework_io_ordered_json::Json::from($value))),*]) };
}

/// 🔤️ Orders strings by code point.
pub fn compare(left: &str, right: &str) -> std::cmp::Ordering { left.cmp(right) }
