//! ↩ Paid staging of the exact inverse from the Store's admitted numeric diff.
use semio_s_artifact_stdio_xlsx_base_retained_insert::{ScalarInverseBacking, ScalarInverseCursor, ScalarInverseParts, ScalarInverseRevision, ScalarInverseTarget, ScalarNumericInverseSources, ScalarNumericMutationSource, ScalarNumericPreparation, close_scalar_inverse_parts, scalar_inverse_parts_close_demand};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::XlsxSnapshot};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use std::mem::{size_of, take};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Target, Cursor, Revision, Path, Namespace, LocalName, Token, Coordinates, Backing, Transfer, Frame, Ready, Closed }

/// 🧳 Retains every partially staged inverse field until it transfers into the mutation or retires.
pub struct ScalarInverseDrive<T> {
    phase: Phase,
    target: Option<ScalarInverseTarget>,
    cursor: Option<ScalarInverseCursor>,
    revision: Option<ScalarInverseRevision>,
    parts: ScalarInverseParts<T>,
    backing: ScalarInverseBacking<T>,
}

impl<T> Default for ScalarInverseDrive<T> {
    fn default() -> Self {
        Self {
            phase: Phase::Target, target: None, cursor: None, revision: None, backing: Default::default(),
            parts: ScalarInverseParts {
                part_path: None, node_path: Vec::new(), namespace: None, local_name: None, revision: None, rows: Vec::new(),
            },
        }
    }
}

impl<T> ScalarInverseDrive<T> {
    /// ✅ Reports when the exact inverse was transferred to the caller's typed result slot.
    pub fn ready(&self) -> bool { self.phase == Phase::Ready }

    /// 📏 Quotes the next bounded inverse action against the original mutation.
    pub fn demand<M: ScalarNumericMutationSource>(&self, mutation: RetainedCloneRef<'_, M>, frame: RetirementDemand) -> Result<(RetirementDemand, u64), ValueError> {
        use Phase::*;
        let (mut child, work) = match self.phase {
            Target => (ScalarInverseTarget::receive_demand(), 8),
            Cursor => (ScalarInverseCursor::receive_demand(), 1),
            Revision => ScalarInverseCursor::next_demand()?,
            Path | Namespace | LocalName | Token => {
                let (address, _, _) = mutation.get().scalar_numeric_fields().ok_or_else(fault)?;
                let digits = self.digits()?;
                let (original, existing) = match self.phase {
                    Path => (address.worksheet.part_path.as_str(), &self.parts.part_path),
                    Namespace => (address.worksheet.namespace_uri.as_str(), &self.parts.namespace),
                    LocalName => ("c", &self.parts.local_name),
                    Token => (std::str::from_utf8(&digits).expect("ASCII hexadecimal"), &self.parts.revision),
                    _ => unreachable!(),
                };
                (text_demand(original, existing)?, 1)
            }
            Coordinates => (RetirementDemand { capacity_bytes: 3 * size_of::<usize>(), ..fixed(size_of::<Vec<usize>>() + 3 * size_of::<usize>()) }, 4),
            Backing => (self.backing.next_demand().ok_or_else(fault)?, 1),
            Transfer => (ScalarInverseBacking::<T>::transfer_demand(), 1),
            Frame => (frame, 32),
            Ready | Closed => return Err(fault()),
        };
        let (references, projection_work) = ScalarNumericPreparation::inverse_projection_quote()?;
        child.copy_bytes = child.copy_bytes.checked_add(references.copy_bytes)
            .and_then(|bytes| bytes.checked_add(size_of::<Phase>()+size_of::<Option<ScalarInverseRevision>>() ))
            .ok_or_else(fault)?;
        child.depth = child.depth.max(references.depth);
        Ok((child, projection_work.checked_add(work).ok_or_else(fault)?))
    }

    /// 🛠 Projects the exact Store-owned sources and advances one staged inverse action.
    pub fn advance<M: ScalarNumericMutationSource>(
        &mut self, preparation: &ScalarNumericPreparation, mutation: RetainedCloneRef<'_, M>,
        snapshot: RetainedCloneRef<'_, XlsxSnapshot>, diff: RetainedCloneRef<'_, XlsxDiff>,
        frame: RetirementDemand, effect: &mut RetainedAllocationEffect<'_>,
        frame_into: impl FnOnce(&ScalarInverseRevision, &ScalarNumericInverseSources<'_, '_, '_>, &mut ScalarInverseParts<T>, &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>,
    ) -> RetainedWorkOutcome<RetainedCloneStep> {
        let before = effect.performed_work();
        let result = (|| {
            let (demand, work) = self.demand(mutation, frame)?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let sources = preparation.inverse_sources(mutation, snapshot, diff, effect).result?.ok_or_else(fault)?;
            let previous = self.phase;
            let turn = self.advance_child(preparation, &sources, effect, frame_into);
            let mut receipt = turn.map_err(|error| {
                let total = sources.progress.saturating_add(error.retained_progress());
                error.with_retained_progress(total)
            })?.progress().checked_add(sources.progress)?;
            if self.phase != previous {
                receipt.copied_bytes += size_of::<Phase>();
            }
            Ok(if self.ready() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn advance_child(
        &mut self, preparation: &ScalarNumericPreparation, sources: &ScalarNumericInverseSources<'_, '_, '_>,
        effect: &mut RetainedAllocationEffect<'_>,
        frame_into: impl FnOnce(&ScalarInverseRevision, &ScalarNumericInverseSources<'_, '_, '_>, &mut ScalarInverseParts<T>, &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>,
    ) -> Result<RetainedCloneStep, ValueError> {
        use Phase::*;
        let (next, mut step) = match self.phase {
            Target => {
                let vacancy = preparation.inverse_vacancy()?;
                let step = if sources.binding.unanchor_successor(sources.root, sources.address).is_some() {
                    ScalarInverseTarget::receive_with_unanchor(vacancy, &sources.binding, sources.root, sources.address, sources.inserted, &mut self.target, effect)?
                } else {
                    ScalarInverseTarget::receive(vacancy, sources.root, sources.inserted, &mut self.target, effect)?
                };
                (Cursor, step)
            },
            Cursor => (Revision, ScalarInverseCursor::receive(self.target.ok_or_else(fault)?, &mut self.cursor, effect)?),
            Revision => {
                let cursor = self.cursor.as_mut().ok_or_else(fault)?;
                let step = cursor.advance(sources.root, sources.inserted, ScalarInverseCursor::advance_work() as usize, effect).result?;
                if matches!(step, RetainedCloneStep::Complete(_)) {
                    self.revision = Some(cursor.revision(sources.root, sources.inserted).ok_or_else(fault)?);
                    let mut recorded = step.progress();
                    recorded.copied_bytes += size_of::<Option<ScalarInverseRevision>>();
                    (Path, RetainedCloneStep::Complete(recorded))
                } else { (Path, step) }
            }
            Path => (Namespace, stage_text(&sources.address.get().worksheet.part_path, &mut self.parts.part_path, effect)?),
            Namespace => (LocalName, stage_text(&sources.address.get().worksheet.namespace_uri, &mut self.parts.namespace, effect)?),
            LocalName => (Token, stage_text("c", &mut self.parts.local_name, effect)?),
            Token => {
                let digits = self.digits()?;
                (Coordinates, stage_text(std::str::from_utf8(&digits).expect("ASCII hexadecimal"), &mut self.parts.revision, effect)?)
            }
            Coordinates => {
                if self.parts.node_path.capacity() != 0 { return Err(fault()); }
                let requested = 3 * size_of::<usize>();
                let path = self.revision.as_ref().ok_or_else(fault)?.inverse_inputs().0;
                let mark = reserve(requested, size_of::<Vec<usize>>(), effect, |units| {
                    let allocated = self.parts.node_path.try_reserve_exact(units / size_of::<usize>()).is_ok();
                    (allocated, self.parts.node_path.capacity() * size_of::<usize>())
                })?;
                if !effect.performed(3)? { return Err(fault().with_retained_progress(mark)); }
                self.parts.node_path.extend_from_slice(&path);
                (Backing, RetainedCloneStep::Complete(mark.checked_add(progress(fixed(requested), 0))?))
            }
            Backing => (Transfer, self.backing.advance(effect)?),
            Transfer => (Frame, self.backing.transfer(&mut self.parts, effect)?),
            Frame => (Ready, frame_into(self.revision.as_ref().ok_or_else(fault)?, sources, &mut self.parts, effect)?),
            Ready | Closed => return Err(fault()),
        };
        if matches!(step, RetainedCloneStep::Complete(_)) {
            self.phase = next;
            step = RetainedCloneStep::Progress(step.progress());
        }
        Ok(step)
    }

    fn digits(&self) -> Result<[u8; 16], ValueError> {
        let hash = self.revision.as_ref().ok_or_else(fault)?.inverse_inputs().2;
        let alphabet = b"0123456789abcdef";
        Ok(std::array::from_fn(|index| alphabet[((hash >> (60 - 4 * index)) & 15) as usize]))
    }

    /// 📉 Quotes the next released backing or the final fixed metadata retirement.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.phase == Phase::Closed { return Ok(Default::default()); }
        for field in [&self.parts.part_path, &self.parts.namespace, &self.parts.local_name, &self.parts.revision] {
            if let Some(value) = field {
                return Ok(release(size_of::<Option<String>>(), value.capacity()));
            }
        }
        if self.parts.node_path.capacity() != 0 {
            return Ok(release(size_of::<Vec<usize>>(), self.parts.node_path.capacity() * size_of::<usize>()));
        }
        let rows = scalar_inverse_parts_close_demand(&self.parts)?;
        if rows.release_bytes != 0 { return Ok(rows); }
        let backing = self.backing.close_demand();
        if backing.depth != 0 { return Ok(backing); }
        Ok(fixed(size_of::<Self>()))
    }

    /// ♻️ Returns one owned allocation or the fixed inverse metadata without owning the published rows.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.phase == Phase::Closed { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = self.close_demand()?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        for field in [&mut self.parts.part_path, &mut self.parts.namespace, &mut self.parts.local_name, &mut self.parts.revision] {
            if field.is_some() {
                if !effect.performed(1)? { return Err(fault()); }
                drop(field.take());
                return Ok(RetainedCloneStep::Progress(progress(demand, 0)));
            }
        }
        if self.parts.node_path.capacity() != 0 {
            if !effect.performed(1)? { return Err(fault()); }
            drop(take(&mut self.parts.node_path));
            return Ok(RetainedCloneStep::Progress(progress(demand, 0)));
        }
        if self.parts.rows.capacity() != 0 {
            return close_scalar_inverse_parts(&mut self.parts, effect).map(|step| RetainedCloneStep::Progress(step.progress()));
        }
        if self.backing.close_demand().depth != 0 {
            return self.backing.close(effect).map(|step| RetainedCloneStep::Progress(step.progress()));
        }
        if !effect.performed(1)? { return Err(fault()); }
        self.target = None;
        self.cursor = None;
        self.revision = None;
        self.phase = Phase::Closed;
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    /// ✅ Reports drained inverse staging with no native storage still held.
    pub fn terminal_is_empty(&self) -> bool { self.phase == Phase::Closed }
}

impl<T> Drop for ScalarInverseDrive<T> {
    fn drop(&mut self) {
        let empty = self.parts.part_path.is_none() && self.parts.namespace.is_none()
            && self.parts.local_name.is_none() && self.parts.revision.is_none()
            && self.parts.node_path.capacity() == 0 && self.parts.rows.capacity() == 0;
        assert!(std::thread::panicking() || empty, "numeric inverse allocations require paid handback");
    }
}

pub(super) fn stage_text(original: &str, target: &mut Option<String>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    if target.is_none() {
        let mut text = String::new();
        let mark = reserve(original.len(), size_of::<Option<String>>(), effect, |units| {
            let allocated = text.try_reserve_exact(units).is_ok();
            (allocated, text.capacity())
        });
        *target = Some(text);
        return mark.map(RetainedCloneStep::Progress);
    }
    let text = target.as_mut().ok_or_else(fault)?;
    let next = original.get(text.len()..).and_then(|next| next.chars().next()).ok_or_else(fault)?;
    if text.capacity() - text.len() < next.len_utf8() || !effect.performed(1)? { return Err(fault()); }
    text.push(next);
    let mark = progress(fixed(size_of::<String>() + next.len_utf8()), 0);
    Ok(if text.len() == original.len() { RetainedCloneStep::Complete(mark) } else { RetainedCloneStep::Progress(mark) })
}

pub(super) fn text_demand(original: &str, target: &Option<String>) -> Result<RetirementDemand, ValueError> {
    if original.is_empty() { return Err(fault()); }
    if let Some(text) = target {
        let next = original.get(text.len()..).and_then(|next| next.chars().next()).ok_or_else(fault)?;
        return Ok(fixed(size_of::<String>() + next.len_utf8()));
    }
    Ok(RetirementDemand { capacity_bytes: original.len(), ..fixed(size_of::<Option<String>>()) })
}

pub(super) fn reserve(
    capacity: usize, header: usize, effect: &mut RetainedAllocationEffect<'_>,
    allocate: impl FnOnce(usize) -> (bool, usize),
) -> Result<RetainedCloneProgress, ValueError> {
    if effect.actual().is_some() || !effect.performed(1)? { return Err(fault()); }
    *effect.actual() = Some(0);
    let (success, actual) = allocate(capacity);
    *effect.actual() = Some(actual);
    let mark = progress(fixed(header), actual);
    if !success || actual < capacity || actual > effect.grant().maximum_capacity_bytes {
        return Err(fault().with_retained_progress(mark));
    }
    Ok(mark)
}

pub(super) fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn release(copy_bytes: usize, release_bytes: usize) -> RetirementDemand { RetirementDemand { release_bytes, ..fixed(copy_bytes) } }
pub(super) fn progress(demand: RetirementDemand, retained_capacity_bytes: usize) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes, released_bytes: demand.release_bytes }
}
fn fault() -> ValueError { ValueError::invariant("numeric inverse source, storage or phase changed") }
