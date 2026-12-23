//! 📏️ Quantities: a number with a unit, converted only between units of one kind.
//! @see https://www.nist.gov/pml/special-publication-811

use super::declaration::{declare, invalid, number_default, port, tagged, text_default};
use flow_extension_sdk::authoring::{number, outputs, read_number, read_text, text};
use neural_engine::{Atom, Dictionary, EvalError, Registry, Value};
use std::f64::consts::PI;

/// 📐️ One unit: its symbol, its kind, its size in the base unit of the kind and its zero offset.
struct Unit(&'static str, &'static str, f64, f64);

const UNITS: &[Unit] = &[
    Unit("mm", "length", 0.001, 0.0), Unit("cm", "length", 0.01, 0.0), Unit("dm", "length", 0.1, 0.0), Unit("m", "length", 1.0, 0.0), Unit("km", "length", 1000.0, 0.0),
    Unit("in", "length", 0.0254, 0.0), Unit("ft", "length", 0.3048, 0.0), Unit("yd", "length", 0.9144, 0.0), Unit("mi", "length", 1609.344, 0.0),
    Unit("mm2", "area", 1e-6, 0.0), Unit("cm2", "area", 1e-4, 0.0), Unit("dm2", "area", 1e-2, 0.0), Unit("m2", "area", 1.0, 0.0), Unit("ha", "area", 1e4, 0.0), Unit("km2", "area", 1e6, 0.0),
    Unit("in2", "area", 0.000_645_16, 0.0), Unit("ft2", "area", 0.092_903_04, 0.0), Unit("acre", "area", 4_046.856_422_4, 0.0),
    Unit("mm3", "volume", 1e-9, 0.0), Unit("cm3", "volume", 1e-6, 0.0), Unit("ml", "volume", 1e-6, 0.0), Unit("dm3", "volume", 1e-3, 0.0), Unit("l", "volume", 1e-3, 0.0), Unit("m3", "volume", 1.0, 0.0),
    Unit("in3", "volume", 0.000_016_387_064, 0.0), Unit("ft3", "volume", 0.028_316_846_592, 0.0),
    Unit("rad", "angle", 1.0, 0.0), Unit("deg", "angle", PI / 180.0, 0.0), Unit("grad", "angle", PI / 200.0, 0.0), Unit("turn", "angle", 2.0 * PI, 0.0),
    Unit("mg", "mass", 1e-6, 0.0), Unit("g", "mass", 1e-3, 0.0), Unit("kg", "mass", 1.0, 0.0), Unit("t", "mass", 1000.0, 0.0), Unit("lb", "mass", 0.453_592_37, 0.0), Unit("oz", "mass", 0.028_349_523_125, 0.0),
    Unit("ms", "time", 0.001, 0.0), Unit("s", "time", 1.0, 0.0), Unit("min", "time", 60.0, 0.0), Unit("h", "time", 3_600.0, 0.0), Unit("d", "time", 86_400.0, 0.0), Unit("wk", "time", 604_800.0, 0.0),
    Unit("K", "temperature", 1.0, 0.0), Unit("C", "temperature", 1.0, 273.15), Unit("F", "temperature", 5.0 / 9.0, 459.67),
];

const ALIASES: &[(&str, &str)] = &[("mm²", "mm2"), ("cm²", "cm2"), ("dm²", "dm2"), ("m²", "m2"), ("km²", "km2"), ("in²", "in2"), ("ft²", "ft2"), ("mm³", "mm3"), ("cm³", "cm3"), ("dm³", "dm3"), ("m³", "m3"), ("in³", "in3"), ("ft³", "ft3"), ("°", "deg"), ("°C", "C"), ("°F", "F"), ("L", "l"), ("mL", "ml")];

fn unit(symbol: &str) -> Result<&'static Unit, EvalError> {
    let symbol = symbol.trim();
    let symbol = ALIASES.iter().find(|(alias, _)| *alias == symbol).map_or(symbol, |(_, canonical)| canonical);
    UNITS.iter().find(|unit| unit.0 == symbol).ok_or_else(|| invalid(format!("unknown unit \"{symbol}\"")))
}

fn convert(value: f64, from: &Unit, to: &Unit) -> Result<f64, EvalError> {
    if from.1 != to.1 { return Err(invalid(format!("cannot convert {} ({}) to {} ({})", from.1, from.0, to.1, to.0))); }
    let base = (value + from.3) * from.2;
    if from.1 == "temperature" && base < -1e-9 { return Err(invalid("temperature is below absolute zero")); }
    Ok(if from.0 == to.0 { value } else { base / to.2 - to.3 })
}

fn quantity(value: f64, unit: &Unit) -> Result<Value, EvalError> {
    if !value.is_finite() { return Err(invalid("the result is not a finite number")); }
    Ok(tagged("quantity", [("value", Atom::Decimal(value)), ("unit", Atom::String(unit.0.into()))]))
}

fn read_quantity(input: &Dictionary, key: &str) -> Result<(f64, &'static Unit), EvalError> {
    let refusal = || invalid(format!("{key} expects a quantity"));
    let value = input.get(key).filter(|value| !value.is_null()).ok_or_else(|| EvalError::MissingInput(key.into()))?;
    let dictionary = value.as_dictionary().filter(|dictionary| dictionary.schema() == Some("quantity")).ok_or_else(refusal)?;
    let atom = |field: &str| dictionary.get(field).and_then(Value::as_atom);
    let magnitude = atom("value").and_then(Atom::as_f64).filter(|number| number.is_finite()).ok_or_else(refusal)?;
    Ok((magnitude, unit(atom("unit").and_then(Atom::as_str).ok_or_else(refusal)?)?))
}

/// 📏️ Reads a quantity and writes it as magnitude and unit.
pub(crate) fn quantity_text(input: &Dictionary, key: &str, format: impl Fn(f64) -> String) -> Result<String, EvalError> {
    let (magnitude, unit) = read_quantity(input, key)?;
    Ok(format!("{} {}", format(magnitude), unit.0))
}

flow_extension_sdk::immediate_operator!(
    /// 📏️ Joins a number and a unit.
    Quantity, |input| {
        let (magnitude, unit) = (read_number(input, "magnitude")?, unit(read_text(input, "unit")?)?);
        convert(magnitude, unit, unit)?;
        Ok(outputs([("quantity", quantity(magnitude, unit)?)]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// ⚖️ Expresses a quantity in another unit of the same kind.
    ConvertUnit, |input| {
        let ((value, from), to) = (read_quantity(input, "quantity")?, unit(read_text(input, "unit")?)?);
        let converted = convert(value, from, to)?;
        let magnitude = number(converted)?;
        Ok(outputs([("converted", quantity(converted, to)?), ("magnitude", magnitude)]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// ✂️ Takes a quantity apart.
    QuantityParts, |input| {
        let (value, unit) = read_quantity(input, "quantity")?;
        let magnitude = number(value)?;
        Ok(outputs([("magnitude", magnitude), ("unit", text(unit.0))]))
    }
);

/// 📦️ Registers the unit operators.
pub(crate) fn register(registry: &mut Registry) {
    let symbol = |default: &str| port(["U", "Unit", "unit", "Unit"], &["text"]).with_default(text_default(default));
    let magnitude = || port(["M", "Mag", "magnitude", "Magnitude"], &["number"]);
    let given = || port(["Q", "Qty", "quantity", "Quantity"], &["quantity"]).with_default(tagged("quantity", [("value", Atom::Decimal(1.0)), ("unit", Atom::String("m".into()))]));
    declare(registry, ["primitive.quantity", "Quantity", "Qty", "📏️", "Units", "A number with a unit"], vec![magnitude().with_default(number_default(1.0)), symbol("m")], vec![port(["Q", "Qty", "quantity", "Quantity"], &["quantity"])], Quantity);
    declare(registry, ["primitive.convertUnit", "Convert Unit", "Conv", "⚖️", "Units", "Converts a quantity to another unit"], vec![given(), symbol("mm")], vec![port(["C", "Conv", "converted", "Converted"], &["quantity"]), magnitude()], ConvertUnit);
    declare(registry, ["primitive.quantityParts", "Quantity Parts", "QtyP", "✂️", "Units", "The number and unit of a quantity"], vec![given()], vec![magnitude(), port(["U", "Unit", "unit", "Unit"], &["text"])], QuantityParts);
}
