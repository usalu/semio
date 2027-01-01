//! 📤️ Serialize `stdio.obj` to stdio.txt.

use crate::ObjSnapshot;
use semio_s_artifact_stdio_txt::TxtSnapshot;

//#region 🔖️Codec
/// 🗂️ Register serializer hooks.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn register() {}

/// 📤️ Encode obj into a TxtSnapshot.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn serialize(from: &ObjSnapshot) -> Result<TxtSnapshot, store::PackError> {
    let text = crate::engine::encode_obj(from).map_err(|error| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error)))?;
    Ok(TxtSnapshot::from_body(&text))
}

/// 📤️ Encode as txt DSL.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn serialize_text(from: &ObjSnapshot) -> Result<String, store::PackError> {
    Ok(pack::snapshot::ArtifactDsl::print_dsl(&serialize(from)?))
}
//#endregion 🔖️Codec
