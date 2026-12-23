//! 🔣️ grid3d ← `s.stdio.json@rfc8259` — the exact inverse of the json export leaf; unknown members are refused.
use crate::standards::v1::subsets::any::schema::snapshot::{Grid3dSnapshot, WFC_GRID3D_DOCUMENT_SCHEMA};
use semio_framework_diagnostic::{TextError, TextSpan};
use semio_framework_value::{DslValue, ToValue, ValueRefusalKind};
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::parse_json_text;

fn refused(detail: String) -> TextError {
    TextError::new(ValueRefusalKind::InvalidValue, format!("grid3d←json: {detail}"), TextSpan::at(1, 1))
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<Grid3dSnapshot, TextError> {
    let text = std::str::from_utf8(bytes).map_err(|error| refused(format!("not valid utf-8: {error}")))?;
    parse_json_text(text)?;
    let snapshot: Grid3dSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| refused(error.to_string()))?;
    if snapshot.schema != WFC_GRID3D_DOCUMENT_SCHEMA {
        return Err(refused(format!("the schema is {:?}, not {WFC_GRID3D_DOCUMENT_SCHEMA:?}", snapshot.schema)));
    }
    let stated = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| refused(error.to_string()))?;
    if let Some(member) = unheld(&semio_framework_pack_json::to_dsl_value(&stated), &snapshot.to_value()) {
        return Err(refused(format!("the document has no place for {member:?}")));
    }
    Ok(snapshot)
}

/// 🕳️ The first stated member the decoded document does not carry; a `null` or empty list states nothing.
fn unheld(stated: &DslValue, held: &DslValue) -> Option<String> {
    match stated {
        DslValue::Object(members) => members.iter().find_map(|(key, value)| match held.get(key) {
            Some(held) => unheld(value, held),
            None => (!matches!(value, DslValue::Null) && value.as_array().is_none_or(|items| !items.is_empty())).then(|| key.clone()),
        }),
        DslValue::Array(items) => items.iter().zip(held.as_array().unwrap_or_default()).find_map(|(stated, held)| unheld(stated, held)),
        _ => None,
    }
}
