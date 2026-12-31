//! 🗺️ Grant-driven ownership of one unpublished thumbnail-map row edit.

use super::*;
use semio_framework_value::retained_clone::ordered_map::{RetainedOrderedMapInsertCursor, RetainedOrderedMapInsertGrant, RetainedOrderedMapRemoveCursor, RetainedOrderedMapRemoveGrant};

/// 🎯️ Selects the single supported row without cloning the diff or any map.
pub(super) fn thumbnail_only_row(diff: &RemodelingDiff) -> Option<&RemodelingRow<RemodelingThumbnailBindingEntry, RemodelingNoPatch>> {
    if diff.schema.is_some() || diff.id.is_some() || diff.streams.is_some() || diff.assets.is_some() || diff.durable_artifacts.is_some() || diff.calibration.is_some() || diff.params.is_some() || diff.gcps.is_some() || diff.results.is_some() || diff.frame_priors.is_some() || diff.placement.is_some() || diff.region.is_some() || diff.component_assembly.is_some() { return None; }
    match diff.thumbnail_bindings.as_ref()?.rows.as_slice() {
        [row @ (RemodelingRow::Insert { .. } | RemodelingRow::Remove { .. })] => Some(row),
        _ => None,
    }
}

/// 🧭️ Result of a bounded single-row target scan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ThumbnailScanStatus { #[default] Pending, Ready, Refused }

const SCAN_KEY_BYTES: usize = 16;

/// 🔎️ Binary-searches the retained map in bounded key slices.
#[derive(Default)]
pub(super) struct ThumbnailScan { lower: usize, upper: usize, extent: usize, offset: usize, started: bool, status: ThumbnailScanStatus }

impl ThumbnailScan {
    pub(super) fn status(&self) -> ThumbnailScanStatus { self.status }
    pub(super) fn demand() -> RetirementDemand { scalar(2 * size_of::<Self>()) }
    pub(super) fn work_demand() -> u64 { 32 + 2 * SCAN_KEY_BYTES as u64 }
    pub(super) fn advance<'r>(&mut self, diff: &RemodelingDiff, base: &RemodelingSnapshot, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        if self.status != ThumbnailScanStatus::Pending { return Err(invalid()); }
        let demand = Self::demand();
        if !effect.funds(demand, Self::work_demand())? { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
        let row = thumbnail_only_row(diff).ok_or_else(invalid)?;
        let (key, insert) = match row { RemodelingRow::Insert { entity } => (&entity.key, true), RemodelingRow::Remove { key } => (key, false), _ => return Err(invalid()) };
        if self.started && self.extent != base.thumbnail_bindings.len() { return Err(invalid()); }
        if !effect.performed(Self::work_demand())? { return Err(invalid()); }
        if !self.started {
            self.started = true;
            self.extent = base.thumbnail_bindings.len();
            self.upper = self.extent;
        } else if self.lower == self.upper {
            self.status = if insert { ThumbnailScanStatus::Ready } else { ThumbnailScanStatus::Refused };
        } else {
            let middle = self.lower + (self.upper - self.lower) / 2;
            let held = base.thumbnail_bindings.get_index(middle).ok_or_else(invalid)?.0.as_bytes();
            let requested = key.as_bytes();
            let common = held.len().min(requested.len());
            let ordering = if self.offset < common {
                let end = self.offset.saturating_add(SCAN_KEY_BYTES).min(common);
                let ordering = held[self.offset..end].cmp(&requested[self.offset..end]);
                if ordering == std::cmp::Ordering::Equal {
                    self.offset = end;
                    (end == common).then(|| held.len().cmp(&requested.len()))
                } else {
                    Some(ordering)
                }
            } else { Some(held.len().cmp(&requested.len())) };
            if let Some(ordering) = ordering {
                self.offset = 0;
                match ordering {
                    std::cmp::Ordering::Less => self.lower = middle + 1,
                    std::cmp::Ordering::Greater => self.upper = middle,
                    std::cmp::Ordering::Equal => self.status = if insert { ThumbnailScanStatus::Refused } else { ThumbnailScanStatus::Ready },
                }
            }
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        Ok(reply.complete(Ok(if self.status == ThumbnailScanStatus::Pending { RetainedCloneStep::Progress(progress) } else { RetainedCloneStep::Complete(progress) })))
    }
}

pub(super) type ThumbnailRow = RemodelingRow<RemodelingThumbnailBindingEntry, RemodelingNoPatch>;

/// 🪞️ Borrows the supported original row with its retained source identity.
pub(super) fn thumbnail_row_source(diff: Diff<'_>) -> Result<RetainedCloneRef<'_, ThumbnailRow>, ValueError> {
    diff.try_project(12, |source| thumbnail_only_row(source).ok_or_else(invalid))
}

/// 📏️ Quotes the ownership handoff from the unpublished post and the prepared row.
pub(super) fn begin_commit_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: 2 * size_of::<ThumbnailBindingStore>() + 2 * size_of::<Option<ThumbnailRow>>() + 2 * size_of::<ThumbnailRowEdit>(), depth: 1, ..Default::default() }
}

/// 📥️ Transfers a supported prepared row and the unpublished map into its cursor under the original effect.
pub(super) fn begin_commit<'r>(post: &mut RemodelingSnapshot, row: &mut Option<ThumbnailRow>, output: &mut Option<ThumbnailRowEdit>, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
    if output.is_some() || !matches!(row, Some(RemodelingRow::Insert { .. } | RemodelingRow::Remove { .. })) { return Err(invalid()); }
    let demand = begin_commit_demand();
    if !effect.funds(demand, 1)? { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
    if !effect.performed(1)? { return Err(invalid()); }
    let map = std::mem::take(&mut post.thumbnail_bindings);
    let prepared = row.take().ok_or_else(invalid)?;
    *output = Some(match prepared {
        RemodelingRow::Insert { entity } => ThumbnailRowEdit::insert(map, entity.key, entity.binding),
        RemodelingRow::Remove { key } => ThumbnailRowEdit::remove(map, key),
        _ => unreachable!("row checked before ownership transfer"),
    });
    Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
}

/// 📏️ Quotes the exchange that restores the staged map to the unpublished post.
pub(super) fn finish_commit_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: 2 * size_of::<ThumbnailBindingStore>(), depth: 1, ..Default::default() }
}

/// 📤️ Exchanges the staged map into the unpublished post while retaining its displaced owner.
pub(super) fn finish_commit<'r>(post: &mut RemodelingSnapshot, output: &mut Option<ThumbnailBindingStore>, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
    if !post.thumbnail_bindings.is_empty() || output.is_none() { return Err(invalid()); }
    let demand = finish_commit_demand();
    if !effect.funds(demand, 1)? { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
    if !effect.performed(1)? { return Err(invalid()); }
    std::mem::swap(&mut post.thumbnail_bindings, output.as_mut().ok_or_else(invalid)?);
    Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
}

/// 🧳️ Holds the prepared thumbnail row and cursor in the central owner between paid turns.
#[derive(Default)]
pub(super) struct ThumbnailHandoff {
    row: ManuallyDrop<Option<ThumbnailRow>>,
    preparation: RetainedFieldPreparation<ThumbnailRow>,
    edit: ManuallyDrop<Option<ThumbnailRowEdit>>,
    output: ManuallyDrop<Option<ThumbnailBindingStore>>,
    retirement: RetainedCloneClose,
    flight: Flight,
}

impl ThumbnailHandoff {
    pub(super) fn is_empty(&self) -> bool { self.row.is_none() && self.edit.is_none() && self.output.is_none() && (self.preparation.is_pristine() || self.preparation.terminal_is_empty()) && self.retirement.is_empty() && self.flight.idle() }
    pub(super) fn row_ready(&self) -> bool { self.row.is_some() }
    pub(super) fn prepare_demand(&self, diff: Diff<'_>, body: usize, maximum: u64) -> Result<RetirementDemand, ValueError> {
        if self.edit.is_some() || !self.retirement.is_empty() || self.row.is_some() { return Err(invalid()); }
        if self.preparation.value().is_some() {
            let mut demand = self.preparation.exchange_demand()?;
            demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<ThumbnailRow>>()).ok_or_else(invalid)?;
            return Ok(demand);
        }
        self.preparation.demand(thumbnail_row_source(diff)?, body, maximum)
    }
    pub(super) fn prepare_work_demand(&self, diff: Diff<'_>, body: usize, maximum: u64) -> Result<u64, ValueError> {
        self.prepare_demand(diff, body, maximum)?;
        if self.preparation.value().is_some() { Ok(1) } else { self.preparation.advance_work_demand(thumbnail_row_source(diff)?, body, maximum) }
    }
    pub(super) fn prepare<'r>(&mut self, diff: Diff<'_>, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        let grant = effect.grant();
        let base = effect.performed_work();
        let mut work: u128 = 0;
        let result: Result<RetainedCloneStep, RetirementPollExit> = (|| {
            if !recover {
                if !self.flight.idle() { return Err(invalid().into()); }
                if self.prepare_work_demand(diff, body, maximum)? == 0 || !retained_clone_grant_admits(grant, self.prepare_demand(diff, body, maximum)?) { return Ok(RetainedCloneStep::Progress(Default::default())); }
                if self.preparation.value().is_some() {
                    let nested_grant = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(size_of::<Option<ThumbnailRow>>()), ..grant };
                    let step = native_child(effect, &mut work, |e, r| self.preparation.take_into(&mut self.row, &mut e.nested(nested_grant), r))??;
                    let mut progress = step.progress();
                    progress.copied_bytes += size_of::<Option<ThumbnailRow>>();
                    return Ok(if self.row.is_some() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) });
                }
            }
            let source = thumbnail_row_source(diff)?;
            let step = protocol::retained_routed!(self.flight, effect, recover, 1, body, maximum, None, work,
                |r| self.preparation.advance_into(source, body, maximum, &mut effect.nested(grant), r),
                self.preparation.recover_advance_into(source, body, maximum, &mut effect.nested(grant), r));
            Ok(RetainedCloneStep::Progress(step?.progress()))
        })();
        conclude(effect, base, result, work, |step| step.progress(), reply)
    }
    pub(super) fn receive_demand() -> RetirementDemand { scalar(2 * size_of::<Option<ThumbnailRow>>()) }
    pub(super) fn receive<'r>(&mut self, input: &mut Option<ThumbnailRow>, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        if !self.is_empty() || !matches!(input, Some(RemodelingRow::Insert { .. } | RemodelingRow::Remove { .. })) { return Err(invalid()); }
        let demand = Self::receive_demand();
        if !effect.funds(demand, 1)? { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
        if !effect.performed(1)? { return Err(invalid()); }
        *self.row = input.take();
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
    }
    pub(super) fn take_row<'r>(&mut self, output: &mut Option<ThumbnailRow>, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        if self.row.is_none() || self.edit.is_some() || output.is_some() || !self.retirement.is_empty() || !self.flight.idle() { return Err(invalid()); }
        let demand = Self::receive_demand();
        if !effect.funds(demand, 1)? { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
        if !effect.performed(1)? { return Err(invalid()); }
        *output = self.row.take();
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
    }
    pub(super) fn begin<'r>(&mut self, post: &mut RemodelingSnapshot, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        if self.output.is_some() || !self.retirement.is_empty() || !self.flight.idle() { return Err(invalid()); }
        begin_commit(post, &mut self.row, &mut self.edit, effect, reply)
    }
    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.preparation.is_pristine() && !self.preparation.terminal_is_empty() { return if self.preparation.close_started() { self.preparation.close_demand(body) } else { Ok(self.preparation.begin_close_demand()) }; }
        if !self.retirement.is_empty() { self.retirement.demands(body) }
        else if self.edit.is_some() { self.retirement.next_owner_demands::<ThumbnailRowEdit>(true, &None, body) }
        else if self.output.is_some() { self.retirement.next_owner_demands::<ThumbnailBindingStore>(true, &None, body) }
        else { self.retirement.next_owner_demands::<ThumbnailRow>(self.row.is_some(), &None, body) }
    }
    pub(super) fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if !self.preparation.is_pristine() && !self.preparation.terminal_is_empty() { return if self.preparation.close_started() { self.preparation.close_work_demand(body) } else { Ok(self.preparation.begin_close_work_demand()) }; }
        if self.edit.is_some() { self.retirement.next_owner_work::<ThumbnailRowEdit>(true, &None, body) }
        else if self.output.is_some() { self.retirement.next_owner_work::<ThumbnailBindingStore>(true, &None, body) }
        else { self.retirement.next_owner_work::<ThumbnailRow>(self.row.is_some(), &None, body) }
    }
    pub(super) fn requires_original_birth(&self) -> bool {
        if !self.flight.idle() { return false; }
        if !self.preparation.is_pristine() && !self.preparation.terminal_is_empty() { return self.preparation.close_started() && self.preparation.requires_original_birth(); }
        !self.retirement.is_empty() && self.retirement.requires_original_birth()
    }
    pub(super) fn requires_original_control(&self) -> bool {
        if let Some(loaned) = self.flight.loaned() { return loaned; }
        if !self.preparation.is_pristine() && !self.preparation.terminal_is_empty() { return self.preparation.close_started() && self.preparation.requires_original_control(); }
        !self.retirement.is_empty() && self.retirement.requires_original_control()
    }
    pub(super) fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if !self.preparation.is_pristine() && !self.preparation.terminal_is_empty() { self.preparation.close_original_birth_step(original, grant) } else { self.retirement.step_original_birth(original, grant) }
    }
    pub(super) fn close_reply<'r>(&mut self, mut original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        let grant = effect.grant();
        let base = effect.performed_work();
        let mut work: u128 = 0;
        let result: Result<RetainedCloneStep, RetirementPollExit> = (|| {
            let route: u8;
            let loaned: bool;
            if recover {
                route = self.flight.route().ok_or_else(invalid)?;
                loaned = self.flight.loaned().unwrap_or(false);
            } else {
                if !self.flight.idle() { return Err(invalid().into()); }
                if !protocol::retained_mutation_demand_fits(self.close_demand(body)?, grant) { return Ok(RetainedCloneStep::Progress(Default::default())); }
                if self.requires_original_birth() { return Err(invalid().into()); }
                loaned = self.requires_original_control();
                if loaned && original.is_none() { return Err(invalid().into()); }
                if !self.preparation.is_pristine() && !self.preparation.terminal_is_empty() {
                    if !self.preparation.close_started() {
                        let turn = self.preparation.begin_close_paid(effect);
                        work += turn.work;
                        return Ok(RetainedCloneStep::Progress(turn.result?));
                    }
                    route = 1;
                } else if !self.retirement.is_empty() {
                    route = 2;
                } else if self.edit.is_some() {
                    let turn = self.retirement.begin_granted(&mut self.edit, effect);
                    work += turn.work;
                    return Ok(RetainedCloneStep::Progress(turn.result?.map(|step| step.progress()).unwrap_or_default()));
                } else if self.output.is_some() {
                    let turn = self.retirement.begin_granted(&mut self.output, effect);
                    work += turn.work;
                    return Ok(RetainedCloneStep::Progress(turn.result?.map(|step| step.progress()).unwrap_or_default()));
                } else if self.row.is_some() {
                    let turn = self.retirement.begin_granted(&mut self.row, effect);
                    work += turn.work;
                    return Ok(RetainedCloneStep::Progress(turn.result?.map(|step| step.progress()).unwrap_or_default()));
                } else { return Ok(RetainedCloneStep::Complete(Default::default())); }
            }
            let loan = if loaned { original.as_deref_mut() } else { None };
            let missing = || ValueError::invariant("thumbnail handoff close lost its original controller");
            let step = protocol::retained_routed!(self.flight, effect, recover, route, body, 0, loan, work,
                |r| match (route, loaned) {
                    (1, false) => self.preparation.close_into(body, effect, r),
                    (1, true) => self.preparation.close_original_into(original.as_deref_mut().ok_or_else(missing)?, body, effect, r),
                    (2, false) => self.retirement.step_into(body, effect, r),
                    (2, true) => self.retirement.step_original_into(original.as_deref_mut().ok_or_else(missing)?, body, effect, r),
                    _ => Err(invalid()),
                },
                match (route, loaned) {
                    (1, false) => self.preparation.recover_close_into(body, effect, r),
                    (1, true) => self.preparation.recover_close_original_into(original.as_deref_mut().ok_or_else(missing)?, body, effect, r),
                    (2, false) => self.retirement.recover_step_into(body, effect, r),
                    (2, true) => self.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(missing)?, body, effect, r),
                    _ => Err(invalid()),
                });
            Ok(RetainedCloneStep::Progress(step?.progress()))
        })();
        conclude(effect, base, result, work, |step| step.progress(), reply)
    }
    pub(super) fn cursor_ready(&self) -> bool { self.edit.as_ref().is_some_and(ThumbnailRowEdit::ready) }
    pub(super) fn cursor_refused(&self) -> bool { self.edit.as_ref().is_some_and(ThumbnailRowEdit::refused) }
    pub(super) fn cursor_quote(&self, body: usize) -> Result<ThumbnailRowQuote, ValueError> { self.edit.as_ref().ok_or_else(invalid)?.quote(body) }
    pub(super) fn cursor_demand(&self, body: usize, quote: ThumbnailRowQuote) -> Result<RetirementDemand, ValueError> { self.edit.as_ref().ok_or_else(invalid)?.demand(body, quote) }
    pub(super) fn cursor_work_demand(&self, body: usize, quote: ThumbnailRowQuote) -> Result<u64, ValueError> { self.edit.as_ref().ok_or_else(invalid)?.work_demand(body, quote) }
    pub(super) fn cursor_advance<'r>(&mut self, body: usize, quote: ThumbnailRowQuote, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> { self.edit.as_mut().ok_or_else(invalid)?.advance(body, quote, effect, reply, recover) }
    pub(super) fn cursor_advance_original<'r>(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, quote: ThumbnailRowQuote, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> { self.edit.as_mut().ok_or_else(invalid)?.advance_original(original, body, quote, effect, reply, recover) }
    pub(super) fn cursor_take_demand(&self) -> Result<RetirementDemand, ValueError> { Ok(self.edit.as_ref().ok_or_else(invalid)?.take_demand()) }
    pub(super) fn cursor_take_work_demand(&self) -> Result<u64, ValueError> { Ok(self.edit.as_ref().ok_or_else(invalid)?.take_work_demand()) }
    pub(super) fn cursor_take<'r>(&mut self, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        if self.cursor_refused() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "thumbnail row target does not match the retained map")); }
        self.edit.as_mut().ok_or_else(invalid)?.take(&mut self.output, effect, reply)
    }
    pub(super) fn cursor_begin_close_demand(&self) -> Result<RetirementDemand, ValueError> { Ok(self.edit.as_ref().ok_or_else(invalid)?.begin_close_demand()) }
    pub(super) fn cursor_begin_close_work_demand(&self) -> Result<u64, ValueError> { Ok(self.edit.as_ref().ok_or_else(invalid)?.begin_close_work_demand()) }
    pub(super) fn cursor_begin_close<'r>(&mut self, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> { self.edit.as_mut().ok_or_else(invalid)?.begin_close(effect, reply) }
    pub(super) fn cursor_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.edit.as_ref().ok_or_else(invalid)?.close_demand(body) }
    pub(super) fn cursor_close_work_demand(&self, body: usize) -> Result<u64, ValueError> { self.edit.as_ref().ok_or_else(invalid)?.close_work_demand(body) }
    pub(super) fn cursor_close<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> { self.edit.as_mut().ok_or_else(invalid)?.close(body, effect, reply, recover) }
    pub(super) fn cursor_close_original<'r>(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> { self.edit.as_mut().ok_or_else(invalid)?.close_original(original, body, effect, reply, recover) }
    pub(super) fn cursor_terminal(&self) -> bool { self.edit.as_ref().is_some_and(ThumbnailRowEdit::terminal_is_empty) }
    pub(super) fn cursor_requires_original_birth(&self) -> bool { self.edit.as_ref().is_some_and(ThumbnailRowEdit::requires_original_birth) }
    pub(super) fn cursor_requires_original_control(&self) -> bool { self.edit.as_ref().is_some_and(ThumbnailRowEdit::requires_original_control) }
    pub(super) fn cursor_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        match self.edit.as_mut() { Some(edit) => edit.close_original_birth_step(original, grant), None => semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }) }
    }
    pub(super) fn finish<'r>(&mut self, post: &mut RemodelingSnapshot, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        if !self.cursor_terminal() || self.cursor_refused() || !self.retirement.is_empty() || !self.flight.idle() { return Err(invalid()); }
        finish_commit(post, &mut self.output, effect, reply)
    }
    pub(super) fn take_edit_demand() -> RetirementDemand { scalar(2 * size_of::<Option<ThumbnailRowEdit>>()) }
    pub(super) fn take_edit<'r>(&mut self, output: &mut Option<ThumbnailRowEdit>, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        if self.row.is_some() || self.edit.is_none() || output.is_some() || !self.retirement.is_empty() || !self.flight.idle() { return Err(invalid()); }
        let demand = Self::take_edit_demand();
        if !effect.funds(demand, 1)? { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
        if !effect.performed(1)? { return Err(invalid()); }
        *output = self.edit.take();
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
    }
}

impl Drop for ThumbnailHandoff {
    fn drop(&mut self) {
        let empty = self.is_empty();
        assert!(std::thread::panicking() || empty, "thumbnail handoff requires paid transfer or controlled retirement");
        if empty { unsafe { ManuallyDrop::drop(&mut self.row); ManuallyDrop::drop(&mut self.edit); ManuallyDrop::drop(&mut self.output); } }
    }
}

#[derive(semio_framework_value::RetireOwned)]
pub(super) enum ThumbnailRowEdit {
    Insert(RetainedOrderedMapInsertCursor<String, ThumbnailBinding>),
    Remove(RetainedOrderedMapRemoveCursor<String, ThumbnailBinding>),
}

#[derive(Clone, Copy)]
pub(super) enum ThumbnailRowQuote { Insert(RetainedOrderedMapInsertGrant), Remove(RetainedOrderedMapRemoveGrant) }

impl ThumbnailRowEdit {
    pub(super) fn insert(map: ThumbnailBindingStore, key: String, binding: ThumbnailBinding) -> Self { Self::Insert(RetainedOrderedMapInsertCursor::new(map, key, binding)) }
    pub(super) fn remove(map: ThumbnailBindingStore, key: String) -> Self { Self::Remove(RetainedOrderedMapRemoveCursor::new(map, key)) }
    pub(super) fn ready(&self) -> bool { match self { Self::Insert(edit) => edit.output_ready() || edit.refused_workspace_ready(), Self::Remove(edit) => edit.output_ready() } }
    pub(super) fn refused(&self) -> bool { match self { Self::Insert(edit) => edit.refused_workspace_ready(), Self::Remove(edit) => edit.removed() == Some(false) } }
    pub(super) fn quote(&self, body: usize) -> Result<ThumbnailRowQuote, ValueError> {
        match self {
            Self::Insert(edit) => { let mut quote = edit.next_advance_demands(body)?; let demand = edit.advance_demands(body, quote)?; quote.retirement = Self::grant(demand); Ok(ThumbnailRowQuote::Insert(quote)) },
            Self::Remove(edit) => { let mut quote = edit.next_advance_demands(body)?; let demand = edit.advance_demands(body, quote)?; quote.retirement = Self::grant(demand); Ok(ThumbnailRowQuote::Remove(quote)) },
        }
    }
    fn grant(demand: RetirementDemand) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth } }
    pub(super) fn demand(&self, body: usize, quote: ThumbnailRowQuote) -> Result<RetirementDemand, ValueError> { match (self, quote) { (Self::Insert(edit), ThumbnailRowQuote::Insert(quote)) => edit.advance_demands(body, quote), (Self::Remove(edit), ThumbnailRowQuote::Remove(quote)) => edit.advance_demands(body, quote), _ => Err(invalid()) } }
    pub(super) fn work_demand(&self, body: usize, quote: ThumbnailRowQuote) -> Result<u64, ValueError> { match (self, quote) { (Self::Insert(edit), ThumbnailRowQuote::Insert(quote)) => edit.advance_work_demand(body, quote), (Self::Remove(edit), ThumbnailRowQuote::Remove(quote)) => edit.advance_work_demand(body, quote), _ => Err(invalid()) } }
    pub(super) fn advance<'r>(&mut self, body: usize, quote: ThumbnailRowQuote, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> { match (self, quote, recover) {
        (Self::Insert(edit), ThumbnailRowQuote::Insert(quote), false) => edit.advance_into(body, quote, effect, reply),
        (Self::Insert(edit), ThumbnailRowQuote::Insert(quote), true) => edit.recover_advance_into(body, quote, effect, reply),
        (Self::Remove(edit), ThumbnailRowQuote::Remove(quote), false) => edit.advance_into(body, quote, effect, reply),
        (Self::Remove(edit), ThumbnailRowQuote::Remove(quote), true) => edit.recover_advance_into(body, quote, effect, reply),
        _ => Err(invalid()),
    } }
    pub(super) fn advance_original<'r>(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, quote: ThumbnailRowQuote, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> { match (self, quote, recover) {
        (Self::Insert(edit), ThumbnailRowQuote::Insert(quote), false) => edit.advance_original_into(original, body, quote, effect, reply),
        (Self::Insert(edit), ThumbnailRowQuote::Insert(quote), true) => edit.recover_advance_original_into(original, body, quote, effect, reply),
        (Self::Remove(edit), ThumbnailRowQuote::Remove(quote), false) => edit.advance_original_into(original, body, quote, effect, reply),
        (Self::Remove(edit), ThumbnailRowQuote::Remove(quote), true) => edit.recover_advance_original_into(original, body, quote, effect, reply),
        _ => Err(invalid()),
    } }
    pub(super) fn take_work_demand(&self) -> u64 { match self { Self::Insert(edit) => edit.take_output_work_demand(), Self::Remove(edit) => edit.take_output_work_demand() } }
    pub(super) fn take_demand(&self) -> RetirementDemand { match self { Self::Insert(edit) => edit.take_output_demand(), Self::Remove(edit) => edit.take_output_demand() } }
    pub(super) fn take<'r>(&mut self, output: &mut Option<ThumbnailBindingStore>, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> { match self { Self::Insert(edit) if edit.refused_workspace_ready() => edit.take_refused_workspace_into(output, effect, reply), Self::Insert(edit) => edit.take_into(output, effect, reply), Self::Remove(edit) => edit.take_into(output, effect, reply) } }
    pub(super) fn begin_close_work_demand(&self) -> u64 { match self { Self::Insert(edit) => edit.begin_close_work_demand(), Self::Remove(edit) => edit.begin_close_work_demand() } }
    pub(super) fn begin_close_demand(&self) -> RetirementDemand { match self { Self::Insert(edit) => edit.begin_close_demand(), Self::Remove(edit) => edit.begin_close_demand() } }
    pub(super) fn begin_close<'r>(&mut self, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> { match self { Self::Insert(edit) => edit.begin_close_into(effect, reply), Self::Remove(edit) => edit.begin_close_into(effect, reply) } }
    pub(super) fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> { match self { Self::Insert(edit) => edit.close_work_demand(body), Self::Remove(edit) => edit.close_work_demand(body) } }
    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { match self { Self::Insert(edit) => edit.close_demands(body), Self::Remove(edit) => edit.close_demands(body) } }
    pub(super) fn close<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> { match (self, recover) { (Self::Insert(edit), false) => edit.close_into(body, effect, reply), (Self::Insert(edit), true) => edit.recover_close_into(body, effect, reply), (Self::Remove(edit), false) => edit.close_into(body, effect, reply), (Self::Remove(edit), true) => edit.recover_close_into(body, effect, reply) } }
    pub(super) fn requires_original_birth(&self) -> bool { match self { Self::Insert(edit) => edit.requires_original_birth(), Self::Remove(edit) => edit.requires_original_birth() } }
    pub(super) fn requires_original_control(&self) -> bool { match self { Self::Insert(edit) => edit.requires_original_control(), Self::Remove(edit) => edit.requires_original_control() } }
    pub(super) fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll { match self { Self::Insert(edit) => edit.close_original_birth_step(original, grant), Self::Remove(edit) => edit.close_original_birth_step(original, grant) } }
    pub(super) fn close_original<'r>(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> { match (self, recover) {
        (Self::Insert(edit), false) => edit.close_original_into(original, body, effect, reply),
        (Self::Insert(edit), true) => edit.recover_close_original_into(original, body, effect, reply),
        (Self::Remove(edit), false) => edit.close_original_into(original, body, effect, reply),
        (Self::Remove(edit), true) => edit.recover_close_original_into(original, body, effect, reply),
    } }
    pub(super) fn terminal_is_empty(&self) -> bool { match self { Self::Insert(edit) => edit.terminal_is_empty(), Self::Remove(edit) => edit.terminal_is_empty() } }
}

#[cfg(test)]
#[path = "🧪️.rs"]
mod tests;
