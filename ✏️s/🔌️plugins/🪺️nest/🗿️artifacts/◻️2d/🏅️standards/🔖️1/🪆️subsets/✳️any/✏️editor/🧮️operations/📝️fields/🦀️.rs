//! 📝️ Parsing and validation shared by inventory and rule inspector commands.

use super::*;
use semio_plugin::Fault;

/// ⚠️ A user-reachable refusal under its notice code.
pub fn refusal(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message.into())
}

/// 🛂️ Converts a document admission refusal into a command fault.
pub fn refused(refusal_of: Nest2dRefusal) -> Fault {
    refusal("nest2d.document.invalid", refusal_of.message)
}

fn integral_text(value: &str) -> Option<String> {
    let value = value.trim();
    let (mantissa, exponent) = match value.find(['e', 'E']) {
        Some(index) => (&value[..index], value[index + 1..].parse::<i32>().ok()?),
        None => (value, 0),
    };
    let (sign, mantissa) = match mantissa.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", mantissa.strip_prefix('+').unwrap_or(mantissa)),
    };
    let mut parts = mantissa.split('.');
    let whole = parts.next()?;
    let fraction = parts.next().unwrap_or("");
    if parts.next().is_some() || (whole.is_empty() && fraction.is_empty()) || !whole.bytes().chain(fraction.bytes()).all(|byte| byte.is_ascii_digit()) { return None; }
    let digits = format!("{whole}{fraction}");
    if digits.bytes().all(|byte| byte == b'0') { return Some(format!("{sign}0")); }
    let shift = i64::from(exponent) - i64::try_from(fraction.len()).ok()?;
    let integer = if shift >= 0 {
        if shift > 40 { return None; }
        format!("{digits}{}", "0".repeat(shift as usize))
    } else {
        let removed = usize::try_from(-shift).ok()?;
        if removed > digits.len() || !digits[digits.len() - removed..].bytes().all(|byte| byte == b'0') { return None; }
        digits[..digits.len() - removed].to_string()
    };
    Some(format!("{sign}{}", if integer.is_empty() { "0" } else { &integer }))
}

/// 📝️ Rule inputs that carry their edit-start value when committed.
pub fn retains_rule_draft(field: &str) -> bool {
    matches!(field, "seed" | "workLimit" | "searchLanes" | "curveTolerance" | "linearCurve" | "linearGap")
        || field.starts_with("linearGroupQuantity:") || field.starts_with("linearDistance:")
}

/// 🔢️ Parses a command number from input text.
pub fn number<T: std::str::FromStr>(value: &str) -> Result<T, Fault> {
    value.trim().parse().or_else(|_| integral_text(value).ok_or(()).and_then(|integer| integer.parse().map_err(|_| ()))).map_err(|_| refusal("nest2d.value.invalid", format!("'{value}' is not a valid number")))
}

/// 📐️ Parses a finite coordinate or solver value.
pub fn finite(value: &str) -> Result<f64, Fault> {
    number::<f64>(value).and_then(|value| if value.is_finite() { Ok(value) } else { Err(refusal("nest2d.value.invalid", "the number is not finite")) })
}

/// 🏳️ Parses an inspector boolean.
pub fn flag(value: &str) -> Result<bool, Fault> {
    number::<bool>(value)
}

/// 🔤️ Parses `fixed`, `free`, `step:90` or `list:0,180`.
pub fn parse_orientation(value: &str) -> Result<Nest2dOrientation, Fault> {
    let value = value.trim();
    match value.split_once(':') {
        None if value == "fixed" => Ok(Nest2dOrientation::Fixed),
        None if value == "free" => Ok(Nest2dOrientation::Free),
        Some(("step", degrees)) => Ok(Nest2dOrientation::Step(Nest2dStepOrientation { degrees: finite(degrees)? })),
        Some(("list", degrees)) => Ok(Nest2dOrientation::List(Nest2dListOrientation { degrees: degrees.split(',').map(finite).collect::<Result<_, _>>()? })),
        _ => Err(refusal("nest2d.value.invalid", format!("'{value}' is not an orientation"))),
    }
}

/// 📝️ Treats an empty inspector string as absent.
pub fn optional_text(value: &str) -> Option<String> {
    Some(value.to_string()).filter(|value| !value.is_empty())
}

/// 📏️ Parses an optional finite number.
pub fn optional_number(value: &str) -> Result<Option<f64>, Fault> {
    if value.trim().is_empty() { Ok(None) } else { finite(value).map(Some) }
}

/// 🧩️ Applies one part inspector field and validates the resulting row.
pub fn changed_part(mut part: Nest2dPart, field: &str, value: &str) -> Result<Nest2dPart, Fault> {
    match field {
        "label" => part.label = optional_text(value),
        "quantity" => part.quantity = number(value)?,
        "priority" => part.priority = number(value)?,
        "value" => part.value = finite(value)?,
        "material" => part.material = optional_text(value),
        "thickness" => part.thickness = optional_number(value)?,
        "spacing" => part.spacing = optional_number(value)?,
        "grainDegrees" => part.grain_degrees = optional_number(value)?,
        "allowedStockIds" => part.allowed_stock_ids = semio_framework_pack_json::from_json_str(value, semio_framework_pack_json::JsonMemberPolicy::Reject)
            .map_err(|error| refusal("nest2d.value.invalid", error.to_string()))?,
        "minimumGrade" => part.minimum_grade = if value.trim().is_empty() { None } else { Some(number(value)?) },
        "mirrorable" => part.mirrorable = flag(value)?,
        "orientation" => part.orientation = parse_orientation(value)?,
        _ => return Err(refusal("nest2d.value.invalid", format!("a part has no field '{field}'"))),
    }
    validate_part(&part).map_err(refused)?;
    Ok(part)
}

/// 🪵️ Applies one stock inspector field and validates the resulting row.
pub fn changed_stock(mut stock: Nest2dStock, field: &str, value: &str) -> Result<Nest2dStock, Fault> {
    match field {
        "label" => stock.label = optional_text(value),
        "quantity" => stock.quantity = number(value)?,
        "width" | "height" => {
            let Nest2dStockOutline::Rectangle(size) = &mut stock.outline else {
                return Err(refusal("nest2d.value.invalid", "edit the contour to resize a nonrectangular target"));
            };
            *if field == "width" { &mut size.width } else { &mut size.height } = finite(value)?;
        }
        "outline" => stock.outline = semio_framework_pack_json::from_json_str(value, semio_framework_pack_json::JsonMemberPolicy::Reject)
            .map_err(|error| refusal("nest2d.value.invalid", error.to_string()))?,
        "holes" => stock.holes = semio_framework_pack_json::from_json_str(value, semio_framework_pack_json::JsonMemberPolicy::Reject)
            .map_err(|error| refusal("nest2d.value.invalid", error.to_string()))?,
        "zones" => stock.zones = semio_framework_pack_json::from_json_str(value, semio_framework_pack_json::JsonMemberPolicy::Reject)
            .map_err(|error| refusal("nest2d.value.invalid", error.to_string()))?,
        "cost" => stock.cost = finite(value)?,
        "material" => stock.material = optional_text(value),
        "thickness" => stock.thickness = optional_number(value)?,
        "grainDegrees" => stock.grain_degrees = optional_number(value)?,
        "remnant" => stock.remnant = flag(value)?,
        "marginLeft" => stock.margin.left = finite(value)?,
        "marginRight" => stock.margin.right = finite(value)?,
        "marginTop" => stock.margin.top = finite(value)?,
        "marginBottom" => stock.margin.bottom = finite(value)?,
        _ => return Err(refusal("nest2d.value.invalid", format!("stock has no field '{field}'"))),
    }
    validate_stock(&stock).map_err(refused)?;
    Ok(stock)
}

#[cfg(test)]
mod integral_wire_tests {
    use super::*;
    #[test]
    fn integer_fields_accept_exact_decimal_wire_values() {
        for (text, expected) in [("3.0", 3u32), ("3e0", 3), ("0.3e1", 3), ("0.000e-100", 0), ("4294967295.0", u32::MAX)] {
            assert_eq!(number::<u32>(text).unwrap(), expected);
        }
        for text in ["3.1", "3e-1", "-1.0", "4294967296.0", "NaN", "1e100"] {
            assert!(number::<u32>(text).is_err(), "{text}");
        }
    }
}
