//! 🔗️ Qualifies a link through its actual Store-issued snapshot source.
use super::{drawing::ParentSource, invalid};
use semio_framework_value::ValueError;
use semio_plugin::AppOperationContext;
use semio_s_artifact_layout_layout_model::{ImageLink, snapshot::LayoutSnapshot};

/// 🪪️ Borrows a single link only while its original document publication remains current.
pub fn original_link<'a>(parent: &'a ParentSource, snapshot: &LayoutSnapshot, operation: &AppOperationContext, index: usize) -> Result<Option<&'a ImageLink>, ValueError> {
    let read = parent.original_authority().ok_or_else(|| invalid("package original snapshot authority is absent"))?;
    if !read.commit_authority_matches(operation.generation, operation.canonical_base_revision) || !std::ptr::eq(read.get(), snapshot) {
        return Err(invalid("package original snapshot publication changed"));
    }
    let source = parent.try_borrow()?;
    if !std::ptr::eq(source.get(), read.get()) { return Err(invalid("package original snapshot source changed")); }
    let link = source.get().links.get(index);
    if let Some(link) = link {
        if let Some(hash) = link.hash.strip_prefix("blake3:") {
            if hash.len() != 64 || !hash.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
                return Err(invalid("package original link address is malformed"));
            }
        }
    }
    Ok(link)
}

#[cfg(test)]
#[path="asset-source-test.rs"]
mod tests;
