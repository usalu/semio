//! 🧩️ Borrowed self-contained buffer overlay for future retained export.

use super::{GltfSnapshot, GltfSourceForm};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, retained_clone::{retained_clone_grant_admits, RetainedCloneRef}};
use std::mem::size_of;

/// 🌐️ The URI the output buffer record must expose.
#[derive(Debug, PartialEq)]
pub enum BufferUri<'a> { Absent, Original(&'a str), Embedded(&'a [u8]) }

/// 📦️ A borrowed output buffer record and the selected primary GLB payload.
pub struct BufferView<'a> {
    pub source_index: usize,
    pub byte_length: usize,
    pub uri: BufferUri<'a>,
    pub bin: Option<&'a [u8]>,
}

/// 🪢️ A fixed buffer permutation bound to one original retained snapshot.
pub struct BufferOverlay { source: (u64, usize, usize, usize), format: GltfSourceForm, primary: Option<usize> }

impl BufferOverlay {
    /// 📥️ Bind a previously validated primary choice to this exact original snapshot.
    pub fn admit(source: RetainedCloneRef<'_, GltfSnapshot>, format: GltfSourceForm, primary: Option<usize>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(None); }
        let snapshot = source.get();
        if let Some(index) = primary {
            if format != GltfSourceForm::Glb || index == 0 || index >= snapshot.document.buffers.len() || snapshot.buffers.get(index).is_none_or(Vec::is_empty) {
                return Err(ValueError::invariant("invalid glTF primary buffer permutation"));
            }
        }
        Ok(Some((Self { source: source.reference_identity(), format, primary }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 🔁️ Rebase one original buffer index through the fixed primary permutation.
    pub fn remap(&self, index: usize) -> usize {
        match self.primary { Some(primary) if index == 0 => primary, Some(primary) if index == primary => 0, _ => index }
    }

    /// 🫳️ Reborrow one output record. The caller supplies the paid placeholder decision for this exact source buffer.
    pub fn view<'a>(&self, source: RetainedCloneRef<'a, GltfSnapshot>, output: usize, placeholder: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(BufferView<'a>, RetainedCloneProgress)>, ValueError> {
        let demand = RetirementDemand { copy_bytes: size_of::<BufferView<'_>>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(None); }
        if source.reference_identity() != self.source { return Err(ValueError::invariant("glTF buffer overlay source changed")); }
        Ok(Some((project(source.get(), self.format, self.primary, output, placeholder)?, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }
}

fn project(snapshot: &GltfSnapshot, format: GltfSourceForm, primary: Option<usize>, output: usize, placeholder: bool) -> Result<BufferView<'_>, ValueError> {
    let index = match primary { Some(primary) if output == 0 => primary, Some(primary) if output == primary => 0, _ => output };
    let metadata = snapshot.document.buffers.get(index).ok_or_else(|| ValueError::invariant("glTF output buffer is absent"))?;
    let bytes = snapshot.buffers.get(index).map(Vec::as_slice);
    let nonempty = bytes.is_some_and(|bytes| !bytes.is_empty());
    let original_uri = if nonempty { None } else { metadata.uri.as_deref() };
    let bin = if format == GltfSourceForm::Glb && output == 0 && original_uri.is_none() { bytes } else { None };
    let byte_length = if nonempty || bin.is_some() { bytes.expect("resolved buffer").len() } else { metadata.byte_length };
    let uri = match (original_uri, bytes) {
        (Some(uri), _) => BufferUri::Original(uri),
        (None, Some(_)) if bin.is_some() || placeholder => BufferUri::Absent,
        (None, Some(bytes)) => BufferUri::Embedded(bytes),
        (None, None) => BufferUri::Absent,
    };
    Ok(BufferView { source_index: index, byte_length, uri, bin })
}

#[cfg(test)]
#[path = "🧪️tests/buffer-overlay.rs"]
mod tests;
