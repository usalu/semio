//! 🧱️ binary rep note.diff.pack
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");

impl semio_os_kernel::DiffBinary for crate::standards::v1::subsets::any::schema::diff::FormsDiff {
    fn encode_diff(&self) -> Result<Vec<u8>, semio_os_kernel::ProtocolError> {
        let mut observer = |_: semio_framework_value::native_encoding::NativeEncodeProgress| true;
        let mut control = semio_framework_value::NativeEncodeControl::new(usize::MAX, &mut observer);
        semio_os_kernel::os_pack::pack_rt::encode_wire_value_controlled(&semio_framework_value::ToValue::to_value(self), &Default::default(), &mut control).map_err(|error| semio_os_kernel::ProtocolError::Malformed { what: "artifact diff", offset: 0, detail: error.to_string() })
    }
    fn decode_diff(bytes: &[u8]) -> Result<Self, semio_os_kernel::ProtocolError> {
        let value = semio_os_kernel::os_pack::pack_rt::decode_wire_value(bytes).map_err(|error| semio_os_kernel::ProtocolError::Malformed { what: "artifact diff", offset: 0, detail: error.to_string() })?;
        semio_framework_value::FromValue::from_value(value).map_err(|error: semio_framework_value::ValueError| semio_os_kernel::ProtocolError::Malformed { what: "artifact diff", offset: 0, detail: error.to_string() })
    }
}
