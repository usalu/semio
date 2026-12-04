//! 📤️ The packed field representation shared by the WIT reactor bridge.

/// 🩹️ Packs a borrowed serializable field using the shared WIT payload format.
pub(crate) fn pack_wit_field<T: serde::Serialize>(value: &T) -> Vec<u8> {
    let value = serde_json::to_value(value).map_or(semio_framework_value::DslValue::Null, semio_framework_value::DslValue::from);
    crate::store::pack_rt::encode_owned_wire_value(value)
}
