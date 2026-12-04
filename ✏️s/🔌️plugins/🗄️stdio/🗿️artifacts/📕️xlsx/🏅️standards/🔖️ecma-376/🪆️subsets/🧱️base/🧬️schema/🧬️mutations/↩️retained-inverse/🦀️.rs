//! ↩️ Paid exact inverse framing for a retained numeric insertion.

use super::{XlsxMutation, cell_address::XlsxCellAddress, remove_cell::RemoveCell, retained_insert::ScalarInverseRevision};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::{size_of, take};

/// 📦️ Original staged inverse fields and separately funded result backing.
pub type ScalarInverseParts = super::retained_insert::ScalarInverseParts<XlsxMutation>;
/// 📦️ Independently funded inverse mutation row.
pub type ScalarInverseBacking = super::retained_insert::ScalarInverseBacking<XlsxMutation>;
pub use super::retained_insert::{scalar_inverse_parts_close_demand, close_scalar_inverse_parts};

/// 📏️ Quotes fixed ownership moves and the bounded revision-token check.
pub fn scalar_inverse_frame_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: 8 * (size_of::<XlsxCellAddress>() + size_of::<XlsxMutation>() + size_of::<Vec<XlsxMutation>>() + size_of::<Option<Vec<XlsxMutation>>>()), depth: 1, ..Default::default() }
}

/// ↩️ Frames the exact post-insertion `RemoveCell` inverse without allocating or cloning.
/// The caller binds staged part path and namespace to the admitted original authority and retires
/// the resulting inverse or untouched input parts through controlled ownership.
pub fn frame_scalar_inverse(proof: &ScalarInverseRevision, root: RetainedCloneRef<'_, XmlNode>, inserted: RetainedCloneRef<'_, XmlNode>, parts: &mut ScalarInverseParts, output: &mut Option<Vec<XlsxMutation>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    if output.is_some() { return Err(ValueError::invariant("scalar inverse output is occupied")); }
    let demand = scalar_inverse_frame_demand();
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 32 { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !effect.performed(32)? { return Err(ValueError::invariant("scalar inverse framing exceeded Work")); }
    let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
    let (path, keep_row, hash) = proof.inverse_inputs();
    if !proof.matches(root, inserted) || parts.part_path.is_none() || parts.namespace.as_ref().is_none_or(String::is_empty) || parts.local_name.as_deref() != Some("c") || parts.revision.as_deref().is_none_or(|value| !revision_matches(value, hash)) || parts.node_path.as_slice() != path || !parts.rows.is_empty() || parts.rows.capacity() < 1 { return Err(ValueError::invariant("scalar inverse fields differ from the original revision proof").with_retained_progress(receipt)); }
    let address = XlsxCellAddress { part_path: parts.part_path.take().expect("staged inverse part path"), node_path: take(&mut parts.node_path), namespace_uri: parts.namespace.take().expect("staged inverse namespace"), local_name: parts.local_name.take().expect("staged inverse local name"), revision: parts.revision.take().expect("staged inverse revision") };
    parts.rows.push(XlsxMutation::RemoveCell(RemoveCell { address, keep_row }));
    *output = Some(take(&mut parts.rows));
    Ok(RetainedCloneStep::Complete(receipt))
}

fn revision_matches(text: &str, hash: u64) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 16 { return false; }
    let hex = b"0123456789abcdef";
    (0..16).all(|index| bytes[index] == hex[((hash >> (60 - 4 * index)) & 15) as usize])
}

