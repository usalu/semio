//! 🌱️ Exact numeric comparison and text for Forms values.

use semio_framework_value::{DslValue, Number};
use std::cmp::Ordering;

pub(crate) fn number_text(value: &DslValue) -> Option<String> {
    match value {
        DslValue::Number(Number::UInt(number)) => Some(number.to_string()),
        DslValue::Number(Number::Int(number)) => Some(number.to_string()),
        DslValue::Number(Number::Float(number)) => Some(if number.fract() == 0.0 && number.abs() < 9.0e15 { format!("{}", *number as i64) } else { number.to_string() }),
        _ => None,
    }
}

fn integer_float_order(integer: i128, float: f64) -> Ordering {
    if float.is_nan() { return float.total_cmp(&0.0).reverse(); }
    if float <= i128::MIN as f64 { return Ordering::Greater; }
    if float >= -(i128::MIN as f64) { return Ordering::Less; }
    integer.cmp(&(float as i128)).then_with(|| if float.fract() > 0.0 { Ordering::Less } else if float.fract() < 0.0 { Ordering::Greater } else { Ordering::Equal })
}

pub(crate) fn number_order(left: Number, right: Number) -> Ordering {
    match (left, right) {
        (Number::Float(left), Number::Float(right)) => left.partial_cmp(&right).unwrap_or_else(|| left.total_cmp(&right)),
        (Number::UInt(left), Number::UInt(right)) => left.cmp(&right),
        (Number::Int(left), Number::Int(right)) => left.cmp(&right),
        (Number::UInt(left), Number::Int(right)) => i128::from(left).cmp(&i128::from(right)),
        (Number::Int(left), Number::UInt(right)) => i128::from(left).cmp(&i128::from(right)),
        (Number::UInt(left), Number::Float(right)) => integer_float_order(i128::from(left), right),
        (Number::Int(left), Number::Float(right)) => integer_float_order(i128::from(left), right),
        (Number::Float(left), Number::UInt(right)) => integer_float_order(i128::from(right), left).reverse(),
        (Number::Float(left), Number::Int(right)) => integer_float_order(i128::from(right), left).reverse(),
    }
}
