//! 🧬️ Bounded exact Block 5D geometry exchange admission.

use semio_framework_pack_json::{JsonMemberPolicy, Value};

/// 📏️ Maximum encoded payload size.
pub const MAX_BYTES: usize = 16 * 1024;
/// 🧮️ Maximum number of grip kinds or grips.
pub const MAX_ROWS: usize = 32;
/// 🔤️ Maximum UTF-8 bytes in one text field.
pub const MAX_TEXT_BYTES: usize = 512;
/// 📦️ Maximum number of ordered representations and tags per representation.
pub const MAX_REPRESENTATION_ITEMS: usize = 32;
/// 🏷️ Exact geometry profile discriminator.
pub const SCHEMA: &str = "block5d.catalog.geometry.v2";

fn object<'a>(value: &'a Value, names: &[&str]) -> Result<&'a Value, &'static str> {
    let object = value.as_object().ok_or("invalid-object")?;
    if object.len() != names.len() || names.iter().any(|name| !object.contains_key(name)) { return Err("invalid-members"); }
    Ok(value)
}

fn text(value: &Value, required: bool) -> Result<&str, &'static str> {
    let text = value.as_str().ok_or("invalid-text")?;
    if text.len() > MAX_TEXT_BYTES { return Err("string-budget-exceeded"); }
    if required && text.is_empty() { return Err("empty-identity"); }
    Ok(text)
}

fn optional_text(value: &Value, required: bool) -> Result<(), &'static str> {
    if !value.is_null() { text(value, required)?; }
    Ok(())
}

/// 🔢️ Decodes a canonical finite IEEE 754 word without changing its bits.
pub fn binary64(value: &Value) -> Result<f64, &'static str> {
    let object = object(value, &["bits"])?;
    let digits = text(&object["bits"], true)?;
    if digits.len() != 16 || !digits.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) { return Err("invalid-binary64"); }
    let bits = u64::from_str_radix(digits, 16).map_err(|_| "invalid-binary64")?;
    let result = f64::from_bits(bits);
    if !result.is_finite() { return Err("nonfinite-binary64"); }
    Ok(result)
}

/// 🔢️ Encodes a finite IEEE 754 value as its canonical bit word.
pub fn binary64_word(value: f64) -> Result<Value, &'static str> {
    if !value.is_finite() { return Err("nonfinite-binary64"); }
    Ok(semio_framework_pack_json::json!({"bits": format!("{:016x}", value.to_bits())}))
}

fn optional_word(value: &Value) -> Result<(), &'static str> {
    if !value.is_null() { binary64(value)?; }
    Ok(())
}

fn words(value: &Value, length: usize, optional: bool) -> Result<(), &'static str> {
    if optional && value.is_null() { return Ok(()); }
    let values = value.as_array().ok_or("invalid-vector")?;
    if values.len() != length { return Err("invalid-vector"); }
    for value in values { binary64(value)?; }
    Ok(())
}

/// 🛡️ Checks structure, exact numeric words, identity references and finite bounds.
pub fn validate(value: &Value) -> Result<(), &'static str> {
    let root = object(value, &["schema", "partKind", "presentation2d", "presentation3d", "grips", "gripKinds", "representations", "blockSource", "attributes", "authors"])?;
    if !root["blockSource"].is_null() {
        let context = object(&root["blockSource"], &["camera2d", "camera3d", "description", "variant", "compatibility"])?;
        words(&context["camera2d"], 3, false)?;
        words(&context["camera3d"], 7, false)?;
        text(&context["description"], false)?;
        optional_text(&context["variant"], false)?;
        validate_compatibility(&context["compatibility"])?;
    }
    if text(&root["schema"], true)? != SCHEMA { return Err("foreign-schema"); }
    let part = object(&root["partKind"], &["id", "name", "label", "description", "icon", "unit"])?;
    text(&part["id"], true)?;
    for key in ["name", "label", "description"] { text(&part[key], false)?; }
    for key in ["icon", "unit"] { optional_text(&part[key], true)?; }
    validate_attributes(&root["attributes"])?;
    let authors = root["authors"].as_array().ok_or("invalid-authors")?;
    if authors.len() > MAX_ROWS { return Err("attribution-budget-exceeded"); }
    for value in authors {
        let row = object(value, &["id", "name", "email"])?;
        text(&row["id"], true)?;
        text(&row["name"], false)?;
        optional_text(&row["email"], false)?;
    }
    let planar = object(&root["presentation2d"], &["shape", "radius", "width", "height", "color", "iconKind"])?;
    for key in ["shape", "color", "iconKind"] { optional_text(&planar[key], false)?; }
    for key in ["radius", "width", "height"] { optional_word(&planar[key])?; }
    let spatial = object(&root["presentation3d"], &["orientation", "scale"])?;
    words(&spatial["orientation"], 4, true)?;
    words(&spatial["scale"], 3, true)?;
    validate_representations(&root["representations"])?;
    let kinds = root["gripKinds"].as_array().ok_or("invalid-grip-kinds")?;
    let grips = root["grips"].as_array().ok_or("invalid-grips")?;
    if kinds.len() > MAX_ROWS || grips.len() > MAX_ROWS { return Err("row-budget-exceeded"); }
    for (index, row) in kinds.iter().enumerate() {
        let kind = object(row, &["id", "name", "label", "color", "defaultRopeKind"])?;
        let id = text(&kind["id"], true)?;
        for key in ["name", "label", "color"] { text(&kind[key], false)?; }
        text(&kind["defaultRopeKind"], false)?;
        if kinds[..index].iter().any(|previous| previous["id"].as_str() == Some(id)) { return Err("duplicate-grip-kind-id"); }
    }
    for (index, row) in grips.iter().enumerate() {
        let grip = object(row, &["id", "gripKind", "angle", "radius2d", "position", "direction", "radius3d"])?;
        let id = text(&grip["id"], true)?;
        let kind = text(&grip["gripKind"], true)?;
        if grips[..index].iter().any(|previous| previous["id"].as_str() == Some(id)) { return Err("duplicate-grip-id"); }
        if !kinds.iter().any(|candidate| candidate["id"].as_str() == Some(kind)) { return Err("unresolved-grip-kind"); }
        for key in ["angle", "radius2d", "radius3d"] { binary64(&grip[key])?; }
        words(&grip["position"], 3, false)?;
        words(&grip["direction"], 3, false)?;
    }
    Ok(())
}

/// 🔗️ Checks a present representation source within the whole encoded envelope.
pub fn representation_url(url: &str) -> Result<(), &'static str> {
    if url.is_empty() { return Err("empty-representation-url"); }
    if url.len() > MAX_BYTES { return Err("encoded-budget-exceeded"); }
    Ok(())
}

fn validate_compatibility(value: &Value) -> Result<(), &'static str> {
    let rules = value.as_array().ok_or("invalid-compatibility")?;
    if rules.len() > MAX_ROWS { return Err("compatibility-budget-exceeded"); }
    for (index, row) in rules.iter().enumerate() {
        let row = object(row, &["id", "source", "target", "bidirectional"])?;
        let id = text(&row["id"], true)?;
        let source = text(&row["source"], true)?;
        let target = text(&row["target"], true)?;
        if row["bidirectional"].as_bool().is_none() { return Err("invalid-compatibility-direction"); }
        for previous in &rules[..index] {
            if previous["id"].as_str() == Some(id) { return Err("duplicate-compatibility-id"); }
            if previous["source"].as_str() == Some(source) && previous["target"].as_str() == Some(target) {
                return Err("duplicate-compatibility-pair");
            }
        }
    }
    Ok(())
}

fn validate_attributes(value: &Value) -> Result<(), &'static str> {
    let attributes = value.as_array().ok_or("invalid-attributes")?;
    if attributes.len() > MAX_ROWS { return Err("attribution-budget-exceeded"); }
    for value in attributes {
        let row = object(value, &["key", "value", "definition"])?;
        text(&row["key"], false)?;
        text(&row["value"], false)?;
        optional_text(&row["definition"], false)?;
    }
    Ok(())
}

fn validate_representations(value: &Value) -> Result<(), &'static str> {
    let rows = value.as_array().ok_or("invalid-representations")?;
    if rows.len() > MAX_REPRESENTATION_ITEMS { return Err("representation-budget-exceeded"); }
    for (index, row) in rows.iter().enumerate() {
        let row = object(row, &["id", "name", "url", "tags", "lod", "description", "attributes"])?;
        validate_attributes(&row["attributes"])?;
        let id = text(&row["id"], true)?;
        if rows[..index].iter().any(|previous| previous["id"].as_str() == Some(id)) {
            return Err("duplicate-representation-id");
        }
        for key in ["name", "description"] { text(&row[key], false)?; }
        optional_text(&row["lod"], false)?;
        if !row["url"].is_null() { representation_url(row["url"].as_str().ok_or("invalid-representation-url")?)?; }
        let tags = row["tags"].as_array().ok_or("invalid-representation-tags")?;
        if tags.len() > MAX_REPRESENTATION_ITEMS { return Err("representation-budget-exceeded"); }
        for tag in tags { text(tag, false)?; }
    }
    Ok(())
}

fn add(total: &mut usize, amount: usize) -> Result<(), &'static str> {
    *total = total.checked_add(amount).filter(|length| *length <= MAX_BYTES).ok_or("encoded-budget-exceeded")?;
    Ok(())
}

fn count_string(total: &mut usize, value: &str) -> Result<(), &'static str> {
    add(total, 2)?;
    for c in value.chars() {
        let length = match c { '"' | '\\' | '\u{0008}' | '\u{000c}' | '\n' | '\r' | '\t' => 2, c if (c as u32) < 0x20 => 6, c => c.len_utf8() };
        add(total, length)?;
    }
    Ok(())
}

fn count_value(total: &mut usize, value: &Value) -> Result<(), &'static str> {
    match value {
        Value::Null => add(total, 4),
        Value::Bool(value) => add(total, if *value { 4 } else { 5 }),
        Value::String(value) => count_string(total, value),
        Value::Array(values) => {
            add(total, 2)?;
            for (index, value) in values.iter().enumerate() {
                if index != 0 { add(total, 1)?; }
                count_value(total, value)?;
            }
            Ok(())
        }
        Value::Object(values) => {
            add(total, 2)?;
            for (index, (key, value)) in values.iter().enumerate() {
                if index != 0 { add(total, 1)?; }
                count_string(total, key)?;
                add(total, 1)?;
                count_value(total, value)?;
            }
            Ok(())
        }
        _ => Err("invalid-wire-value"),
    }
}

/// 📏️ Checks the exact serializer demand before allocating the encoded payload.
pub fn encoded_len(value: &Value) -> Result<usize, &'static str> {
    validate(value)?;
    let mut total = 0;
    count_value(&mut total, value)?;
    Ok(total)
}

/// 📤️ Encodes only a validated bounded payload.
pub fn encode(value: &Value) -> Result<String, &'static str> {
    encoded_len(value)?;
    let output = value.to_string();
    if output.len() > MAX_BYTES { return Err("encoded-budget-exceeded"); }
    Ok(output)
}

/// 📥️ Parses and admits a bounded payload before any document mutation.
pub fn decode(input: &str) -> Result<Value, &'static str> {
    if input.len() > MAX_BYTES { return Err("encoded-budget-exceeded"); }
    let value = semio_framework_pack_json::parse(input, JsonMemberPolicy::Reject).map_err(|_| "invalid-json")?;
    validate(&value)?;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_wire_preserves_bits_and_rejects_bad_rows() {
        let fixture = semio_framework_pack_json::parse(include_str!("../🧪️tests/🔣️catalog-geometry.json"), JsonMemberPolicy::Reject).unwrap();
        let wire = fixture["wire"].clone();
        let encoded = encode(&wire).unwrap();
        assert_eq!(encoded_len(&wire).unwrap(), encoded.len());
        let reopened = decode(&encoded).unwrap();
        assert_eq!(wire, reopened);
        assert_eq!(binary64(&reopened["presentation2d"]["width"]).unwrap().to_bits(), (-0.0f64).to_bits());
        assert_eq!(binary64_word(-0.0).unwrap(), reopened["presentation2d"]["width"]);
        let mut duplicate = wire.clone();
        let rows = duplicate.get_mut("representations").unwrap().as_array_mut().unwrap();
        rows[1] = rows[0].clone();
        assert_eq!(validate(&duplicate), Err("duplicate-representation-id"));
        let mut bad = wire.clone();
        bad.get_mut("grips").unwrap().as_array_mut().unwrap()[1].as_object_mut().unwrap().insert("gripKind", Value::from("missing"));
        assert_eq!(validate(&bad), Err("unresolved-grip-kind"));
        let mut bad = wire;
        bad.get_mut("grips").unwrap().as_array_mut().unwrap()[0].as_object_mut().unwrap().insert("angle", semio_framework_pack_json::json!({"bits": "fff0000000000000"}));
        assert_eq!(validate(&bad), Err("nonfinite-binary64"));
        assert_eq!(decode(&" ".repeat(MAX_BYTES + 1)), Err("encoded-budget-exceeded"));
    }
}
