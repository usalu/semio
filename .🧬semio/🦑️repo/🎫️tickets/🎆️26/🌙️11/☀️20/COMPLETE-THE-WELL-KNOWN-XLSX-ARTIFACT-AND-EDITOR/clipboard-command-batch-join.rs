//! 🤝️ Paid acceptance of one original ordinal into a native XLSX command chunk.
use super::batches::BatchPreview;
use super::chunks::{Chunk, Coordinate};
use semio_framework_value::{retirement::RetireOwned, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, ValueError};

/// 🪙️ A denied destination drops the preview and preserves the exact source ordinal.
pub fn place<T: RetireOwned + Coordinate>(source: u64, ordinal: usize, member: &mut Option<T>, chunk: &mut Chunk<T>, preview: BatchPreview<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<(bool, RetainedCloneProgress), ValueError> {
 let boundary = effect.performed_boundary();
 let result = (|| {
  if preview.ordinal() != ordinal { return Err(ValueError::invariant("clipboard typed member does not match the batch ordinal")); }
  let original = preview.progress(); let demand = Chunk::<T>::push_demand(); let grant = effect.grant();
  let items = original.copied_items.checked_add(1).ok_or_else(|| ValueError::invariant("clipboard batch item quote overflow"))?;
  let bytes = original.copied_bytes.checked_add(demand.copy_bytes).ok_or_else(|| ValueError::invariant("clipboard batch copy quote overflow"))?;
  if grant.maximum_items < items || grant.maximum_copy_bytes < bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < 1 { return Ok((false, original)); }
  let remainder = RetainedCloneGrant { maximum_items: grant.maximum_items - original.copied_items, maximum_copy_bytes: grant.maximum_copy_bytes - original.copied_bytes, maximum_capacity_bytes: grant.maximum_capacity_bytes.saturating_sub(original.retained_capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(original.released_bytes), maximum_depth: grant.maximum_depth };
  let mut child = effect.reborrow(remainder, 1)?; let turn = chunk.push(source, ordinal, member, &mut child); let added = turn.result?; drop(child);
  if added.copied_items == 0 { return Ok((false, original)); }
  let mut combined = original; combined.copied_items = items; combined.copied_bytes = original.copied_bytes + added.copied_bytes;
  preview.accept(); Ok((true, combined))
 })();
 RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard batch placement receipt") }
}
