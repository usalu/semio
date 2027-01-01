//! 📨️ Bounded mounted recipient slots for private visible-row thumbnails.
use crate::candidate::{RasterInstanceOwner, VisibleCandidate, validate::{ValidatedVisibleCandidate, VisibleCandidateValidation}};
use crate::private_work::{PrivateStep, PrivateThumbnailWork};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_plugin::{AppRenderOperationContext, ArtifactInstanceOperationOwnerHandle, ArtifactPendingView, PluginLifecycleFailure, PluginLifecycleStep};
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_plugin::reactor::jobs::JobStep;
use semio_plugin::plugin_app_close_prelude::{Effect, store::os_store::snapshot_read::SnapshotRead};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_ui_contract::UiText;
use std::{cell::RefCell, mem::size_of};

#[path = "👷️job/🦀️.rs"]
pub mod job;
#[path = "🧹️retire/🦀️.rs"]
mod retire;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Prepared, Running, Ready, Accepted, Cancelling, Retiring }

struct Slot {
    instance: u32,
    job: u64,
    frontier: VisibleCandidate,
    owner: Option<ArtifactInstanceOperationOwnerHandle>,
    validator: Option<VisibleCandidateValidation>,
    work: Option<PrivateThumbnailWork>,
    read: Option<SnapshotRead<RasterSnapshot>>,
    candidate: Option<ValidatedVisibleCandidate>,
    text: Option<UiText>,
    effects: Option<Vec<Effect>>,
    phase: Phase,
    acknowledged: bool,
    retirement: retire::RecipientRetirement,
}

struct Registry { slots: [Option<Slot>; 8], next: u64, retry: [Option<u32>; 8] }
impl Default for Registry {
    fn default() -> Self { Self { slots: std::array::from_fn(|_| None), next: 0, retry: [None; 8] } }
}
thread_local! { static SLOTS: RefCell<Registry> = RefCell::new(Registry::default()); }

const TAG: u64 = 0x5254 << 48;
const INPUT_BYTES: usize = 9;
const SCAN_WORK: u64 = 16;

fn state_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Phase>(), depth: 1, ..Default::default() }
}

fn pay(cx: &mut StepContext<'_>, demand: RetirementDemand, work: u64, closing: bool) -> Result<bool, OriginalTurnFailure> {
    let yield_now = if closing { cx.retirement_should_yield() } else { cx.should_yield() || cx.is_cancelled() };
    if yield_now || cx.fuel_remaining() < work || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })?;
    cx.consume_fuel(work);
    Ok(true)
}

impl VisibleCandidate {
    fn is_current(self, operation: AppRenderOperationContext, snapshot: &RasterSnapshot, incarnation: u64) -> bool {
        self.incarnation == incarnation && self.snapshot == std::ptr::from_ref(snapshot) as usize &&
            self.generation == operation.generation.0 && self.revision == operation.canonical_base_revision
    }
}

impl Slot {
    fn matches_owner(&self, owner: &ArtifactInstanceOperationOwnerHandle) -> bool {
        self.owner.as_ref().is_some_and(|alias| alias.same_original_owner(owner))
    }

    fn retirement_slots(&mut self) -> (&mut retire::RecipientRetirement, retire::RecipientRetirementSlots<'_>) {
        (&mut self.retirement, retire::RecipientRetirementSlots {
            work: &mut self.work, validator: &mut self.validator, candidate: &mut self.candidate,
            text: &mut self.text, effects: &mut self.effects, read: &mut self.read, owner: &mut self.owner,
        })
    }

    fn close_demand(&mut self, body: usize) -> Result<RetirementDemand, ValueError> {
        let (retirement, slots) = self.retirement_slots();
        if retirement.terminal_is_empty(&slots) { return Ok(state_demand()); }
        retirement.next_demand(&slots, body)
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let (retirement, mut slots) = self.retirement_slots();
        if !retirement.terminal_is_empty(&slots) {
            retirement.step(&mut slots, cx)?;
            return Ok(false);
        }
        pay(cx, state_demand(), 1, true)
    }

    fn admit_result(&mut self, owner: &ArtifactInstanceOperationOwnerHandle, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        owner.with_original_mut(|instance: &mut RasterInstanceOwner| {
            if self.phase == Phase::Ready {
                if !instance.admit_cache(cx)? { return Ok(()); }
                let Some(cache) = instance.cache_mut() else { return Ok(()) };
                if !cache.publish(&mut self.candidate, &mut self.text, cx)? { return Ok(()); }
                self.phase = Phase::Accepted;
            }
            if instance.request_refresh(self.instance, cx)? { self.phase = Phase::Retiring; }
            Ok(())
        })?;
        Ok(())
    }
}

/// 🔗️ Funds a private recipient and accepts completed output only at the actor's current source.
pub fn prepare(owner: &ArtifactInstanceOperationOwnerHandle, operation: AppRenderOperationContext, snapshot: &RasterSnapshot, incarnation: u64, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < SCAN_WORK { return Ok(false); }
    cx.consume_fuel(SCAN_WORK);
    SLOTS.with(|registry| {
        let mut registry = registry.borrow_mut();
        if let Some(slot) = registry.slots.iter_mut().flatten().find(|slot| slot.instance == operation.app_instance_id) {
            let current = slot.matches_owner(owner) && slot.frontier.is_current(operation, snapshot, incarnation);
            return match slot.phase {
                Phase::Prepared if current => Ok(true),
                Phase::Ready | Phase::Accepted if current && slot.acknowledged => { slot.admit_result(owner, cx)?; Ok(false) },
                Phase::Prepared | Phase::Ready | Phase::Accepted | Phase::Running if !current => {
                    if pay(cx, state_demand(), 1, false)? {
                        slot.phase = if slot.phase == Phase::Running { Phase::Cancelling } else { Phase::Retiring };
                    }
                    Ok(false)
                }
                _ => Ok(false),
            };
        }
        let Some(index) = registry.slots.iter().position(Option::is_none) else { return Ok(false) };
        let Some(next) = registry.next.checked_add(1).filter(|next| *next < (1 << 48)) else { return Ok(false) };
        let demand = RetirementDemand {
            copy_bytes: size_of::<Slot>() + size_of::<Option<VisibleCandidate>>() + INPUT_BYTES + job::KIND.len(),
            capacity_bytes: size_of::<Effect>() + INPUT_BYTES + job::KIND.len(),
            depth: 1, ..Default::default()
        };
        let frontier = owner.with_original_mut(|instance: &mut RasterInstanceOwner| {
            let Some(frontier) = instance.peek(cx)? else { return Ok(None) };
            let mut covered = false;
            if let Some(cache) = instance.cache() {
                let work = super::cache::ROWS as u64 + cache.len() as u64 * 40;
                if cx.fuel_remaining() < work + 40 { return Ok(None); }
                cx.consume_fuel(work);
                covered = cache.contains_frontier(frontier);
            }
            if covered || !frontier.is_current(operation, snapshot, incarnation) {
                instance.discard(frontier, cx)?;
                return Ok(None);
            }
            let take = RasterInstanceOwner::candidate_demand();
            let grant = cx.retained_grant();
            if cx.fuel_remaining() < 41 || grant.maximum_items < 2 || grant.maximum_copy_bytes < demand.copy_bytes + take.copy_bytes { return Ok(None); }
            if !pay(cx, demand, 1, false)? { return Ok(None); }
            instance.take(frontier, cx)
        })?.flatten();
        let Some(frontier) = frontier else { return Ok(false) };
        let job = TAG | next;
        let mut input = Vec::with_capacity(INPUT_BYTES);
        input.push(index as u8);
        input.extend(job.to_le_bytes());
        let mut effects = Vec::with_capacity(1);
        effects.push(Effect::SpawnJob { job, kind: job::KIND.to_owned(), input, placement: semio_plugin::plugin_app_close_prelude::JobPlacement::Isolated });
        registry.slots[index] = Some(Slot {
            instance: operation.app_instance_id, job, frontier, owner: Some(owner.clone()), validator: None,
            work: None, read: None, candidate: None, text: None, effects: Some(effects),
            phase: Phase::Prepared, acknowledged: false, retirement: Default::default(),
        });
        registry.next = next;
        Ok(true)
    })
}

/// 📬️ Moves the already funded effect and admitted committed lease into the same recipient.
pub fn reconcile(owner: &ArtifactInstanceOperationOwnerHandle, doc: &ArtifactPendingView<'_, RasterSnapshot>) -> Vec<Effect> {
    let operation = doc.render_operation();
    SLOTS.with(|registry| {
        let mut registry = registry.borrow_mut();
        let Some(slot) = registry.slots.iter_mut().flatten().find(|slot| slot.instance == operation.app_instance_id && slot.phase == Phase::Prepared && slot.matches_owner(owner)) else { return Vec::new() };
        let Some(incarnation) = doc.committed_incarnation() else { return Vec::new() };
        if !slot.frontier.is_current(operation, doc.snapshot, incarnation) { return Vec::new(); }
        let Ok(read) = doc.take_snapshot_read() else { return Vec::new() };
        slot.read = Some(read);
        slot.phase = Phase::Running;
        slot.effects.take().expect("prepared recipient owns its spawn effect")
    })
}

fn with_slot<R>(index: u8, job: u64, visit: impl FnOnce(Option<&mut Slot>) -> R) -> R {
    SLOTS.with(|registry| visit(registry.borrow_mut().slots.get_mut(usize::from(index)).and_then(Option::as_mut).filter(|slot| slot.job == job)))
}

fn job_matches(index: u8, job: u64) -> bool {
    with_slot(index, job, |slot| slot.is_some_and(|slot| slot.phase == Phase::Running || slot.phase == Phase::Cancelling))
}

fn job_step(index: u8, job: u64, cx: &mut StepContext<'_>) -> Result<JobStep, OriginalTurnFailure> {
    with_slot(index, job, |slot| {
        let Some(slot) = slot else { return Ok(JobStep::Done(Vec::new())); };
        if slot.phase != Phase::Running { return Ok(JobStep::Done(Vec::new())); }
        let read = slot.read.as_ref().expect("running recipient has an original lease");
        if slot.work.is_none() {
            if slot.validator.is_none() {
                slot.validator = VisibleCandidateValidation::admit(slot.frontier, cx)?;
            } else {
                slot.work = PrivateThumbnailWork::admit(&mut slot.validator, cx)?;
            }
            return Ok(JobStep::Running(None));
        }
        let work = slot.work.as_mut().expect("original thumbnail work was admitted");
        let incarnation = slot.frontier.incarnation;
        match work.step(read, incarnation, cx)? {
            PrivateStep::Pending => Ok(JobStep::Running(None)),
            PrivateStep::Refused => {
                if !pay(cx, state_demand(), 1, false)? { return Ok(JobStep::Running(None)); }
                slot.phase = Phase::Retiring;
                Ok(JobStep::Done(Vec::new()))
            }
            PrivateStep::Ready => {
                if !work.take_output_into(read, incarnation, &mut slot.candidate, &mut slot.text, cx)? {
                    return Ok(JobStep::Running(None));
                }
                slot.phase = Phase::Ready;
                Ok(JobStep::Done(Vec::new()))
            }
        }
    })
}

fn job_cancel(index: u8, job: u64) {
    with_slot(index, job, |slot| {
        if let Some(slot) = slot.filter(|slot| matches!(slot.phase, Phase::Running | Phase::Ready)) {
            slot.phase = Phase::Cancelling;
        }
    });
}

fn job_is_closed(index: u8, job: u64) -> bool {
    with_slot(index, job, |slot| slot.is_none_or(|slot| slot.phase != Phase::Running))
}

fn job_retirement_demand(index: u8, job: u64, _body: usize) -> Result<RetirementDemand, ValueError> {
    Ok(with_slot(index, job, |_| state_demand()))
}

fn job_close_step(index: u8, job: u64, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    if pay(cx, state_demand(), 1, true)? { job_cancel(index, job); }
    Ok(())
}

fn job_release_ack(index: u8, job: u64) {
    with_slot(index, job, |slot| {
        if let Some(slot) = slot {
            slot.acknowledged = true;
            if slot.phase == Phase::Cancelling { slot.phase = Phase::Retiring; }
        }
    });
}

fn retiring(slot: &Slot, instance: u32) -> bool { slot.instance == instance && slot.phase == Phase::Retiring }

/// 🧹️ Reports whether a mounted actor owes retirement work.
pub fn maintenance_pending(instance: u32) -> bool {
    SLOTS.with(|registry| registry.borrow().slots.iter().flatten().any(|slot| retiring(slot, instance)))
}

/// 📏️ Quotes the selected recipient's exact next retirement action.
pub fn retirement_demand(instance: u32, body: usize, closing: bool) -> Result<RetirementDemand, ValueError> {
    SLOTS.with(|registry| match registry.borrow_mut().slots.iter_mut().flatten().find(|slot| retiring(slot, instance) || closing && slot.instance == instance) {
        Some(slot) if slot.phase != Phase::Retiring => Ok(state_demand()),
        Some(slot) => slot.close_demand(body),
        None => Ok(Default::default()),
    })
}

/// ♻️ Returns one owned recipient component in a funded actor maintenance turn.
pub fn retire(instance: u32, cx: &mut StepContext<'_>, closing: bool) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
    SLOTS.with(|registry| {
        let mut registry = registry.borrow_mut();
        let Some(entry) = registry.slots.iter_mut().find(|entry| entry.as_ref().is_some_and(|slot| retiring(slot, instance) || closing && slot.instance == instance)) else {
            return Ok(PluginLifecycleStep::Complete(Default::default()));
        };
        let before = cx.retained_progress();
        let slot = entry.as_mut().expect("retirement selected an occupied recipient");
        if slot.phase != Phase::Retiring {
            if pay(cx, state_demand(), 1, true)? { slot.phase = Phase::Retiring; }
        } else if slot.close_step(cx)? {
            *entry = None;
        }
        let after = cx.retained_progress();
        let progress = RetainedCloneProgress {
            copied_items: after.copied_items - before.copied_items,
            copied_bytes: after.copied_bytes - before.copied_bytes,
            retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes,
            released_bytes: after.released_bytes - before.released_bytes,
        };
        if entry.is_some() { return Ok(PluginLifecycleStep::Progress(progress)); }
        if !closing { registry.request_retry(instance); }
        Ok(PluginLifecycleStep::Complete(progress))
    })
}

impl Registry {
    fn request_retry(&mut self, instance: u32) {
        if self.retry.contains(&Some(instance)) { return; }
        if let Some(slot) = self.retry.iter_mut().find(|slot| slot.is_none()) { *slot = Some(instance); }
    }
}

/// 🔔️ Wakes the actor after a completed render nominates an image.
pub fn note_candidate(instance: u32) { SLOTS.with(|registry| registry.borrow_mut().request_retry(instance)); }

/// 📬️ Returns a pending wakeup for this exact actor.
pub fn take_retry(instance: u32) -> bool {
    SLOTS.with(|registry| {
        let mut registry = registry.borrow_mut();
        let Some(slot) = registry.retry.iter_mut().find(|slot| **slot == Some(instance)) else { return false };
        *slot = None;
        true
    })
}

/// 🚪️ Reports whether every retained recipient belonging to this actor has returned.
pub fn terminal_is_empty(instance: u32) -> bool {
    SLOTS.with(|registry| registry.borrow().slots.iter().flatten().all(|slot| slot.instance != instance))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
