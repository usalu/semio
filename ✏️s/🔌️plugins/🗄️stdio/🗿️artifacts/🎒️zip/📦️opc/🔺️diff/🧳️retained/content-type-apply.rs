//! 🔄 Applies one retained OPC content-type edit inside the Store's private Post.

use super::{OpcContentTypes, content_type_post::OpcContentTypePostCheck, retained_content_type::{OpcContentTypeIndexEdit, OpcContentTypeMove, OpcContentTypePreflight, OpcContentTypePreflightSource, OpcContentTypeRemove}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, native_decoding::OriginalConstructionPostProof, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_os_kernel::RetainedDiffPreflightAdvance;
use std::mem::size_of;

#[path = "content-type-apply-authored.rs"]
mod authored;
use authored::AuthoredPlan;

use super::tracked_post::TrackedPost;

enum PhysicalEdit {
    Move(OpcContentTypeMove),
    Remove(OpcContentTypeRemove),
}

impl PhysicalEdit {
    fn final_effect(&self) -> bool {
        match self { Self::Move(edit) => edit.final_swap(), Self::Remove(edit) => edit.final_removal() }
    }

    fn complete(&self) -> bool {
        match self { Self::Move(edit) => edit.complete(), Self::Remove(edit) => edit.displaced().is_some() }
    }

    fn quote(&self) -> (RetirementDemand, u64) {
        match self { Self::Move(edit) => edit.quote(false), Self::Remove(edit) => edit.quote(false) }
    }

    fn check(&self, post: &OpcContentTypes, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        match self { Self::Move(edit) => edit.check(post, effect), Self::Remove(edit) => edit.check_removed(post, effect) }
    }

    fn advance(&mut self, post: &mut OpcContentTypes, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        match self { Self::Move(edit) => edit.advance(post, false, effect).result, Self::Remove(edit) => edit.advance(post, false, effect).result }
    }
}

#[derive(Default)]
/// 🧳 Drives one paid content-type edit and its tracked Post settlement.
pub struct ContentTypePlan {
    scan: Option<OpcContentTypePreflight>,
    verification: Option<OpcContentTypePostCheck>,
    movement: Option<PhysicalEdit>,
    authored: AuthoredPlan,
    receipt: TrackedPost,
}

impl ContentTypePlan {
    pub fn preflight_quote(&self, body: usize, maximum: u64) -> (RetirementDemand, u64) {
        match &self.scan {
            None => (OpcContentTypePreflight::birth_demand(), 1),
            Some(scan) if !scan.ready() => scan.quote(scan_units(body, maximum)),
            Some(_) => OpcContentTypePostCheck::quote(scan_units(body, maximum)),
        }
    }

    pub fn preflight<D: OpcContentTypePreflightSource>(&mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>, post: RetainedCloneRef<'_, D::Base>, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedDiffPreflightAdvance, ValueError> {
        let (demand, work) = self.preflight_quote(body, maximum);
        if !granted(effect, demand, work, maximum)? { return Ok(RetainedDiffPreflightAdvance::Progress(Default::default())); }
        let Some(scan) = &mut self.scan else {
            self.scan = OpcContentTypePreflight::begin(diff, before, effect).result?;
            return Ok(RetainedDiffPreflightAdvance::Progress(if self.scan.is_some() { progress(demand) } else { Default::default() }));
        };
        let units = scan_units(body, maximum);
        if !scan.ready() { return scan.advance(diff, before, units, effect).result.map(|step| RetainedDiffPreflightAdvance::Progress(step.progress())); }
        let checked = OpcContentTypePostCheck::advance(&mut self.verification, scan, diff, before, post, units, effect)?;
        Ok(match checked {
            RetainedCloneStep::Complete(receipt) => RetainedDiffPreflightAdvance::Ready(receipt, true),
            RetainedCloneStep::Progress(receipt) => RetainedDiffPreflightAdvance::Progress(receipt),
        })
    }

    pub fn commit_quote<D: OpcContentTypePreflightSource>(&self, _: RetainedCloneRef<'_, D>, post: &D::Base) -> Result<(RetirementDemand, u64), ValueError> {
        let local = if let Some(movement) = &self.movement {
            if movement.complete() { return Ok((RetirementDemand { depth: 1, ..Default::default() }, 1)); }
            movement.quote()
        } else if let Some(edit) = &self.authored.edit {
            edit.quote()
        } else {
            let check = self.verification.as_ref().ok_or_else(changed)?;
            let (_, selected) = check.selection_ready()?;
            return if matches!(selected, OpcContentTypeIndexEdit::Insert(_) | OpcContentTypeIndexEdit::Modify(_)) {
                self.authored.quote::<D>(check, D::content_types(post))
            } else {
                Ok((Self::birth_demand(), 1))
            };
        };
        let (mut demand, mut work) = local;
        if self.final_effect() {
            demand.copy_bytes += TrackedPost::demand().copy_bytes;
            work += 1;
        }
        Ok((demand, work))
    }

    pub fn commit<D: OpcContentTypePreflightSource>(&mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>, post: &mut D::Base, maximum: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.receipt.empty() { return Err(changed()); }
        let (demand, work) = self.commit_quote(diff, post)?;
        if !granted(effect, demand, work, maximum)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let scan = self.scan.as_ref().ok_or_else(changed)?;
        let selected = scan.authorized(diff, before, effect)?.ok_or_else(changed)?;
        let types = D::content_types_mut(post);
        if self.movement.is_none() && self.authored.edit.is_none() {
            let verification = self.verification.as_mut().ok_or_else(changed)?;
            let receipt = match selected {
                OpcContentTypeIndexEdit::Move { .. } => {
                    self.movement = scan.begin_move(verification, diff, before, types, effect).result?.map(PhysicalEdit::Move);
                    OpcContentTypeMove::birth_demand()
                }
                OpcContentTypeIndexEdit::Remove(_) => {
                    self.movement = OpcContentTypeRemove::begin(scan, verification, diff, before, types, effect).result?.map(PhysicalEdit::Remove);
                    OpcContentTypeRemove::birth_demand()
                }
                OpcContentTypeIndexEdit::Insert(_) | OpcContentTypeIndexEdit::Modify(_) =>
                    return self.authored.advance(verification, scan, diff, before, types, effect),
            };
            return Ok(RetainedCloneStep::Progress(if self.movement.is_some() { progress(receipt) } else { Default::default() }));
        }
        if self.movement.as_ref().is_some_and(PhysicalEdit::complete) {
            self.check_physical(types, effect)?;
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            return Ok(RetainedCloneStep::Complete(Default::default()));
        }
        let identity = if self.final_effect() {
            let Some(identity) = self.receipt.reserve(effect)? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
            Some(identity)
        } else {
            None
        };
        let step = if let Some(movement) = &mut self.movement {
            movement.advance(types, effect)?
        } else {
            self.authored.edit.as_mut().ok_or_else(changed)?.advance(types, false, effect)?
        };
        if let (RetainedCloneStep::Complete(_), Some(identity)) = (&step, identity) {
            self.receipt.record(identity);
            return Ok(RetainedCloneStep::Complete(progress(demand)));
        }
        Ok(step)
    }

    fn final_effect(&self) -> bool {
        self.movement.as_ref().is_some_and(PhysicalEdit::final_effect)
            || self.authored.edit.as_ref().is_some_and(super::content_type_edit::OpcContentTypePhysicalEdit::final_step)
    }

    fn check_physical(&self, post: &OpcContentTypes, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if let Some(movement) = &self.movement { return movement.check(post, effect); }
        self.authored.edit.as_ref().ok_or_else(changed)?.check(post, effect)
    }

    pub fn post_demand(&self) -> Option<(RetirementDemand, u64)> {
        (self.receipt.empty() && self.final_effect()).then_some((TrackedPost::demand(), 2))
    }

    pub fn post_pending(&self) -> bool { self.receipt.pending() }

    pub fn acknowledge<D: OpcContentTypePreflightSource>(&mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>, post: &D::Base, proof: &OriginalConstructionPostProof<'_>, effect: &mut RetainedAllocationEffect<'_>, recover: bool) -> Result<RetainedCloneProgress, ValueError> {
        let movement = &self.movement;
        let authored = &self.authored;
        let scan = self.scan.as_ref().ok_or_else(changed)?;
        self.receipt.acknowledge(proof, effect, recover, |effect| {
            if scan.authorized(diff, before, effect)?.is_none() { return Err(changed()); }
            let types = D::content_types(post);
            if let Some(movement) = movement { return movement.check(types, effect); }
            authored.edit.as_ref().ok_or_else(changed)?.check(types, effect)
        })
    }

    pub fn empty(&self) -> bool { self.scan.is_none() && self.verification.is_none() && self.movement.is_none() && self.authored.empty() && self.receipt.empty() }

    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(PhysicalEdit::Remove(edit)) = &self.movement {
            if let Some(demand) = edit.release_demand()? { return Ok(demand); }
        }
        if let Some(demand) = self.authored.release_demand()? { return Ok(demand); }
        Ok(RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() })
    }

    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.post_pending() { return Err(changed()); }
        if let Some(PhysicalEdit::Remove(edit)) = &mut self.movement {
            if edit.displaced().is_some() { return edit.release(effect); }
        }
        if self.authored.release_demand()?.is_some() { return self.authored.release(effect); }
        let demand = self.close_demand()?;
        if !granted(effect, demand, 1, 1)? || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        *self = Self::default();
        Ok(RetainedCloneStep::Progress(progress(demand)))
    }

    fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: OpcContentTypeMove::birth_demand().copy_bytes.max(OpcContentTypeRemove::birth_demand().copy_bytes), depth: 1, ..Default::default() }
    }

}

fn scan_units(body: usize, maximum: u64) -> usize {
    body.min(usize::try_from(maximum.saturating_sub(1)).unwrap_or(usize::MAX))
}

fn granted(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64, maximum: u64) -> Result<bool, ValueError> {
    Ok(work != 0 && work <= maximum && effect.remaining_work_units()? >= work && retained_clone_grant_admits(effect.grant(), demand))
}

fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn changed() -> ValueError { ValueError::invariant("OPC content-type edit changed its original Post") }
