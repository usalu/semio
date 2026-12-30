extern crate self as semio_framework_value;
extern crate self as semio_framework_pack_json;
pub const MAX_DEPTH: u32 = 128;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🎒️pack/🔤️json/🎯️float-writer/🦀️.rs"]
mod float_writer;
pub fn json_number_byte_len(number: Number) -> Option<usize> {
    use std::fmt::Write;
    let mut text = float_writer::ScalarText::new();
    match number {
        Number::UInt(value) => write!(&mut text, "{value}").ok()?,
        Number::Int(value) => write!(&mut text, "{value}").ok()?,
        Number::Float(value) if value.is_finite() => float_writer::write_float_to(value, &mut text).ok()?,
        _ => return None,
    }
    Some(text.length)
}
#[derive(Clone, Copy)] pub enum Number { UInt(u64), Int(i64), Float(f64) }
pub enum DslValue { Null, Bool(bool), Number(Number), String(String), Bytes(Vec<u8>), Array(Vec<DslValue>), Object(Vec<(String, DslValue)>) }
pub struct ValueError;
pub enum ValueRefusalKind { OwnershipLimit }
impl ValueError { pub fn literal(_: ValueRefusalKind, _: &'static str) -> Self { Self } }
#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🏛️host/🧩️structured/🔎️validation/🦀️.rs"]
mod validation;

fn validate(value: &DslValue, bytes: usize, depth: usize, items: usize, string: usize) -> bool {
    let mut validator = validation::StructuredValueValidator::new(bytes, depth, items, string);
    for _ in 0..10000 { match validator.step(value) { Ok(true) => return true, Ok(false) => {}, Err(_) => return false } }
    panic!("validator stalled")
}
fn main() {
    let value = DslValue::Object(vec![("k\n".into(), DslValue::Array(vec![DslValue::Null, DslValue::Bool(true), DslValue::String("é\"".into())]))]);
    for limit in 0..40 { println!("{} {}", limit, validate(&value, limit, 2, 5, 3)); }
    assert!(!validate(&value, 100, 1, 5, 3));
    assert!(!validate(&value, 100, 2, 4, 3));
    assert!(!validate(&value, 100, 2, 5, 2));
    assert!(!validate(&DslValue::Bytes(vec![]), 100, 4, 4, 4));
    assert!(!validate(&DslValue::Number(Number::Float(f64::NAN)), 100, 4, 4, 4));
    assert!(!validate(&DslValue::Object(vec![("same".into(), DslValue::Null), ("same".into(), DslValue::Bool(true))]), 100, 4, 4, 10));
    assert!(validate(&DslValue::Object(vec![("a".repeat(130), DslValue::Null), (format!("{}b", "a".repeat(129)), DslValue::Null)]), 400, 4, 4, 130));
    assert!(validate(&DslValue::String("x".repeat(200)), 202, 1, 1, 200));
    for (number, length) in [(0.0, 3), (-0.0, 4), (1.0, 3), (1.5, 3), (1e20, 5)] {
        assert!(validate(&DslValue::Number(Number::Float(number)), length, 1, 1, 1));
        assert!(!validate(&DslValue::Number(Number::Float(number)), length - 1, 1, 1, 1));
    }
    let nested = (0..128).fold(DslValue::Null, |value, _| DslValue::Array(vec![value]));
    assert!(validate(&nested, 300, 128, 129, 1));
    let too_deep = DslValue::Array(vec![nested]);
    assert!(!validate(&too_deep, 300, 129, 130, 1));
}
