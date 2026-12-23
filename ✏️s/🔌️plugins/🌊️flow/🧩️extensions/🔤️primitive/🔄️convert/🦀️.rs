//! 🔄️ Conversions between value schemas with explicit rules: what has no single meaning is refused.

use super::declaration::{declare, invalid, number_default, port, present, tagged};
use flow_extension_sdk::authoring::{atom_of, boolean, number, outputs, read_text, text};
use neural_engine::{Atom, Dictionary, EvalError, Registry, Value};

const EXACT: f64 = 9_007_199_254_740_992.0;

fn schema_of(value: &Value) -> &str {
    match value {
        Value::Dictionary(dictionary) => match (dictionary.schema(), atom_of(value)) {
            (Some("number"), Some(Atom::Integer(_))) => "integer",
            (Some(schema), _) => schema,
            (None, _) => "dictionary",
        },
        Value::Atom(Atom::Null) => "empty",
        Value::Atom(Atom::Boolean(_)) => "boolean",
        Value::Atom(Atom::Integer(_)) => "integer",
        Value::Atom(Atom::Decimal(_)) => "number",
        Value::Atom(Atom::String(_)) => "text",
    }
}

fn scalar<'a>(input: &'a Dictionary, target: &str) -> Result<&'a Atom, EvalError> {
    let value = present(input, "value")?;
    let schema = schema_of(value);
    atom_of(value).filter(|_| matches!(schema, "number" | "integer" | "text" | "boolean")).ok_or_else(|| invalid(format!("cannot convert {schema} to {target}")))
}

/// 🔢️ Writes a number the way JSON and JavaScript do: shortest digits that read back exactly.
pub(crate) fn number_text(value: f64) -> String {
    if value == 0.0 { return "0".into(); }
    if value.abs() < 1e21 && value.abs() >= 1e-6 { return format!("{value}"); }
    let written = format!("{value:e}");
    if written.contains("e-") { written } else { written.replace('e', "e+") }
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn parse_number(raw: &str) -> Result<f64, EvalError> {
    let written = raw.trim();
    let unsigned = written.strip_prefix(['+', '-']).unwrap_or(written);
    let (mantissa, exponent) = unsigned.split_once(['e', 'E']).map_or((unsigned, None), |(mantissa, exponent)| (mantissa, Some(exponent)));
    let (whole, fraction) = mantissa.split_once('.').map_or((mantissa, None), |(whole, fraction)| (whole, Some(fraction)));
    let valid = digits(whole) && fraction.is_none_or(digits) && exponent.is_none_or(|exponent| digits(exponent.strip_prefix(['+', '-']).unwrap_or(exponent)));
    written.parse::<f64>().ok().filter(|number| valid && number.is_finite()).ok_or_else(|| invalid(format!("\"{raw}\" is not a number")))
}

fn to_number(atom: &Atom) -> Result<f64, EvalError> {
    match atom {
        Atom::String(written) => parse_number(written),
        _ => atom.as_f64().filter(|number| number.is_finite()).ok_or_else(|| invalid("value expects a finite number")),
    }
}

fn to_integer(atom: &Atom, rounding: &str) -> Result<i64, EvalError> {
    let round: fn(f64) -> f64 = match rounding {
        "refuse" | "truncate" => f64::trunc,
        "floor" => f64::floor,
        "ceil" => f64::ceil,
        "round" => f64::round,
        _ => return Err(invalid("rounding expects refuse, floor, ceil, round or truncate")),
    };
    if let Atom::Integer(integer) = atom { return Ok(*integer); }
    if let Some(integer) = atom.as_str().and_then(|written| written.trim().parse::<i64>().ok()) { return Ok(integer); }
    let number = to_number(atom)?;
    let whole = round(number);
    if rounding == "refuse" && whole != number { return Err(invalid(format!("{} is not a whole number", number_text(number)))); }
    if whole.abs() > EXACT { return Err(invalid("the whole number is too large to be exact")); }
    Ok(whole as i64)
}

fn to_boolean(atom: &Atom) -> Result<bool, EvalError> {
    let refusal = || invalid("only true, false, 0 and 1 convert to a boolean");
    match atom {
        Atom::Boolean(value) => Ok(*value),
        Atom::String(written) => match written.trim().to_ascii_lowercase().as_str() {
            "true" => Ok(true),
            "false" => Ok(false),
            _ => Err(refusal()),
        },
        Atom::Integer(0) => Ok(false),
        Atom::Integer(1) => Ok(true),
        Atom::Decimal(value) if *value == 0.0 => Ok(false),
        Atom::Decimal(value) if *value == 1.0 => Ok(true),
        _ => Err(refusal()),
    }
}

fn to_text(input: &Dictionary) -> Result<String, EvalError> {
    let value = present(input, "value")?;
    let schema = schema_of(value);
    match (schema, atom_of(value)) {
        ("color", _) => super::color::hex_of(input, "value"),
        ("quantity", _) => super::units::quantity_text(input, "value", number_text),
        ("number" | "integer" | "text" | "boolean" | "date" | "dateTime" | "duration", Some(atom)) => Ok(match atom {
            Atom::String(written) => written.clone(),
            Atom::Boolean(value) => value.to_string(),
            Atom::Integer(value) => value.to_string(),
            Atom::Decimal(value) if value.is_finite() => number_text(*value),
            _ => return Err(invalid("value expects a finite number")),
        }),
        _ => Err(invalid(format!("cannot convert {schema} to text"))),
    }
}

flow_extension_sdk::immediate_operator!(
    /// 🔁️ Reads a number from a number, boolean or plain decimal text.
    ToNumber, |input| { let value = number(to_number(scalar(input, "number")?)?)?; Ok(outputs([("number", value)])) }
);

flow_extension_sdk::immediate_operator!(
    /// 🎯️ Reads a whole number, rounding only when asked to.
    ToInteger, |input| {
        let value = to_integer(scalar(input, "integer")?, read_text(input, "rounding")?)?;
        Ok(outputs([("integer", tagged("number", [("value", Atom::Integer(value))]))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🔘️ Reads a boolean from true, false, 0 or 1.
    ToBoolean, |input| { let value = boolean(to_boolean(scalar(input, "boolean")?)?); Ok(outputs([("boolean", value)])) }
);

flow_extension_sdk::immediate_operator!(
    /// 🔤️ Writes a value as text.
    ToText, |input| { let value = text(to_text(input)?); Ok(outputs([("text", value)])) }
);

flow_extension_sdk::immediate_operator!(
    /// 🏷️ Names the schema of a value.
    TypeOf, |input| {
        let name = text(schema_of(input.get("input").ok_or_else(|| EvalError::MissingInput("input".into()))?));
        Ok(outputs([("type", name)]))
    }
);

/// 📦️ Registers the conversion operators.
pub(crate) fn register(registry: &mut Registry) {
    let value = |types: &[&str]| port(["V", "Val", "value", "Value"], types).with_default(number_default(0.0));
    let scalars: &[&str] = &["number", "text", "boolean"];
    let rounding = port(["R", "Rnd", "rounding", "Rounding"], &["text"]).with_default(super::declaration::text_default("refuse"));
    declare(registry, ["primitive.toNumber", "To Number", "ToN", "🔁️", "Convert", "Reads a number from a value"], vec![value(scalars)], vec![port(["N", "Num", "number", "Number"], &["number"])], ToNumber);
    declare(registry, ["primitive.toInteger", "To Integer", "ToI", "🎯️", "Convert", "Reads a whole number from a value"], vec![value(scalars), rounding], vec![port(["I", "Int", "integer", "Integer"], &["number"])], ToInteger);
    declare(registry, ["primitive.toBoolean", "To Boolean", "ToB", "🔘️", "Convert", "Reads true or false from a value"], vec![value(scalars)], vec![port(["B", "Boo", "boolean", "Boolean"], &["boolean"])], ToBoolean);
    declare(registry, ["primitive.toText", "To Text", "ToT", "🔤️", "Convert", "Writes a value as text"], vec![value(&["number", "text", "boolean", "color", "date", "dateTime", "duration", "quantity"])], vec![port(["T", "Txt", "text", "Text"], &["text"])], ToText);
    declare(registry, ["primitive.typeOf", "Type Of", "Type", "🏷️", "Convert", "Names the type of a value"], vec![port(["IN", "In", "input", "Input"], &[]).with_default(tagged("empty", []))], vec![port(["TY", "Type", "type", "Type name"], &["text"])], TypeOf);
}
