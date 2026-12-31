//! 📇️ Retires the original persisted history head and its metadata one admitted owner at a time.
use super::HistoryHeadState;
use semio_os_store_ledger::lifted_snapshot_read::ArtifactStoreHistoryMetadataRetirement;
use semio_framework_value::{ErasedSnapshotRetirement, OriginalRetirementPoll, RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use std::mem::{ManuallyDrop, size_of};

/// 🧹️ Holds one original head and at most one original nested metadata record.
pub struct HistoryHeadStateRetirement {
    state: ManuallyDrop<Option<HistoryHeadState>>,
    metadata: ManuallyDrop<Option<ArtifactStoreHistoryMetadataRetirement>>,
    bytes: ManuallyDrop<Option<Vec<u8>>>,
}

fn backing<T>(values: &Vec<T>) -> Result<usize, ValueError> {
    values.capacity().checked_mul(size_of::<T>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "head metadata backing extent overflow"))
}
fn owned(copy_bytes: usize, release_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, release_bytes, depth: 1, ..Default::default() } }

impl HistoryHeadStateRetirement {
    pub fn new(state: HistoryHeadState) -> Self {
        Self { state: ManuallyDrop::new(Some(state)), metadata: ManuallyDrop::new(None), bytes: ManuallyDrop::new(None) }
    }
    fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(meta) = self.metadata.as_ref() {
            if meta.terminal_is_empty() { return Ok(owned(0, 0)); }
            let mut demand = meta.next_demand(body)?;
            demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::DepthLimit, "head metadata close depth overflow"))?;
            return Ok(demand);
        }
        if let Some(bytes) = self.bytes.as_ref() { return Ok(owned(0, bytes.capacity())); }
        let Some(state) = self.state.as_ref() else { return Ok(Default::default()); };
        if state.snapshot.capacity() != 0 { return Ok(owned(0, state.snapshot.capacity())); }
        let position = &state.position;
        macro_rules! strings { ($field:ident) => {
            if !position.$field.is_empty() { return Ok(owned(size_of::<String>(), 0)); }
            if position.$field.capacity() != 0 { return Ok(owned(0, backing(&position.$field)?)); }
        }; }
        strings!(except); strings!(then); strings!(redo);
        if position.checkpoint.is_some() || position.alternative.is_some() { return Ok(owned(size_of::<String>(), 0)); }
        macro_rules! records { ($field:ident) => {
            if let Some(value) = position.$field.last() {
                let copy = std::mem::size_of_val(value).checked_add(size_of::<Option<ArtifactStoreHistoryMetadataRetirement>>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "head metadata move overflow"))?;
                return Ok(owned(copy, 0));
            }
            if position.$field.capacity() != 0 { return Ok(owned(0, backing(&position.$field)?)); }
        }; }
        records!(changes); records!(checkpoints); records!(alternatives);
        Ok(owned(0, 0))
    }
}

impl ErasedSnapshotRetirement for HistoryHeadStateRetirement {
    fn native_header_release(&self) -> Option<semio_framework_value::RetirementHeaderRelease> { self.terminal_is_empty().then(|| unsafe { semio_framework_value::RetirementHeaderRelease::native(self, 0, 0) }) }
    fn next_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.demand(body) }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.demand(0)?.copy_bytes) }
    fn next_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.demand(body)?.capacity_bytes) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.demand(0)?.release_bytes) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.demand(0)?.depth) }
    fn close_step(&mut self, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
            let grant = effect.grant();
            let empty = RetainedCloneProgress::default();
            if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(empty)); }
            let demand = self.demand(body)?;
            if grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(RetainedCloneStep::Progress(empty)); }
            if let Some(meta) = self.metadata.as_mut() {
                if meta.terminal_is_empty() { self.metadata.take(); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..empty })); }
                let child = RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant };
                let step = RetirementPollExit::resume(meta.close_step(body, &mut effect.nested(child)))?;
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(empty)); }
            if self.bytes.is_some() { self.bytes.take(); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..empty })); }
            let state = self.state.as_mut().expect("head state remains retained");
            if state.snapshot.capacity() != 0 { drop(std::mem::take(&mut state.snapshot)); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..empty })); }
            let position = &mut state.position;
            macro_rules! strings { ($field:ident) => {
                if let Some(value) = position.$field.pop() { *self.bytes = Some(value.into_bytes()); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..empty })); }
                if position.$field.capacity() != 0 { drop(std::mem::take(&mut position.$field)); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..empty })); }
            }; }
            strings!(except); strings!(then); strings!(redo);
            if let Some(value) = position.checkpoint.take().or_else(|| position.alternative.take()) { *self.bytes = Some(value.into_bytes()); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..empty })); }
            macro_rules! records { ($field:ident, $ctor:ident) => {
                if let Some(value) = position.$field.pop() { *self.metadata = Some(ArtifactStoreHistoryMetadataRetirement::$ctor(value)); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..empty })); }
                if position.$field.capacity() != 0 { drop(std::mem::take(&mut position.$field)); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..empty })); }
            }; }
            records!(changes, change); records!(checkpoints, checkpoint); records!(alternatives, alternative);
            self.state.take();
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, ..empty }))
        })();
        RetirementPollExit::settle(effect, result)
    }
    fn terminal_is_empty(&self) -> bool { self.state.is_none() && self.metadata.is_none() && self.bytes.is_none() }
}

impl Drop for HistoryHeadStateRetirement {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "history head state abandoned original retirement custody");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.state); ManuallyDrop::drop(&mut self.metadata); ManuallyDrop::drop(&mut self.bytes); } }
    }
}

