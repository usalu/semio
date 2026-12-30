//! 🗝️ Canonical numeric command input for the native rectangular beam resize.
use super::beam_resize::ResizeRectangularBeam;
use semio_framework_value::{DslValue, Number, ValueError, ValueRefusalKind};

pub(super) fn parse_command(input: &DslValue) -> Result<ResizeRectangularBeam, ValueError> {
    let DslValue::Object(fields) = input else { return Err(invalid("beam.arguments")) };
    const KEYS: [&str; 7] = ["entityId", "expectedRevision", "instanceId", "length", "width", "height", "windowId"];
    if !(6..=7).contains(&fields.len()) { return Err(invalid("beam.arguments")); }
    let mut found = [None; KEYS.len()];
    for (name, value) in fields {
        let slot = KEYS.iter().position(|key| *key == name.as_str()).ok_or_else(|| invalid("beam.arguments"))?;
        if found[slot].replace(value).is_some() { return Err(invalid("beam.arguments")); }
    }
    let [Some(id), Some(revision), Some(actor), Some(length), Some(width), Some(height), window] = found else {
        return Err(invalid("beam.arguments"));
    };
    if window.is_some_and(|value| value.as_str().is_none_or(|text| text.is_empty() || text.len() > 512)) {
        return Err(invalid("beam.window"));
    }
    let entity_id = id.as_str().and_then(entity_id).ok_or_else(|| invalid("beam.entity-id"))?;
    let expected_revision = revision.as_str().and_then(decode_revision).ok_or_else(|| invalid("beam.revision"))?;
    let instance_id = actor.as_u64().and_then(|value| u32::try_from(value).ok()).ok_or_else(|| invalid("beam.instance"))?;
    Ok(ResizeRectangularBeam {
        entity_id, expected_revision, instance_id,
        length: exact_dimension(length)?, width: exact_dimension(width)?, height: exact_dimension(height)?,
    })
}

pub(super) fn entity_id(text: &str) -> Option<u64> {
    if text.is_empty() || text.len() > 20 || text.starts_with('0') || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

pub(super) fn decode_revision(text: &str) -> Option<[u8; 32]> {
    fn digit(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            _ => None,
        }
    }

    if text.len() != 64 { return None; }
    let mut revision = [0; 32];
    for (out, pair) in revision.iter_mut().zip(text.as_bytes().chunks_exact(2)) {
        *out = digit(pair[0])? * 16 + digit(pair[1])?;
    }
    Some(revision)
}

fn exact_dimension(input: &DslValue) -> Result<f64, ValueError> {
    const LARGEST_EXACT_INT: u64 = 1 << 53;
    let number = match input {
        DslValue::Number(Number::Float(value)) => *value,
        DslValue::Number(Number::Int(value)) if *value > 0 && value.unsigned_abs() <= LARGEST_EXACT_INT => *value as f64,
        DslValue::Number(Number::UInt(value)) if *value <= LARGEST_EXACT_INT => *value as f64,
        _ => return Err(invalid("beam.dimension")),
    };
    if !number.is_finite() || number <= 0.0 { return Err(invalid("beam.dimension")); }
    Ok(number)
}

fn invalid(code: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_arguments_match_shared_vectors() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("ifc-native-beam-resize-authority-cases.json")).unwrap();
        for row in cases["cases"].as_array().unwrap() {
            let input = semio_framework_pack_json::to_dsl_value(&row["command"]);
            assert_eq!(parse_command(&input).is_ok(), row["validShape"].as_bool().unwrap(), "{}", row["name"]);
        }
        let revision = decode_revision(cases["canonicalRevision"].as_str().unwrap()).unwrap();
        let actor = cases["instanceId"].as_u64().unwrap() as u32;
        for row in cases["authority"].as_array().unwrap() {
            let input = semio_framework_pack_json::to_dsl_value(&row["command"]);
            let command = parse_command(&input).unwrap();
            let matches = command.expected_revision == revision && command.instance_id == actor;
            assert_eq!(matches, row["accept"].as_bool().unwrap(), "{}", row["name"]);
        }
    }

    #[test]
    fn duplicate_fields_and_lossy_integer_lengths_are_refused() {
        let good = serde_json::json!({
            "entityId": "18446744073709551615", "expectedRevision": "ab".repeat(32),
            "instanceId": 7, "length": 5, "width": 0.5, "height": 0.8
        });
        let value = semio_framework_pack_json::to_dsl_value(&good);
        assert_eq!(parse_command(&value).unwrap().entity_id, u64::MAX);

        let DslValue::Object(mut fields) = value else { panic!("object fixture") };
        fields.push(("length".into(), DslValue::Number(Number::Int(5))));
        assert!(parse_command(&DslValue::Object(fields)).is_err());

        let mut lossy = good;
        lossy["length"] = serde_json::json!(9007199254740993_u64);
        assert!(parse_command(&semio_framework_pack_json::to_dsl_value(&lossy)).is_err());
    }
}
