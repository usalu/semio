//! 🔗️ Qualifies a link through its actual Store-issued snapshot source.
use super::{drawing::ParentSource, invalid};
use semio_framework_value::ValueError;
use semio_plugin::AppOperationContext;
use semio_s_artifact_layout_layout_model::{ImageLink, snapshot::LayoutSnapshot};

/// 🪪️ Borrows a link only while its original document publication remains current.
pub(super) fn current_link<'a>(parent: &'a ParentSource, snapshot: &LayoutSnapshot, operation: &AppOperationContext, index: usize) -> Result<Option<&'a ImageLink>, ValueError> {
    let read = parent.original_authority().ok_or_else(|| invalid("package original snapshot authority is absent"))?;
    if !read.commit_authority_matches(operation.generation, operation.canonical_base_revision) || !std::ptr::eq(read.get(), snapshot) {
        return Err(invalid("package original snapshot publication changed"));
    }
    let source = parent.try_borrow()?;
    if !std::ptr::eq(source.get(), read.get()) { return Err(invalid("package original snapshot source changed")); }
    Ok(source.get().links.get(index))
}

/// 🔎️ Validates the address of a link borrowed from the current Store publication.
pub fn original_link<'a>(parent: &'a ParentSource, snapshot: &LayoutSnapshot, operation: &AppOperationContext, index: usize) -> Result<Option<&'a ImageLink>, ValueError> {
    let link = current_link(parent, snapshot, operation, index)?;
    if let Some(link) = link {
        if let Some(hash) = link.hash.strip_prefix("blake3:") {
            if hash.len() != 64 || !hash.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
                return Err(invalid("package original link address is malformed"));
            }
        }
    }
    Ok(link)
}

/// 🧷️ Borrows the exact ready picker link and derives its binary address from the held Store source.
pub struct PickerOriginal<'a> {
    pub link: &'a str,
    pub hash: [u8; 32],
}

/// 🔐️ Qualifies only a ready no-proxy picker Original in the current snapshot publication.
pub fn picker_original<'a>(parent: &'a ParentSource, snapshot: &LayoutSnapshot, operation: &AppOperationContext, index: usize) -> Result<PickerOriginal<'a>, ValueError> {
    let link = current_link(parent, snapshot, operation, index)?.ok_or_else(|| invalid("picker original link is absent"))?;
    qualify_picker_link(link)
}

fn qualify_picker_link(link: &ImageLink) -> Result<PickerOriginal<'_>, ValueError> {
    if link.id.is_empty() || link.id.len() > 256 || link.state.as_deref() != Some("ready") ||
        link.proxy_data_url.as_deref().is_some_and(|value| !value.is_empty()) || !link.artifact_kind.is_empty() || !link.artifact_ref.is_empty() {
        return Err(invalid("picker original link is not eligible"));
    }
    qualified_original_address(link)
}

/// 🔏️ Interprets an already Store-qualified link's exact Original hash.
pub(super) fn qualified_original_address(link: &ImageLink) -> Result<PickerOriginal<'_>, ValueError> {
    if link.id.is_empty() || link.id.len() > 256 { return Err(invalid("original link identity exceeds its bound")); }
    let hex = link.hash.strip_prefix("blake3:").filter(|hex| hex.len() == 64).ok_or_else(|| invalid("original asset address is malformed"))?;
    fn digit(byte: u8) -> Option<u8> { match byte { b'0'..=b'9' => Some(byte - b'0'), b'a'..=b'f' => Some(byte - b'a' + 10), _ => None } }
    let mut hash = [0; 32];
    for (out, pair) in hash.iter_mut().zip(hex.as_bytes().chunks_exact(2)) {
        *out = digit(pair[0]).zip(digit(pair[1])).map(|(high, low)| high * 16 + low).ok_or_else(|| invalid("picker original address is malformed"))?;
    }
    Ok(PickerOriginal { link: &link.id, hash })
}

#[cfg(test)]
#[path="asset-source-test.rs"]
mod tests;
