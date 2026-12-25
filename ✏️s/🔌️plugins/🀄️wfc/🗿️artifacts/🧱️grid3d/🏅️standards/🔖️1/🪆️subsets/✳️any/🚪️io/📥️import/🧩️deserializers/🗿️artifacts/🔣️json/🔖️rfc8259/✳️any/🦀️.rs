//! 🔣️ grid3d ← `s.stdio.json@rfc8259` — the exact inverse of the json export leaf; unknown members are refused.
use crate::standards::v1::subsets::any::schema::snapshot::{Grid3dSnapshot, WFC_GRID3D_DOCUMENT_SCHEMA};
use crate::standards::v1::subsets::any::io::exchange::refusal;
use semio_framework_diagnostic::notice::Notice;
use semio_framework_value::{DslValue, ToValue};
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::parse_json_text;

fn invalid(detail: String) -> Notice {
    refusal("wfc.grid3d.import.json", &[("detail", detail)])
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<Grid3dSnapshot, Notice> {
    let text = std::str::from_utf8(bytes).map_err(|_| refusal("wfc.grid3d.import.encoding", &[]))?;
    parse_json_text(text).map_err(|error| invalid(error.message))?;
    let snapshot: Grid3dSnapshot = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| invalid(error.to_string()))?;
    if snapshot.schema != WFC_GRID3D_DOCUMENT_SCHEMA {
        return Err(refusal("wfc.grid3d.import.document", &[("schema", snapshot.schema.clone())]));
    }
    let stated = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| invalid(error.to_string()))?;
    if let Some(member) = unheld(&semio_framework_pack_json::to_dsl_value(&stated), &snapshot.to_value()) {
        return Err(refusal("wfc.grid3d.import.member", &[("member", member)]));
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
