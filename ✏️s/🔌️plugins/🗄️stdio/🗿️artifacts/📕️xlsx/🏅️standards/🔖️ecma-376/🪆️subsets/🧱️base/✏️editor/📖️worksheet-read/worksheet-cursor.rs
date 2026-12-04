//! 📦 Original worksheet cursor allocation, publication and retirement.
use crate::OriginalWorksheetRead;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::native_decoding::NativeOwnedStorage;
use semio_plugin::retained_command::__job::{InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext, close_original_source_effect_step, receive_original_retained_work};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::WorksheetAddressCursor;
use std::{alloc::Layout, mem::size_of, sync::{Arc, Weak}};

type Backing = NativeOwnedStorage<WorksheetAddressCursor>;

pub struct WorksheetCursorBirth {
    binding: OriginalSourceBinding,
    lease: (usize, u16, u64),
    owner: usize,
    backing: Backing,
    abandoned: Option<Box<WorksheetAddressCursor>>,
    published: Option<usize>,
    settled: bool,
}

impl WorksheetCursorBirth {
    /// 🎟️ Binds empty work storage to the captured read's lease and root.
    pub fn new(binding: OriginalSourceBinding, lease: (usize, u16, u64), owner: &Arc<XlsxSnapshot>) -> Self {
        Self { binding, lease, owner: Arc::as_ptr(owner) as usize, backing: Backing::empty(), abandoned: None, published: None, settled: true }
    }

    /// 📏 Reports the next backing reservation, seed or original Box transfer.
    pub fn demand(&self) -> RetirementDemand {
        if self.published.is_some() || !self.settled { return RetirementDemand::default(); }
        let mut demand = if !self.backing.reserved() {
            Backing::reserve_demand()
        } else if !self.backing.initialized() {
            Backing::seed_demand()
        } else {
            let mut demand = Backing::box_demand();
            demand.copy_bytes += size_of::<Option<usize>>();
            demand
        };
        demand.copy_bytes += 2 * size_of::<bool>();
        demand
    }

    /// 🌱 Advances one step without allocating a replacement cursor during publication.
    pub fn advance(
        &mut self, read: &OriginalWorksheetRead, owner: &Arc<XlsxSnapshot>, output: &mut Option<Box<WorksheetAddressCursor>>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.binding.matches(cx) || self.owner != Arc::as_ptr(owner) as usize || !read.matches_turn(cx)
            || read.lease() != Some(self.lease) || !read.current() || !std::ptr::eq(read.snapshot(), owner.as_ref())
            || output.is_some() || self.published.is_some() || !self.settled || self.abandoned.is_some()
        {
            return Err(ValueError::invariant("worksheet cursor birth requires its original read and empty output").into());
        }
        let demand = self.demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) {
            return Ok(false);
        }
        let grant = cx.retained_grant();
        let Some((poll, performed)) = cx.with_original_source_effect(grant, |_, effect| {
            let poll = if !self.backing.reserved() {
                self.backing.reserve_empty(effect)
            } else if !self.backing.initialized() {
                self.backing.initialize_seed(effect, || Ok(WorksheetAddressCursor::for_snapshot(owner)))
            } else {
                self.backing.take_box_into(output, effect)
            };
            poll.map(|step| {
                let mut progress = step.progress();
                if progress.copied_items != 0 {
                    self.settled = false;
                    progress.copied_bytes += 2 * size_of::<bool>();
                    if let Some(cursor) = output.as_deref() {
                        self.published = Some(std::ptr::from_ref(cursor) as usize);
                        progress.copied_bytes += size_of::<Option<usize>>();
                    }
                }
                RetainedCloneStep::Progress(progress)
            })
        })? else { return Ok(false); };
        let turn = match poll {
            RetainedWorkPoll::Complete(turn) => turn,
            RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
        };
        receive_original_retained_work(cx, RetainedWorkOutcome { work: turn.work.max(performed), result: turn.result })?;
        if !self.settled { self.settled = true; }
        Ok(self.published.is_some())
    }

    pub fn issued_read_matches(&self, read: &OriginalWorksheetRead) -> bool {
        read.has_read() && read.lease() == Some(self.lease) && std::ptr::from_ref(read.snapshot()) as usize == self.owner
    }

    pub fn published_cursor_matches(&self, cursor: &WorksheetAddressCursor) -> bool {
        self.published == Some(std::ptr::from_ref(cursor) as usize)
    }

    /// ♻ Quotes the unpublished original backing or the abandoned seeded cursor's next close.
    pub fn close_demand(&self, owner: &XlsxSnapshot) -> Result<RetirementDemand, ValueError> {
        if self.backing.initialized() { return Ok(Backing::box_demand()); }
        if self.backing.reserved() { return Ok(self.backing.release_demand()); }
        worksheet_cursor_close_demand(&self.abandoned, owner)
    }

    /// 🧹 Releases empty backing or closes the same initialized allocation under retirement.
    pub fn close_step(&mut self, owner: &XlsxSnapshot, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.binding.matches(cx) || self.owner != std::ptr::from_ref(owner) as usize || !cx.original_retirement_active() {
            return Err(ValueError::invariant("worksheet cursor birth requires its original retirement source").into());
        }
        if !self.backing.reserved() {
            return retire_worksheet_cursor(&mut self.abandoned, owner, self.binding, cx);
        }
        let demand = self.close_demand(owner)?;
        close_original_source_effect_step(cx, demand, |effect| {
            if self.backing.initialized() { self.backing.take_box_into(&mut self.abandoned, effect) }
            else { RetainedWorkPoll::Complete(self.backing.release_between_source_actions(effect)) }
        })
    }

    pub fn terminal_is_empty(&self) -> bool { self.backing.terminal_is_empty() && self.abandoned.is_none() }
}

impl Drop for WorksheetCursorBirth {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "worksheet cursor birth requires original retirement");
    }
}

/// 📉 Quotes one worksheet scratch, weak binding, or Box release.
pub fn worksheet_cursor_close_demand(
    slot: &Option<Box<WorksheetAddressCursor>>, owner: &XlsxSnapshot,
) -> Result<RetirementDemand, ValueError> {
    let Some(cursor) = slot.as_ref() else { return Ok(Default::default()); };
    let binding = cursor.snapshot_binding_matches(owner);
    if binding == Some(false) { return Err(ValueError::invariant("worksheet cursor belongs to a different snapshot")); }
    let release_bytes = cursor.next_release_bytes();
    if release_bytes != 0 {
        return Ok(RetirementDemand { copy_bytes: size_of::<Vec<u8>>() + size_of::<bool>(), release_bytes, depth: 1, ..Default::default() });
    }
    if binding == Some(true) {
        return Ok(RetirementDemand { copy_bytes: size_of::<Option<Weak<XlsxSnapshot>>>() + size_of::<bool>(), depth: 1, ..Default::default() });
    }
    Ok(RetirementDemand { copy_bytes: size_of::<Option<Box<WorksheetAddressCursor>>>(), release_bytes: Layout::new::<WorksheetAddressCursor>().size(), depth: 1, ..Default::default() })
}

/// ♻ Releases one original cursor resource while its strong Store owner is still live.
pub fn retire_worksheet_cursor(
    slot: &mut Option<Box<WorksheetAddressCursor>>, owner: &XlsxSnapshot, binding: OriginalSourceBinding,
    cx: &mut StepContext<'_>,
) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    if !binding.matches(cx) || !cx.original_retirement_active() {
        return Err(ValueError::invariant("worksheet cursor close requires its original retirement source").into());
    }
    if slot.is_none() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
    let demand = worksheet_cursor_close_demand(slot, owner)?;
    close_original_source_effect_step(cx, demand, |effect: &mut RetainedAllocationEffect<'_>| {
        let result = (|| {
            if effect.remaining_work_units()? == 0 || !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let cursor = slot.as_mut().expect("checked original worksheet cursor");
            if cursor.next_release_bytes() > 0 {
                if cursor.release_storage(demand.release_bytes) != demand.release_bytes {
                    return Err(ValueError::invariant("worksheet scratch release quote changed"));
                }
            } else if cursor.snapshot_binding_matches(owner).is_some() {
                cursor.retire_snapshot_binding(owner).map_err(ValueError::invariant)?;
            } else {
                drop(slot.take());
            }
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress {
                copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default()
            }))
        })();
        RetainedWorkPoll::Complete(RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result, work: effect.performed_work() })
    })
}
