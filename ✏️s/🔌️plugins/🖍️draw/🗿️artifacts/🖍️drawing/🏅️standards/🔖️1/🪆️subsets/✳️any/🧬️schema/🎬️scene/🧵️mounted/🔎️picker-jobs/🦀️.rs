//! 🔎️ Runs only the thumbnails requested from the exact published Draw scene.
use super::*;
use semio_framework_pixels::png_encoding::PagedPngDataUri;
use semio_s_artifact_draw_drawing_scene_canvas_output::picker_previews::PreviewRun;
pub use semio_s_artifact_draw_drawing_scene_canvas_output::picker_previews::PickerInterest;

const KIND: &str = "semio.draw.picker-previews";
thread_local! { static REGISTERED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

pub(super) fn initialize() {
    if !REGISTERED.with(std::cell::Cell::get) && semio_plugin::reactor::jobs::register_bounded_job_kind(KIND, BoundedJobFactory { admit, demands }) {
        REGISTERED.with(|registered| registered.set(true));
    }
}

pub(super) fn schedule(registry: &mut Registry, instance: &Instance) -> Option<Effect> {
    let next = registry.counter.checked_add(1).filter(|next| *next <= COUNTER_MAX)?;
    let job = TAG | next;
    let slot = instance.visual?;
    let mut shell = registry.shells[slot].try_borrow_mut().ok()?;
    let state = shell.as_mut().filter(|state| !state.cancelled && state.identity.matches(instance.identity) && state.previews.needs_job())?;
    state.previews.job = Some(job);
    registry.counter = next;
    Some(Effect::SpawnJob { job, kind: KIND.into(), input: input(slot, instance.identity, job), placement: JobPlacement::Isolated })
}

/// 🖼️ Current lifecycle of one requested picker thumbnail.
pub enum PickerPreview<'a> {
    Pending,
    Unavailable,
    Ready { build: u64, source: &'a PagedPngDataUri },
}

/// 🔎️ Borrows the preview state of an exact current raster.
pub fn with_picker_preview<R>(render: Option<AppRenderOperationContext>, ordinal: usize, matches_key: impl FnOnce(&str) -> bool, read: impl FnOnce(PickerPreview<'_>) -> R) -> R {
    let Some(render) = render else { return read(PickerPreview::Pending); };
    let identity = identity(render);
    let (shell, failed) = picker_visual(identity);
    let missing = || if failed { PickerPreview::Unavailable } else { PickerPreview::Pending };
    let Some(shell) = shell else { return read(missing()); };
    let Ok(owner) = shell.try_borrow() else { return read(PickerPreview::Pending); };
    let Some(state) = owner.as_ref().filter(|state| !state.cancelled && state.identity.matches(identity)) else { return read(missing()); };
    if state.visual.as_ref().and_then(|scene| scene.plan.assets.get(ordinal)).is_none_or(|asset| !matches_key(&asset.id)) { return read(PickerPreview::Unavailable); }
    if let Some(preview) = state.previews.get(ordinal) { return read(PickerPreview::Ready { build: state.job_id, source: preview }); }
    if state.previews.is_settled(ordinal) { return read(PickerPreview::Unavailable); }
    read(PickerPreview::Pending)
}

fn picker_visual(identity: SceneIdentity) -> (Option<Rc<RefCell<Option<State>>>>, bool) {
    MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let Some(instance) = registry.instance(identity.instance).filter(|instance| instance.identity.matches(identity)) else { return (None, false); };
        (instance.visual.map(|slot| registry.shells[slot].clone()), instance.failure.is_some())
    })
}

/// 📥️ Records demand only after the properties projection succeeds.
pub fn set_picker_interest(render: AppRenderOperationContext, interest: PickerInterest) {
    let identity = identity(render);
    let Some(shell) = picker_visual(identity).0 else { return; };
    let Ok(mut owner) = shell.try_borrow_mut() else { return; };
    if let Some(state) = owner.as_mut().filter(|state| !state.cancelled && state.identity.matches(identity)) {
        state.previews.set_interest(interest);
    }
}

/// 🔁️ Allows the legacy panel render path to arm the next pending-effects poll.
pub fn take_picker_retry(instance: u32) -> bool {
    MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let Some(instance) = registry.instance(instance) else { return false; };
        let Some(slot) = instance.visual else { return false; };
        let Ok(mut owner) = registry.shells[slot].try_borrow_mut() else { return false; };
        owner.as_mut().filter(|state| state.identity.matches(instance.identity) && !state.cancelled).is_some_and(|state| state.previews.take_retry())
    })
}

struct PreviewJob {
    shell: Rc<RefCell<Option<State>>>,
    slot: usize,
    identity: SceneIdentity,
    job: u64,
    input: Option<Vec<u8>>,
    restored: Option<Vec<u8>>,
    run: PreviewRun,
}

impl PreviewJob {
    fn current(&self) -> bool {
        MOUNTED.with(|registry| registry.borrow().instance(self.identity.instance).is_some_and(|instance| instance.identity.matches(self.identity) && instance.visual == Some(self.slot)))
    }

    fn refresh(&self) {
        MOUNTED.with(|registry| {
            let mut registry = registry.borrow_mut();
            if let Some(index) = registry.instance_index(self.identity.instance) {
                if let Some(instance) = registry.instances[index].as_mut().filter(|instance| instance.identity.matches(self.identity) && instance.visual == Some(self.slot)) {
                    instance.properties_refresh = true;
                }
            }
        });
    }

    fn clear(&self) {
        let retry = self.shell.try_borrow_mut().ok().is_some_and(|mut owner| {
            let Some(state) = owner.as_mut().filter(|state| state.identity.matches(self.identity) && state.previews.job == Some(self.job)) else { return false; };
            state.previews.finish_job(self.job);
            !state.cancelled && state.previews.needs_job()
        });
        if retry { self.refresh(); }
    }

}

impl BoundedJob for PreviewJob {
    fn step(&mut self, _: &mut IoRunControl<'_, '_>, _: &mut SqliteSnapshotControl<'_>, cx: &mut StepContext<'_>) -> Result<JobStep, OriginalTurnFailure> {
        if !self.current() || cx.is_cancelled() { self.cancel(); return Ok(JobStep::Done(Vec::new())); }
        let Ok(mut owner) = self.shell.try_borrow_mut() else { return Ok(JobStep::Running(None)); };
        let Some(state) = owner.as_mut().filter(|state| !state.cancelled && state.identity.matches(self.identity) && state.previews.job == Some(self.job)) else { return Ok(JobStep::Done(Vec::new())); };
        let Some(scene) = state.visual.as_ref() else { return Ok(JobStep::Done(Vec::new())); };
        let mut refresh = false;
        let mut done = false;
        let mut failure = None;
        for _ in 0..64 {
            if cx.should_yield() { break; }
            let before = cx.fuel_remaining();
            let (ready, settled) = match self.run.advance(&mut state.previews, &scene.plan.assets, cx) {
                Ok(step) => step,
                Err(error) => {
                    refresh |= self.run.refuse_current(&mut state.previews);
                    failure = Some(error);
                    break;
                }
            };
            refresh |= ready;
            done = settled;
            if ready || done || cx.fuel_remaining() == before { break; }
        }
        if done { state.previews.finish_job(self.job); }
        drop(owner);
        if refresh { self.refresh(); }
        if let Some(error) = failure { return Err(error); }
        Ok(if done { JobStep::Done(Vec::new()) } else { JobStep::Running(None) })
    }

    fn cancel(&mut self) { self.run.cancel(); self.clear(); }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.cancel();
        if !self.run.terminal_is_empty() { self.run.close_step(cx)?; return Ok(false); }
        let grant = cx.retained_grant();
        let bytes = self.input.as_ref().or(self.restored.as_ref()).map_or(0, Vec::capacity);
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_release_bytes < bytes { return Ok(false); }
        if self.input.is_some() { self.input = None; } else if self.restored.is_some() { self.restored = None; }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() })?;
        Ok(self.input.is_none() && self.restored.is_none())
    }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.run.terminal_is_empty() { return self.run.close_demands(body); }
        Ok(RetirementDemand { release_bytes: self.input.as_ref().or(self.restored.as_ref()).map_or(0, Vec::capacity), depth: 1, ..Default::default() })
    }

    fn replay_input(&self) -> Option<&[u8]> { self.input.as_deref() }
    fn terminal_drop_is_shallow(&self) -> bool { self.run.terminal_is_empty() && self.input.is_none() && self.restored.is_none() }
}

fn demands(_: u64, input: &Option<Vec<u8>>, restored: &Option<Vec<u8>>, _: &StepContext<'_>) -> Result<RetainedCloneGrant, ValueError> {
    semio_plugin::reactor::jobs::original_job_admission_demands::<PreviewJob>(input, restored)
}

pub(super) fn admit(job: u64, input: &mut Option<Vec<u8>>, restored: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<Option<Box<dyn BoundedJob>>, ValueError> {
    let (slot, identity) = decode_input(input.as_deref(), job)?;
    let shell = MOUNTED.with(|registry| registry.borrow().shells.get(slot).cloned()).ok_or_else(|| ValueError::invariant("drawing.picker.slot"))?;
    semio_plugin::reactor::jobs::admit_original_job(input, restored, cx, move |input, restored| PreviewJob { shell, slot, identity, job, input: Some(input), restored, run: Default::default() })
}
