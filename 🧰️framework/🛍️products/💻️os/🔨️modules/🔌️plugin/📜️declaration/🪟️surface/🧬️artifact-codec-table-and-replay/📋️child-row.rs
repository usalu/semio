//! 📋️ One inline child row held under a borrowed typed projection.
use semio_framework_composition_admission::ChildRestoreCursor;
pub use semio_framework_composition_admission::{ChildRestoreProjection, PagedChildRestoreProjection};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

const FIELD_COUNT: usize = 6;
const ROW_BYTES: usize = FIELD_COUNT * semio_framework_composition_admission::CHILD_RESTORE_MAXIMUM_FIELD_BYTES;

/// 🧺️ Reserves one exact scoped row page under its Original allocation marker.
pub fn admit_child_projection_page_paid(frame: &mut semio_framework_composition_admission::PagedChildRestoreProjection<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
    let start = effect.performed_work();
    let result = (|| {
        if frame.ready() { return Ok(RetainedCloneStep::Complete(Default::default())) }
        let bytes = semio_framework_composition_admission::PagedChildRestoreProjection::page_birth_bytes();
        let demand = RetirementDemand { copy_bytes: semio_framework_composition_admission::PagedChildRestoreProjection::page_birth_copy_bytes(), capacity_bytes: bytes, depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())) }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "child page allocation work was refused")) }
        *effect.actual() = Some(0);
        let actual = frame.try_admit_page(effect.grant().maximum_capacity_bytes).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "child row page allocation failed"))?.ok_or_else(|| ValueError::invariant("admitted child page was not allocated"))?;
        *effect.actual() = Some(actual);
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
        if actual > effect.grant().maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "child row allocator exceeded its admitted capacity").with_retained_progress(progress)) }
        Ok(RetainedCloneStep::Progress(progress))
    })();
    RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
}

/// ♻️ Returns one empty scoped row page under its exact retained release receipt.
pub fn close_child_projection_page_paid(frame: &mut semio_framework_composition_admission::PagedChildRestoreProjection<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
    let start = effect.performed_work();
    let result = (|| {
        if frame.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())) }
        let bytes = frame.next_release_bytes().ok_or_else(|| ValueError::invariant("child row page still holds a scoped source"))?;
        let demand = RetirementDemand { copy_bytes: semio_framework_composition_admission::PagedChildRestoreProjection::page_release_copy_bytes(), release_bytes: bytes, depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())) }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "child page release work was refused")) }
        frame.release_page(effect.grant().maximum_release_bytes).ok_or_else(|| ValueError::invariant("admitted child page was not released"))?;
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: bytes, ..Default::default() }))
    })();
    RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
}

mod owned_pages {
use super::*;
use semio_framework_composition_admission::OwnedPagedChildRestoreProjection;
/// 🎟️ Admits one lifetime-free identity page under its actual Original allocation marker.
pub fn admit_owned_child_projection_page_paid(frame: &mut OwnedPagedChildRestoreProjection, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
    let start = effect.performed_work();
    let result = (|| {
        if frame.ready() { return Ok(RetainedCloneStep::Complete(Default::default())) }
        let demand = RetirementDemand { copy_bytes: OwnedPagedChildRestoreProjection::page_birth_copy_bytes(), capacity_bytes: OwnedPagedChildRestoreProjection::page_birth_bytes(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())) }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "owned child page allocation work was refused")) }
        *effect.actual() = Some(0);
        let actual = frame.try_admit_page(effect.grant().maximum_capacity_bytes).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "owned child page allocation failed"))?.ok_or_else(|| ValueError::invariant("admitted owned child page was not allocated"))?;
        *effect.actual() = Some(actual);
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
        if actual > effect.grant().maximum_capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "owned child page exceeded its admitted capacity").with_retained_progress(progress)) }
        Ok(RetainedCloneStep::Progress(progress))
    })();
    RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
}

/// ♻️ Clears one interrupted identity page or returns one clean page under its Original effect.
pub fn close_owned_child_projection_page_paid(frame: &mut OwnedPagedChildRestoreProjection, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
    let start = effect.performed_work();
    let result = (|| {
        if frame.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())) }
        if let Some(bytes) = frame.next_discard_copy_bytes() {
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())) }
            if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "owned child page cleanup work was refused")) }
            frame.discard_one_page(effect.grant().maximum_copy_bytes).ok_or_else(|| ValueError::invariant("admitted owned child cleanup did not advance"))?;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
        }
        let bytes = frame.next_release_bytes().ok_or_else(|| ValueError::invariant("owned child page has no releasable backing"))?;
        let demand = RetirementDemand { copy_bytes: OwnedPagedChildRestoreProjection::page_release_copy_bytes(), release_bytes: bytes, depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())) }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "owned child page release work was refused")) }
        frame.release_page(effect.grant().maximum_release_bytes).ok_or_else(|| ValueError::invariant("admitted owned child page was not released"))?;
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: bytes, ..Default::default() }))
    })();
    RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
}

/// 📏️ Quotes a complete lifetime-free identity traversal and selected source-row handoff.
pub fn owned_child_projection_paid_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: OwnedPagedChildRestoreProjection::metered_max_copy_bytes(), depth: 1, ..Default::default() }
}

struct OwnedProjectionReceipt<'a>(&'a mut RetainedCloneProgress);
impl Drop for OwnedProjectionReceipt<'_> {
    fn drop(&mut self) { self.0.copied_items = usize::from(self.0.copied_bytes > 0) }
}

/// 🧵️ Selects one row from this typed snapshot without retaining a source borrow in the page owner.
pub fn child_row_from_snapshot_owned_paged_paid<'a, S: semio_framework_schema_composition::ArtifactCompositionFields>(snapshot: &'a S, index: usize, frame: &mut OwnedPagedChildRestoreProjection, effect: &mut RetainedAllocationEffect<'_>, progress: &mut RetainedCloneProgress) -> RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>, ValueError> {
    let start = effect.performed_work();
    *progress = RetainedCloneProgress::default();
    let mut receipt = OwnedProjectionReceipt(progress);
    let result = (|| {
        let demand = owned_child_projection_paid_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(None) }
        let mut failure = None;
        let selected = frame.select_snapshot(snapshot, index, &mut receipt.0.copied_bytes, |work| {
            match effect.remaining_work_units() {
                Ok(remaining) if remaining < work => false,
                Ok(_) => match effect.performed(work) { Ok(accepted) => accepted, Err(error) => { failure = Some(error); false } },
                Err(error) => { failure = Some(error); false },
            }
        });
        if let Some(error) = failure { return Err(error) }
        match selected {
            Ok((length, _)) if index > length => Err(ValueError::literal(ValueRefusalKind::InvalidValue, "child query index exceeds projection")),
            Ok((_, row)) => Ok(Some(row)),
            Err(semio_framework_composition_admission::MeteredChildRestoreError::WorkDenied) => Ok(None),
            Err(semio_framework_composition_admission::MeteredChildRestoreError::Projection(_)) => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "owned child projection refused the typed snapshot")),
        }
    })();
    drop(receipt);
    RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
}

}

pub use owned_pages::{admit_owned_child_projection_page_paid, child_row_from_snapshot_owned_paged_paid, close_owned_child_projection_page_paid, owned_child_projection_paid_demand};

/// 📏️ Quotes the two inline structural moves of one borrowed child projection.
pub fn child_projection_paid_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: semio_framework_composition_admission::ChildRestoreProjection::metered_max_copy_bytes(), depth: 1, ..Default::default() }
}

/// 🎟️ Projects one declared typed snapshot only through the supplied Original effect.
/// The snapshot callback must use its declared visitor steps; guest interpreter fuel remains a separate bound.
pub fn child_projection_from_snapshot_paid<'a, S: semio_framework_schema_composition::ArtifactCompositionFields>(snapshot: &'a S, effect: &mut RetainedAllocationEffect<'_>, progress: &mut RetainedCloneProgress) -> RetainedWorkOutcome<Option<semio_framework_composition_admission::ChildRestoreProjection<'a>>, ValueError> {
    let start = effect.performed_work();
    *progress = RetainedCloneProgress::default();
    let mut copied = 0;
    let result = (|| {
        let demand = child_projection_paid_demand();
        let structural = u64::try_from(demand.copy_bytes).map_err(|_| ValueError::literal(ValueRefusalKind::WorkLimit, "child projection structural work exceeds u64"))?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < structural { return Ok(None) }
        if !effect.performed(structural)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "child projection structural work was refused")) }
        let mut failure = None;
        let projection = semio_framework_composition_admission::ChildRestoreProjection::from_snapshot_metered(snapshot, &mut copied, |work| {
            match effect.remaining_work_units() {
                Ok(remaining) if remaining < work => false,
                Ok(_) => match effect.performed(work) { Ok(accepted) => accepted, Err(error) => { failure = Some(error); false } },
                Err(error) => { failure = Some(error); false },
            }
        });
        if let Some(error) = failure { return Err(error) }
        match projection {
            Ok(projection) => Ok(Some(projection)),
            Err(semio_framework_composition_admission::MeteredChildRestoreError::WorkDenied) => Ok(None),
            Err(semio_framework_composition_admission::MeteredChildRestoreError::Projection(_)) => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child projection schema refused the typed snapshot")),
        }
    })();
    progress.copied_bytes = copied;
    progress.copied_items = usize::from(copied > 0);
    RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
}

/// 🧺️ Visits a typed source in a caller-resident frame and returns only the selected source row.
pub fn child_row_from_snapshot_scoped_paid<'a, S: semio_framework_schema_composition::ArtifactCompositionFields>(snapshot: &'a S, index: usize, frame: &mut ChildRestoreProjection<'a>, effect: &mut RetainedAllocationEffect<'_>, progress: &mut RetainedCloneProgress) -> RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>, ValueError> {
    let start = effect.performed_work();
    *progress = RetainedCloneProgress::default();
    let mut copied = 0;
    let result = (|| {
        let demand = child_projection_paid_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(None) }
        let selection_bytes = std::mem::size_of::<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>();
        if effect.remaining_work_units()? < selection_bytes as u64 { return Ok(None) }
        if !effect.performed(selection_bytes as u64)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "scoped row selection work was refused")) }
        let mut failure = None;
        let selected = frame.with_snapshot_scoped(snapshot, &mut copied, |work| {
            match effect.remaining_work_units() {
                Ok(remaining) if remaining < work => false,
                Ok(_) => match effect.performed(work) { Ok(accepted) => accepted, Err(error) => { failure = Some(error); false } },
                Err(error) => { failure = Some(error); false },
            }
        }, |projection| if index > projection.len() { Err(()) } else { Ok(projection.get(index)) });
        if matches!(&selected, Ok(Ok(Some(_)))) { copied += selection_bytes; }
        if let Some(error) = failure { return Err(error) }
        match selected {
            Ok(Ok(row)) => Ok(Some(row)),
            Ok(Err(())) => Err(ValueError::literal(ValueRefusalKind::InvalidValue, "child query index exceeds projection")),
            Err(semio_framework_composition_admission::MeteredChildRestoreError::WorkDenied) => Ok(None),
            Err(semio_framework_composition_admission::MeteredChildRestoreError::Projection(_)) => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "scoped child projection refused the typed snapshot")),
        }
    })();
    progress.copied_bytes = copied;
    progress.copied_items = usize::from(copied > 0);
    RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
}

/// 🧺️ Visits a typed source in a caller-resident paged frame and returns only the selected source row.
pub fn child_row_from_snapshot_paged_paid<'a, S: semio_framework_schema_composition::ArtifactCompositionFields>(snapshot: &'a S, index: usize, frame: &mut PagedChildRestoreProjection<'a>, effect: &mut RetainedAllocationEffect<'_>, progress: &mut RetainedCloneProgress) -> RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>, ValueError> {
    let start = effect.performed_work();
    *progress = RetainedCloneProgress::default();
    let mut copied = 0;
    let result = (|| {
        let demand = child_projection_paid_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(None) }
        let selection_bytes = std::mem::size_of::<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>();
        if effect.remaining_work_units()? < selection_bytes as u64 { return Ok(None) }
        if !effect.performed(selection_bytes as u64)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "scoped row selection work was refused")) }
        let mut failure = None;
        let selected = frame.with_snapshot_scoped(snapshot, &mut copied, |work| {
            match effect.remaining_work_units() {
                Ok(remaining) if remaining < work => false,
                Ok(_) => match effect.performed(work) { Ok(accepted) => accepted, Err(error) => { failure = Some(error); false } },
                Err(error) => { failure = Some(error); false },
            }
        }, |projection| if index > projection.len() { Err(()) } else { Ok(projection.get(index)) });
        if matches!(&selected, Ok(Ok(Some(_)))) { copied += selection_bytes; }
        if let Some(error) = failure { return Err(error) }
        match selected {
            Ok(Ok(row)) => Ok(Some(row)),
            Ok(Err(())) => Err(ValueError::literal(ValueRefusalKind::InvalidValue, "child query index exceeds projection")),
            Err(semio_framework_composition_admission::MeteredChildRestoreError::WorkDenied) => Ok(None),
            Err(semio_framework_composition_admission::MeteredChildRestoreError::Projection(_)) => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "scoped child projection refused the typed snapshot")),
        }
    })();
    progress.copied_bytes = copied;
    progress.copied_items = usize::from(copied > 0);
    RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
}

/// 📦️ An inline row with the same six UTF-8 fields as its typed source and no heap owner.
pub struct InlineChildRow { bytes: [u8; ROW_BYTES], ends: [u16; FIELD_COUNT] }
impl InlineChildRow {
    fn from_fields(slot: &str, fields: semio_framework_schema_composition::ChildRefFields<'_>) -> Self {
        let mut row = Self { bytes: [0; ROW_BYTES], ends: [0; FIELD_COUNT] };
        let mut end = 0;
        for (index, value) in [slot, fields.child_id, fields.artifact_id, fields.artifact_kind, fields.standard, fields.subset].iter().enumerate() {
            let next = end + value.len();
            row.bytes[end..next].copy_from_slice(value.as_bytes());
            end = next;
            row.ends[index] = end as u16;
        }
        row
    }
    /// 🔤️ Borrows slot, child, artifact, kind, standard and subset in that order.
    pub fn fields(&self) -> [&str; FIELD_COUNT] {
        let mut start = 0;
        std::array::from_fn(|index| {
            let end = usize::from(self.ends[index]);
            let value = std::str::from_utf8(&self.bytes[start..end]).expect("validated child text");
            start = end;
            value
        })
    }
    /// 🪪️ Compares the complete row with one exact position of the current typed projection.
    pub fn matches_projection(&self, projection: &semio_framework_composition_admission::ChildRestoreProjection<'_>, index: usize) -> bool {
        projection.get(index).is_some_and(|(slot, fields)| self.fields() == [slot, fields.child_id, fields.artifact_id, fields.artifact_kind, fields.standard, fields.subset])
    }
}

/// 🧺️ A preborn in-place row recipient; staged bytes stay private until source revalidation.
pub struct InlineChildRowSlot { row: InlineChildRow, state: u8 }
impl InlineChildRowSlot {
    /// 🌱️ An empty fixed slot to place in the caller's already admitted owner.
    pub const fn empty() -> Self { Self { row: InlineChildRow { bytes: [0; ROW_BYTES], ends: [0; FIELD_COUNT] }, state: 0 } }
    /// 👁️ Lends only a source-validated row.
    pub fn row(&self) -> Option<&InlineChildRow> { (self.state == 2).then_some(&self.row) }
    /// 🏁️ Whether no staged or published row remains.
    pub fn terminal_is_empty(&self) -> bool { self.state == 0 }
    /// 📏️ Quotes the exact retained row cleanup before an Original retirement turn.
    pub fn clear_demand(&self) -> Option<RetirementDemand> {
        (self.state != 0).then(|| RetirementDemand { copy_bytes: usize::from(self.row.ends[FIELD_COUNT - 1]) + std::mem::size_of::<[u16; FIELD_COUNT]>() + 1, depth: 1, ..Default::default() })
    }
    /// 📤️ Publishes a staged row after its owner has revalidated the same source.
    pub fn publish_staged(&mut self) -> Result<(), ValueError> {
        if self.state != 1 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child row slot is not staged")) }
        self.state = 2;
        Ok(())
    }
    /// 🧹️ Clears the used fixed bytes and metadata only under their explicit effect.
    pub fn clear(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
        let start = effect.performed_work();
        let result = (|| {
            if self.state == 0 { return Ok(RetainedCloneProgress::default()) }
            let used = usize::from(self.row.ends[FIELD_COUNT - 1]);
            let demand = self.clear_demand().expect("occupied row has a cleanup demand");
            let bytes = demand.copy_bytes;
            let work = u64::try_from(bytes).map_err(|_| ValueError::literal(ValueRefusalKind::WorkLimit, "child row clear work exceeds u64"))?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneProgress::default()) }
            if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "child row clear work was refused")) }
            self.row.bytes[..used].fill(0);
            self.row.ends.fill(0);
            self.state = 0;
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
    }
}
impl Drop for InlineChildRowSlot {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "child row slot requires paid clear") }
}

/// 📍️ One paid indexed query has no row, has completed, or transferred exactly one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChildRowQueryStep { Pending, End, Ready }

/// 🎟️ Copies at most one exact projection row after its aggregate structural and field grant.
/// The query owner still revalidates the original Store issuer and parent before publishing output.
pub fn child_row_from_projection_paid(projection: &ChildRestoreProjection<'_>, index: usize, projection_copy_bytes: usize, output: &mut InlineChildRowSlot, effect: &mut RetainedAllocationEffect<'_>, progress: &mut RetainedCloneProgress) -> RetainedWorkOutcome<ChildRowQueryStep, ValueError> {
    let start = effect.performed_work();
    let result = (|| {
        if !output.terminal_is_empty() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query output is occupied")) }
        if index > projection.len() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "child query index exceeds projection")) }
        let Some((slot, fields)) = projection.get(index) else { return Ok(ChildRowQueryStep::End) };
        copy_child_row_fields_paid(slot, fields, projection_copy_bytes, output, effect, progress).result
    })();
    RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
}

/// 📥️ Copies one row borrowed from a completed scoped projection into the existing row slot.
pub fn copy_child_row_fields_paid(slot: &str, fields: semio_framework_schema_composition::ChildRefFields<'_>, projection_copy_bytes: usize, output: &mut InlineChildRowSlot, effect: &mut RetainedAllocationEffect<'_>, progress: &mut RetainedCloneProgress) -> RetainedWorkOutcome<ChildRowQueryStep, ValueError> {
    let start = effect.performed_work();
    let result = (|| {
        if !output.terminal_is_empty() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query output is occupied")) }
        let values = [slot, fields.child_id, fields.artifact_id, fields.artifact_kind, fields.standard, fields.subset];
        if values.iter().any(|value| value.is_empty() || value.len() > semio_framework_composition_admission::CHILD_RESTORE_MAXIMUM_FIELD_BYTES) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "child query field exceeds its bound")) }
        let bytes = values.iter().map(|value| value.len()).sum::<usize>();
        let row_work = bytes + std::mem::size_of::<[u16; FIELD_COUNT]>() + 2;
        let total_copy = projection_copy_bytes.checked_add(row_work).ok_or_else(|| ValueError::literal(ValueRefusalKind::WorkLimit, "child query copy demand overflow"))?;
        let demand = RetirementDemand { copy_bytes: total_copy, depth: 1, ..Default::default() };
        let work = u64::try_from(row_work).map_err(|_| ValueError::literal(ValueRefusalKind::WorkLimit, "child query row work exceeds u64"))?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(ChildRowQueryStep::Pending) }
        if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "child query row work was refused")) }
        let mut end = 0;
        for (index, value) in values.iter().enumerate() {
            let next = end + value.len();
            output.row.bytes[end..next].copy_from_slice(value.as_bytes());
            end = next;
            output.row.ends[index] = end as u16;
        }
        output.state = 1;
        progress.copied_bytes += row_work - 1;
        progress.copied_items = 1;
        Ok(ChildRowQueryStep::Ready)
    })();
    RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
}

/// 🧵️ Holds at most one row while its cursor borrows the original typed projection.
/// The enclosing query retains and revalidates the Store read before each copy and handoff.
pub struct InlineChildRowRecipient<'p, 'a> { cursor: ChildRestoreCursor<'p, 'a>, row: Option<InlineChildRow> }
impl<'p, 'a> InlineChildRowRecipient<'p, 'a> {
    /// 🌱️ Binds the recipient to this exact borrowed projection without allocating.
    pub fn new(cursor: ChildRestoreCursor<'p, 'a>) -> Self { Self { cursor, row: None } }
    /// 📏️ Quotes the next inline construction and field copy, or no further row.
    pub fn next_demand(&self) -> Option<RetirementDemand> {
        if self.row.is_some() { return None }
        self.cursor.next_copy_bytes().map(|bytes| RetirementDemand { copy_bytes: 2 * std::mem::size_of::<InlineChildRow>() + bytes, depth: 1, ..Default::default() })
    }
    /// 📏️ Quotes the structural move needed for the pending row handoff or clear.
    pub fn handoff_demand(&self) -> Option<RetirementDemand> {
        self.row.as_ref().map(|_| RetirementDemand { copy_bytes: std::mem::size_of::<InlineChildRow>(), depth: 1, ..Default::default() })
    }
    /// 👁️ Borrows the one owned row without handing it off.
    pub fn row(&self) -> Option<&InlineChildRow> { self.row.as_ref() }
    /// 📥️ Copies one validated row only after the actual effect admits all copy and work.
    pub fn receive(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let start = effect.performed_work();
        let result = (|| {
            if self.row.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child row recipient is occupied")) }
            let Some(demand) = self.next_demand() else { return Ok(RetainedCloneStep::Complete(Default::default())) };
            let bytes = self.cursor.next_copy_bytes().expect("quoted row remains present");
            let work = u64::try_from(demand.copy_bytes).map_err(|_| ValueError::literal(ValueRefusalKind::WorkLimit, "child row work exceeds u64"))?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())) }
            if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "child row copy exceeded its work grant")) }
            let advanced = self.cursor.advance(bytes, |slot, fields| {
                self.row = Some(InlineChildRow::from_fields(slot, fields));
                Ok::<(), ValueError>(())
            })?;
            if !advanced { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "quoted child row disappeared")) }
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
    }
    /// 📤️ Transfers the one inline row only after its complete structural move is paid.
    pub fn take(&mut self, output: &mut Option<InlineChildRow>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
        let start = effect.performed_work();
        let result = (|| {
            if output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child row output is occupied")) }
            if self.row.is_none() { return Ok(RetainedCloneProgress::default()) }
            let demand = self.handoff_demand().expect("pending row has a handoff quote");
            let bytes = demand.copy_bytes;
            let work = u64::try_from(bytes).map_err(|_| ValueError::literal(ValueRefusalKind::WorkLimit, "child row work exceeds u64"))?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneProgress::default()) }
            if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "child row handoff exceeded its work grant")) }
            *output = self.row.take();
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
    }
    /// ♻️ Clears a retained inline row under the same structural move and work grant.
    pub fn clear(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
        let mut discarded = None;
        self.take(&mut discarded, effect)
    }
    /// 🏁️ True when no inline row remains in this recipient.
    pub fn terminal_is_empty(&self) -> bool { self.row.is_none() }
}
impl Drop for InlineChildRowRecipient<'_, '_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "child row requires paid handoff or clear") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_schema_composition::{ArtifactCompositionFields, ChildRefFields, ChildRefVisitor, ChildSlotSelection, ChildSlotSpec};
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
    use semio_framework_value_testing_effect_bank::{EffectBank, Wallet};

    struct Parent;
    impl ArtifactCompositionFields for Parent {
        fn child_slots() -> &'static [ChildSlotSpec] { &[ChildSlotSpec { name: "members", selection: ChildSlotSelection::ArtifactKind("s.test.member"), many: true }] }
        fn visit_child_refs<'a, V: ChildRefVisitor<'a>>(&'a self, visitor: &mut V) -> Result<(), V::Error> {
            visitor.step()?;
            visitor.child("members", ChildRefFields { child_id: "child", artifact_id: "artifact", artifact_kind: "s.test.member", standard: "v1", subset: "all" })
        }
    }
    fn bank() -> EffectBank { EffectBank::new(Wallet::from_profile(&serde_json::json!({"items":100,"copyBytes":100000,"capacityBytes":100000,"releaseBytes":100000,"depth":100,"fuel":1000000000}))) }
    fn run<R>(bank: &mut EffectBank, grant: RetainedCloneGrant, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> R {
        let mut output = None;
        let (poll, _) = bank.run::<(), ()>(grant, 100000, |effect| {
            output = Some(operation(effect));
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(()), work: effect.performed_work() })
        });
        assert!(matches!(poll, RetainedWorkPoll::Complete(_)));
        let _ = bank.take_admitted();
        output.unwrap()
    }
    #[test]
    fn child_projection_effect_denial_and_paid_retry_preserve_typed_source() {
        let parent = Parent;
        let mut bank = bank();
        let demand = child_projection_paid_demand();
        let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes - 1, maximum_depth: demand.depth, ..Default::default() };
        let paid = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
        let mut denied_progress = RetainedCloneProgress::default();
        let refused = run(&mut bank, denied, |effect| child_projection_from_snapshot_paid(&parent, effect, &mut denied_progress));
        assert_eq!(denied_progress, RetainedCloneProgress::default());
        bank.post(denied_progress, denied, (0, 0));
        assert_eq!(refused.work, 0);
        assert!(refused.result.unwrap().is_none());
        let mut limited = None;
        let mut partial_progress = RetainedCloneProgress::default();
        let partial_fuel = (demand.copy_bytes + std::mem::size_of::<ChildRestoreProjection<'_>>() + 100) as u64;
        let (poll, _) = bank.run::<(), ()>(paid, partial_fuel, |effect| {
            limited = Some(child_projection_from_snapshot_paid(&parent, effect, &mut partial_progress));
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(()), work: effect.performed_work() })
        });
        assert!(matches!(poll, RetainedWorkPoll::Complete(_)));
        let _ = bank.take_admitted();
        bank.post(partial_progress, paid, (0, 0));
        let limited = limited.unwrap();
        assert!(limited.work > demand.copy_bytes as u128);
        assert!(limited.result.unwrap().is_none());
        assert!(partial_progress.copied_bytes > 0);
        let mut accepted_progress = RetainedCloneProgress::default();
        let accepted = run(&mut bank, paid, |effect| child_projection_from_snapshot_paid(&parent, effect, &mut accepted_progress));
        assert!(accepted_progress.copied_bytes > partial_progress.copied_bytes);
        assert!(accepted_progress.copied_bytes <= demand.copy_bytes);
        bank.post(accepted_progress, paid, (0, 0));
        assert!(accepted.work > demand.copy_bytes as u128);
        let projection = accepted.result.unwrap().expect("funded typed projection");
        let (slot, fields) = projection.get(0).expect("first source row");
        assert_eq!([slot, fields.child_id, fields.artifact_id, fields.artifact_kind, fields.standard, fields.subset], ["members", "child", "artifact", "s.test.member", "v1", "all"]);
    }

    #[test]
    fn owned_paged_selector_retries_after_denial_and_retires_each_page() {
        use semio_framework_composition_admission::OwnedPagedChildRestoreProjection;

        struct Two;
        impl ArtifactCompositionFields for Two {
            fn child_slots() -> &'static [ChildSlotSpec] { &[ChildSlotSpec { name: "members", selection: ChildSlotSelection::ArtifactKind("s.test.member"), many: true }] }
            fn visit_child_refs<'a, V: ChildRefVisitor<'a>>(&'a self, visitor: &mut V) -> Result<(), V::Error> {
                visitor.step()?; visitor.child("members", ChildRefFields { child_id: "child-one", artifact_id: "artifact-one", artifact_kind: "s.test.member", standard: "v1", subset: "all" })?;
                visitor.step()?; visitor.child("members", ChildRefFields { child_id: "child-two", artifact_id: "artifact-two", artifact_kind: "s.test.member", standard: "v1", subset: "all" })
            }
        }
        let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🧬️schema/🧩️composition/📥️admission/🧪️tests/🧺️owned-pages.json")).unwrap();
        let mut frame = OwnedPagedChildRestoreProjection::empty();
        let mut bank = bank();
        let demand = owned_child_projection_paid_demand();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: OwnedPagedChildRestoreProjection::page_birth_bytes(), maximum_release_bytes: OwnedPagedChildRestoreProjection::page_birth_bytes(), maximum_depth: 1 };
        for _ in 0..law["pageCount"].as_u64().unwrap() {
            let loan = bank.wallet().within(grant);
            let (poll, actual) = bank.run(loan, 100000, |effect| RetainedWorkPoll::Complete(admit_owned_child_projection_page_paid(&mut frame, effect)));
            let RetainedWorkPoll::Complete(turn) = poll else { panic!("synchronous owned page") };
            let progress = turn.result.unwrap().progress(); assert_eq!(actual, Some(progress.retained_capacity_bytes));
            let _ = bank.take_admitted(); bank.post(progress, loan, (progress.retained_capacity_bytes, 0));
        }
        let source = Two;
        let index = law["selectedIndex"].as_u64().unwrap() as usize;
        let loan = bank.wallet().within(grant);
        let mut progress = RetainedCloneProgress::default();
        let (poll, _) = bank.run(loan, 256, |effect| RetainedWorkPoll::Complete(child_row_from_snapshot_owned_paged_paid(&source, index, &mut frame, effect, &mut progress)));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("synchronous denied selection") };
        assert_eq!(if turn.result.unwrap().is_none() { "pending" } else { "ready" }, law["denied"].as_str().unwrap());
        assert!(frame.source_is_empty()); let _ = bank.take_admitted(); bank.post(progress, loan, (0, 0));
        let loan = bank.wallet().within(grant); let mut progress = RetainedCloneProgress::default();
        let (poll, _) = bank.run(loan, 100000, |effect| RetainedWorkPoll::Complete(child_row_from_snapshot_owned_paged_paid(&source, index, &mut frame, effect, &mut progress)));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("synchronous owned selection") };
        let (slot, fields) = turn.result.unwrap().unwrap().unwrap();
        assert_eq!(slot, "members"); assert_eq!(fields.child_id, law["expectedChild"].as_str().unwrap()); assert_eq!(fields.artifact_id, law["expectedArtifact"].as_str().unwrap());
        assert!(frame.source_is_empty()); let _ = bank.take_admitted(); bank.post(progress, loan, (0, 0));
        while !frame.terminal_is_empty() {
            let loan = bank.wallet().within(grant);
            let (poll, _) = bank.run(loan, 100000, |effect| RetainedWorkPoll::Complete(close_owned_child_projection_page_paid(&mut frame, effect)));
            let RetainedWorkPoll::Complete(turn) = poll else { panic!("synchronous owned page retirement") };
            let progress = turn.result.unwrap().progress(); let _ = bank.take_admitted(); bank.post(progress, loan, (0, progress.released_bytes));
        }
    }

    #[test]
    fn paged_selector_keeps_exact_typed_row_until_paid_retirement() {
        let parent = Parent;
        let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🧬️schema/🧩️composition/📥️admission/🧪️tests/🧺️pages-law.json")).unwrap();
        let mut frame = PagedChildRestoreProjection::empty();
        let mut bank = bank();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: child_projection_paid_demand().copy_bytes + 2048, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 1 };
        for _ in 0..law["pageCount"].as_u64().unwrap() {
            let loan = bank.wallet().within(grant);
            let (poll, actual) = bank.run(loan, 100000, |effect| RetainedWorkPoll::Complete(admit_child_projection_page_paid(&mut frame, effect)));
            let RetainedWorkPoll::Complete(turn) = poll else { panic!("synchronous page") };
            let progress = turn.result.unwrap().progress();
            assert_eq!(actual, Some(progress.retained_capacity_bytes));
            let _ = bank.take_admitted();
            bank.post(progress, loan, (progress.retained_capacity_bytes, 0));
        }
        let loan = bank.wallet().within(grant);
        let mut projection_progress = RetainedCloneProgress::default();
        let (poll, _) = bank.run(loan, 100000, |effect| RetainedWorkPoll::Complete(child_row_from_snapshot_paged_paid(&parent, 0, &mut frame, effect, &mut projection_progress)));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("synchronous selection") };
        let (slot, fields) = turn.result.unwrap().unwrap().unwrap();
        assert_eq!(serde_json::to_value([slot, fields.child_id, fields.artifact_id, fields.artifact_kind, fields.standard, fields.subset]).unwrap(), law["row"]);
        assert!(projection_progress.copied_bytes > 0);
        let _ = bank.take_admitted();
        bank.post(projection_progress, loan, (0, 0));
        let mut output = InlineChildRowSlot::empty();
        let mut row_progress = RetainedCloneProgress::default();
        let loan = bank.wallet().within(grant);
        let (poll, _) = bank.run(loan, 100000, |effect| RetainedWorkPoll::Complete(copy_child_row_fields_paid(slot, fields, child_projection_paid_demand().copy_bytes, &mut output, effect, &mut row_progress)));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("synchronous row copy") };
        assert_eq!(turn.result.unwrap(), ChildRowQueryStep::Ready);
        assert!(output.row().is_none());
        let _ = bank.take_admitted();
        bank.post(row_progress, loan, (0, 0));
        let loan = bank.wallet().within(grant);
        let (poll, _) = bank.run(loan, 100000, |effect| RetainedWorkPoll::Complete(output.clear(effect)));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("synchronous row cleanup") };
        let progress = turn.result.unwrap();
        let _ = bank.take_admitted();
        bank.post(progress, loan, (0, 0));
        assert!(output.terminal_is_empty());
        while !frame.terminal_is_empty() {
            let loan = bank.wallet().within(grant);
            let (poll, _) = bank.run(loan, 100000, |effect| RetainedWorkPoll::Complete(close_child_projection_page_paid(&mut frame, effect)));
            let RetainedWorkPoll::Complete(turn) = poll else { panic!("synchronous page cleanup") };
            let progress = turn.result.unwrap().progress();
            let _ = bank.take_admitted();
            bank.post(progress, loan, (0, progress.released_bytes));
        }
    }

    #[test]
    fn paged_child_projection_effect_denial_and_paid_close() {
        let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🧬️schema/🧩️composition/📥️admission/🧪️tests/🧺️pages-law.json")).unwrap();
        let mut frame = semio_framework_composition_admission::PagedChildRestoreProjection::empty();
        let mut bank = bank();
        let bytes = semio_framework_composition_admission::PagedChildRestoreProjection::page_birth_bytes();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 1 };
        let denied = RetainedCloneGrant { maximum_capacity_bytes: bytes - 1, ..grant };
        let (turn, actual) = bank.run(denied, 10, |effect| RetainedWorkPoll::Complete(admit_child_projection_page_paid(&mut frame, effect)));
        assert_eq!(actual, None);
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("synchronous denied page") };
        assert_eq!(turn.result.unwrap().progress(), Default::default());
        assert_eq!(if !frame.ready() { "pending" } else { "ready" }, law["underfunded"].as_str().unwrap());
        let _ = bank.take_admitted();
        for _ in 0..law["pageCount"].as_u64().unwrap() {
            let (turn, actual) = bank.run(grant, 10, |effect| RetainedWorkPoll::Complete(admit_child_projection_page_paid(&mut frame, effect)));
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("synchronous page") };
            let progress = turn.result.unwrap().progress();
            assert_eq!(actual, Some(progress.retained_capacity_bytes));
            let _ = bank.take_admitted();
            bank.post(progress, grant, (progress.retained_capacity_bytes, 0));
        }
        assert_eq!(if frame.ready() { "ready" } else { "pending" }, law["full"].as_str().unwrap());
        while !frame.terminal_is_empty() {
            let bytes = frame.next_release_bytes().unwrap();
            let denied = RetainedCloneGrant { maximum_release_bytes: bytes - 1, ..grant };
            let (turn, _) = bank.run(denied, 10, |effect| RetainedWorkPoll::Complete(close_child_projection_page_paid(&mut frame, effect)));
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("synchronous denied close") };
            assert_eq!(turn.result.unwrap().progress(), Default::default());
            let _ = bank.take_admitted();
            let (turn, _) = bank.run(grant, 10, |effect| RetainedWorkPoll::Complete(close_child_projection_page_paid(&mut frame, effect)));
            let RetainedWorkPoll::Complete(turn) = turn else { panic!("synchronous paid close") };
            let progress = turn.result.unwrap().progress();
            assert_eq!(progress.released_bytes, bytes);
            let _ = bank.take_admitted();
            bank.post(progress, grant, (0, bytes));
        }
        assert_eq!(if frame.terminal_is_empty() { "empty" } else { "retained" }, law["released"].as_str().unwrap());
    }

    #[test]
    fn child_row_query_neutral_cases_preserve_output_on_refusal() {
        let parent = Parent;
        let projection = semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(&parent).unwrap();
        let law: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/📋️child-row/📋️row-query.json")).unwrap();
        let mut bank = bank();
        for case in law["cases"].as_array().unwrap() {
            let funded = case["funded"].as_bool().unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: if funded { 100_000 } else { 0 }, maximum_depth: 1, ..Default::default() };
            let mut output = InlineChildRowSlot::empty();
            let placement = &output.row as *const InlineChildRow;
            let turn = run(&mut bank, grant, |effect| child_row_from_projection_paid(&projection, case["index"].as_u64().unwrap() as usize, child_projection_paid_demand().copy_bytes, &mut output, effect, &mut RetainedCloneProgress::default()));
            let actual = match turn.result { Ok(ChildRowQueryStep::Pending) => "pending", Ok(ChildRowQueryStep::End) => "end", Ok(ChildRowQueryStep::Ready) => "ready", Err(_) => "refused" };
            assert_eq!(actual, case["result"].as_str().unwrap(), "{}", case["id"]);
            if actual == "ready" {
                assert_eq!(output.row().is_some(), law["lifecycle"]["stagedReadable"].as_bool().unwrap());
                output.publish_staged().unwrap();
                assert_eq!(output.row().is_some(), law["lifecycle"]["publishedReadable"].as_bool().unwrap());
                assert_eq!(std::ptr::eq(output.row().unwrap(), placement), law["lifecycle"]["samePlacement"].as_bool().unwrap());
                assert_eq!(output.row().unwrap().fields(), ["members", "child", "artifact", "s.test.member", "v1", "all"]);
                let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_depth: 1, ..Default::default() };
                let clear = run(&mut bank, denied, |effect| output.clear(effect));
                assert_eq!(clear.work, 0);
                assert_eq!(!output.terminal_is_empty(), law["lifecycle"]["deniedClearRetains"].as_bool().unwrap());
                let clear = run(&mut bank, grant, |effect| output.clear(effect));
                assert_eq!(clear.result.unwrap().copied_items, 1);
                assert_eq!(output.terminal_is_empty(), law["lifecycle"]["paidClearEmpty"].as_bool().unwrap());
            }
            assert!(output.terminal_is_empty());
        }
    }

    #[test]
    fn inline_row_denial_retry_refusal_and_paid_handoff() {
        let parent = Parent;
        let projection = semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(&parent).unwrap();
        let mut recipient = InlineChildRowRecipient::new(projection.cursor());
        let mut bank = bank();
        let demand = recipient.next_demand().unwrap();
        let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes - 1, maximum_depth: demand.depth, ..Default::default() };
        let accepted = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
        let turn = run(&mut bank, denied, |effect| recipient.receive(effect));
        assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap().progress(), Default::default()); assert!(recipient.row().is_none());
        let turn = run(&mut bank, accepted, |effect| recipient.receive(effect));
        assert_eq!(turn.work, demand.copy_bytes as u128); assert_eq!(turn.result.unwrap().progress().copied_bytes, demand.copy_bytes);
        assert_eq!(recipient.row().unwrap().fields(), ["members", "child", "artifact", "s.test.member", "v1", "all"]);
        let refused = run(&mut bank, accepted, |effect| recipient.receive(effect));
        assert!(refused.result.is_err()); assert_eq!(refused.work, 0);
        let mut output = None;
        let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<InlineChildRow>() - 1, maximum_depth: 1, ..Default::default() };
        let turn = run(&mut bank, denied, |effect| recipient.take(&mut output, effect));
        assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), Default::default()); assert!(output.is_none());
        let turn = run(&mut bank, accepted, |effect| recipient.take(&mut output, effect));
        assert_eq!(turn.work, std::mem::size_of::<InlineChildRow>() as u128); assert_eq!(turn.result.unwrap().copied_items, 1);
        assert_eq!(output.as_ref().unwrap().fields(), ["members", "child", "artifact", "s.test.member", "v1", "all"]);
        let oracle = serde_json::json!(["members", "child", "artifact", "s.test.member", "v1", "all"]);
        assert_eq!(serde_json::to_value(output.as_ref().unwrap().fields()).unwrap(), oracle);
        let row = output.as_mut().unwrap();
        assert!(row.matches_projection(&projection, 0));
        assert!(!row.matches_projection(&projection, 1));
        for field in 0..FIELD_COUNT {
            let start = if field == 0 { 0 } else { usize::from(row.ends[field - 1]) };
            row.bytes[start] ^= 1;
            assert!(!row.matches_projection(&projection, 0), "field {field} must match exactly");
            row.bytes[start] ^= 1;
        }
        assert!(row.matches_projection(&projection, 0));
        assert!(recipient.terminal_is_empty()); assert!(recipient.next_demand().is_none());
    }
    #[test]
    fn inline_row_clear_preserves_ownership_until_funded() {
        let parent = Parent;
        let projection = semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(&parent).unwrap();
        let mut recipient = InlineChildRowRecipient::new(projection.cursor());
        let mut bank = bank();
        let demand = recipient.next_demand().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
        run(&mut bank, grant, |effect| recipient.receive(effect)).result.unwrap();
        let denied = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: demand.copy_bytes, maximum_depth: 1, ..Default::default() };
        let turn = run(&mut bank, denied, |effect| recipient.clear(effect));
        assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), Default::default()); assert!(recipient.row().is_some());
        let turn = run(&mut bank, grant, |effect| recipient.clear(effect));
        assert_eq!(turn.work, std::mem::size_of::<InlineChildRow>() as u128); assert_eq!(turn.result.unwrap().copied_items, 1);
        assert!(recipient.terminal_is_empty());
    }

}
