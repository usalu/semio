//! 🔗️ Authored buffer-reference contracts for extension-preserving buffer reindexing.

/// 🧭️ The complete buffer-reference shape of one supported extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BufferReferences {
    None,
    BufferViewField(&'static str),
}

/// 📐️ Describes only extensions whose buffer-reference shapes are known; unknown names are refused.
///
/// https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Vendor/EXT_meshopt_compression
/// https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Khronos/KHR_materials_unlit
pub fn buffer_references(name: &str) -> Option<BufferReferences> {
    match name {
        "EXT_meshopt_compression" => Some(BufferReferences::BufferViewField("buffer")),
        "KHR_materials_unlit" => Some(BufferReferences::None),
        _ => None,
    }
}
