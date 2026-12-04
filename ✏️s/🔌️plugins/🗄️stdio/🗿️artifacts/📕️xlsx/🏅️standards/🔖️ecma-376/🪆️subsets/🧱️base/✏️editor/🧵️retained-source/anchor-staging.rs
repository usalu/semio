//! 🧮 Drives paid anchor parts through a stable boxed worksheet insertion node.
use super::{anchor_slot::AnchorSlotBacking,array_row_wrap::FundedArrayRow};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{
    array_anchor::ArrayAnchorParts,array_anchor_funding::FundedArrayAnchor,revision::{WorksheetChildInsertion,XmlNode},
};
use std::mem::size_of;

type Slot = Option<Box<Option<XmlNode>>>;

enum Action {
    Receive(WorksheetChildInsertion), Advance, BoxBirth, Finish, Wrap,
    Unwrap, Reclaim, Seal, Unwind, ReturnParts, BoxRelease, BackingClose,
}

/// 🧷 Keeps the cursor and the actual box address while the revision worker holds the staged node.
#[derive(Default)]
pub struct ArrayAnchorStaging {
    backing: AnchorSlotBacking,
    cursor: Option<FundedArrayAnchor>,
    row: FundedArrayRow,
    slot: Slot,
    site: Option<WorksheetChildInsertion>,
}

impl ArrayAnchorStaging {
    /// 📏 Quotes the next assembly action for the original insertion target.
    pub fn demand(&self, site: WorksheetChildInsertion) -> Result<Option<RetirementDemand>, ValueError> {
        Ok(self.forward(site)?.map(|(_, demand)| demand))
    }

    /// 🧱 Assembles one funded component and leaves the original node in the paid box.
    pub fn advance(&mut self, site: WorksheetChildInsertion, parts: &mut Option<ArrayAnchorParts>, row: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let next = self.forward(site);
        self.execute(next, parts, row, effect)
    }

    /// 🫴 Lends the boxed owner slot for its separately paid transfer and exact handback.
    pub(super) fn boxed_slot(&mut self) -> &mut Slot { &mut self.slot }

    pub(super) fn has_started(&self) -> bool { self.site.is_some() }

    pub(super) fn staged_node(&self) -> Option<&XmlNode> { self.slot.as_deref().and_then(Option::as_ref) }

    pub(super) fn returns_original_box(&self, node: &Option<XmlNode>) -> bool {
        self.slot.is_none() && self.backing.box_is_transferred() && node.is_some() &&
            self.backing.address() == Some(std::ptr::from_ref(node) as usize)
    }

    /// 📉 Quotes the next reverse move or backing release after return of the original box.
    pub fn close_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        Ok(self.closing()?.map(|(_, demand)| demand))
    }

    /// ♻️ Returns the original formula components and optional empty row in bounded turns.
    pub fn close(&mut self, parts: &mut Option<ArrayAnchorParts>, row: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let next = self.closing();
        self.execute(next, parts, row, effect)
    }

    fn forward(&self, site: WorksheetChildInsertion) -> Result<Option<(Action,RetirementDemand)>, ValueError> {
        self.check_box()?;
        if self.site.is_some_and(|expected| expected != site) {
            return Err(ValueError::invariant("original anchor insertion target changed"));
        }
        if self.slot.as_ref().is_some_and(|node| node.is_some()) {
            return Ok((matches!(site, WorksheetChildInsertion::Row { .. }) && !self.row.is_attached())
                .then(|| (Action::Wrap, FundedArrayRow::demand())));
        }
        let Some(cursor) = self.cursor.as_ref() else { return Ok(Some((Action::Receive(site), receive_demand()))); };
        let advance = cursor.advance_demand()?;
        Ok(Some(if advance.copy_bytes != 0 { (Action::Advance, advance) }
            else if self.slot.is_none() { (Action::BoxBirth, self.backing.birth_demand()) }
            else { (Action::Finish, FundedArrayAnchor::finish_demand()) }))
    }

    fn closing(&self) -> Result<Option<(Action,RetirementDemand)>, ValueError> {
        self.check_box()?;
        if self.slot.as_ref().is_some_and(|node| node.is_some()) {
            return Ok(Some(if self.row.is_attached() { (Action::Unwrap, FundedArrayRow::demand()) }
                else { (Action::Reclaim, FundedArrayAnchor::reclaim_demand()) }));
        }
        if let Some(cursor) = self.cursor.as_ref() {
            return Ok(Some(match cursor.close_demand() {
                Err(_) => (Action::Seal, FundedArrayAnchor::seal_demand()),
                Ok(demand) if demand.copy_bytes != 0 => (Action::Unwind, demand),
                Ok(_) => (Action::ReturnParts, return_demand()),
            }));
        }
        if self.slot.is_some() { return Ok(Some((Action::BoxRelease, AnchorSlotBacking::release_box_demand()))); }
        Ok(self.backing.close_demand().map(|demand| (Action::BackingClose, demand)))
    }

    fn check_box(&self) -> Result<(), ValueError> {
        if let Some(slot) = self.slot.as_ref() {
            if !self.backing.box_is_transferred() || self.backing.address() != Some(slot.as_ref() as *const _ as usize) {
                return Err(outstanding());
            }
        } else if self.backing.box_is_transferred() {
            return Err(outstanding());
        }
        Ok(())
    }

    fn execute(&mut self, next: Result<Option<(Action,RetirementDemand)>, ValueError>, parts: &mut Option<ArrayAnchorParts>, row: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let before = effect.performed_work();
        let run = || -> Result<RetainedCloneStep, ValueError> {
            let Some((action, demand)) = next? else { return Ok(RetainedCloneStep::Complete(Default::default())); };
            if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let progress = match action {
                Action::Receive(site) => {
                    let step = FundedArrayAnchor::receive(parts, &mut self.cursor, effect)?;
                    let mut progress = step.progress();
                    if self.cursor.is_some() {
                        self.site = Some(site);
                        progress.copied_bytes += size_of::<Option<WorksheetChildInsertion>>();
                    }
                    return Ok(RetainedCloneStep::Progress(progress));
                }
                Action::Advance => self.cursor.as_mut().expect("selected cursor").advance(effect)?,
                Action::BoxBirth => self.backing.birth(&mut self.slot, effect).result?,
                Action::Finish => self.cursor.as_mut().expect("selected cursor").finish(self.slot.as_deref_mut().expect("selected box"), effect)?,
                Action::Wrap => self.row.attach(row, self.slot.as_deref_mut().expect("selected box"), effect)?,
                Action::Unwrap => self.row.detach(row, self.slot.as_deref_mut().expect("selected box"), effect)?,
                Action::Reclaim => self.cursor.as_mut().expect("selected cursor").reclaim(self.slot.as_deref_mut().expect("selected box"), effect)?,
                Action::Seal => self.cursor.as_mut().expect("selected cursor").begin_close(effect)?,
                Action::Unwind => self.cursor.as_mut().expect("selected cursor").unwind(effect)?,
                Action::ReturnParts => {
                    let step = self.cursor.as_mut().expect("selected cursor").take_parts(parts, effect)?;
                    let mut progress = step.progress();
                    if progress.copied_items != 0 {
                        self.cursor = None;
                        self.site = None;
                        progress.copied_bytes += size_of::<Option<FundedArrayAnchor>>() + size_of::<Option<WorksheetChildInsertion>>();
                    }
                    return Ok(RetainedCloneStep::Progress(progress));
                }
                Action::BoxRelease => self.backing.release_box(&mut self.slot, effect).result?,
                Action::BackingClose => self.backing.close(effect).result?,
            };
            Ok(RetainedCloneStep::Progress(progress.progress()))
        };
        let result = run();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(before) }
    }
}

fn receive_demand() -> RetirementDemand {
    let mut demand = FundedArrayAnchor::receive_demand();
    demand.copy_bytes += size_of::<Option<WorksheetChildInsertion>>();
    demand
}

fn return_demand() -> RetirementDemand {
    let mut demand = FundedArrayAnchor::return_demand();
    demand.copy_bytes += size_of::<Option<FundedArrayAnchor>>() + size_of::<Option<WorksheetChildInsertion>>();
    demand
}

fn outstanding() -> ValueError { ValueError::invariant("return the original staged anchor box before resuming") }
