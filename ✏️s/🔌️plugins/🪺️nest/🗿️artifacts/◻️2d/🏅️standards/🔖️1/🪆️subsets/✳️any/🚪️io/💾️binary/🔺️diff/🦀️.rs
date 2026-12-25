//! ⚖️ The binary pack-value form of a diff.

//#region 📡️SemioProtocol
/// 📡️ Normative handcrafted binary protocol for this facet (`dialect protocol`).
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
/// 📍️ The protocol's module path.
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");
//#endregion 📡️SemioProtocol

fn malformed(detail: String) -> semio_os_kernel::ProtocolError {
    semio_os_kernel::ProtocolError::Malformed { what: "artifact diff / Artefakt-Differenz", offset: 0, detail }
}

impl semio_os_kernel::DiffBinary for crate::schema::diff::Nest2dDiff {
    fn encode_diff(&self) -> Result<Vec<u8>, semio_os_kernel::ProtocolError> {
        Ok(semio_os_kernel::os_pack::pack_rt::encode_pack_value(&semio_framework_value::ToValue::to_value(self)))
    }
    fn decode_diff(bytes: &[u8]) -> Result<Self, semio_os_kernel::ProtocolError> {
        let value = semio_os_kernel::os_pack::pack_rt::decode_pack_value(bytes).map_err(|error| malformed(error.to_string()))?;
        semio_framework_value::FromValue::from_value(semio_os_kernel::os_pack::pack_rt::renormalize_whole_number_floats(value)).map_err(|error: semio_framework_value::ValueError| malformed(error.to_string()))
    }
}
