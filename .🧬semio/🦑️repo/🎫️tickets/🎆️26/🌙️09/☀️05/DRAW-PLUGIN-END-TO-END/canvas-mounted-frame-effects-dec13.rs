//! 🎞️ Frame-wide ownership and bounded retirement for mounted Canvas scene payloads.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use semio_ui_wgpu_hosting::scene_slots::SceneFrameEffects;
use std::any::Any;

/// 🧱 Maximum Canvas payloads admitted into one private frame.
pub const CANVAS_FRAME_SLOTS: usize = 16;

/// 🧩 One independently metered private Canvas scene.
pub trait CanvasMountedPayload: Any + Send {
    fn matches_slot(&self, slot: &semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>) -> bool;
    fn paint_step(&mut self, slot: &semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>, cursor: &mut semio_ui_wgpu_hosting::scene_slots::ScenePaintCursor, ctx: &mut semio_renderer_wgpu_contracts::FrameworkWidgetContext<'_>, grant: RetainedCloneGrant, progress: &mut RetainedCloneProgress) -> semio_ui_wgpu_hosting::scene_slots::ScenePaintStep;
    fn next_prepare_demand(&self) -> RetainedCloneGrant;
    fn prepare_step(&mut self, grant: RetainedCloneGrant) -> (Result<bool, ()>, RetainedCloneProgress);
    fn next_close_demand(&self) -> RetainedCloneGrant;
    fn close_step(&mut self, grant: RetainedCloneGrant) -> (bool, RetainedCloneProgress);
}

/// 🧺 Keeps all Canvas scenes private in the one frame-owned output slot.
pub struct CanvasMountedFrameEffects {
    slots: [Option<Box<dyn CanvasMountedPayload>>; CANVAS_FRAME_SLOTS],
    len: usize,
    preparing: usize,
    prepared: bool,
    failed: bool,
    closing: bool,
    child_empty: bool,
}

fn covers(grant: RetainedCloneGrant, demand: RetainedCloneGrant) -> bool {
    grant.maximum_items >= demand.maximum_items && grant.maximum_copy_bytes >= demand.maximum_copy_bytes
        && grant.maximum_capacity_bytes >= demand.maximum_capacity_bytes && grant.maximum_release_bytes >= demand.maximum_release_bytes
        && grant.maximum_depth >= demand.maximum_depth
}

impl CanvasMountedFrameEffects {
    /// 📦 Creates an empty aggregate; callers account for its box before installation.
    pub fn new() -> Self {
        Self { slots: std::array::from_fn(|_| None), len: 0, preparing: 0, prepared: false, failed: false, closing: false, child_empty: false }
    }

    /// 📥 Admits one already-owned scene or returns it untouched.
    pub fn push(&mut self, payload: Box<dyn CanvasMountedPayload>) -> Result<(), Box<dyn CanvasMountedPayload>> {
        if self.closing || self.prepared || self.failed || self.preparing != 0 || self.len == CANVAS_FRAME_SLOTS { return Err(payload); }
        self.slots[self.len] = Some(payload);
        self.len += 1;
        Ok(())
    }

    /// 🔎 Reborrows a particular active scene without transferring its ownership.
    pub fn get_mut<T: CanvasMountedPayload>(&mut self, index: usize) -> Option<&mut T> {
        if self.closing || self.prepared || self.failed || index >= self.len { return None; }
        (self.slots[index].as_deref_mut()? as &mut dyn Any).downcast_mut()
    }

    /// 🎨 Advances the uniquely bound private scene without mounting global state.
    pub fn paint_slot(&mut self, slot: &semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>, cursor: &mut semio_ui_wgpu_hosting::scene_slots::ScenePaintCursor, ctx: &mut semio_renderer_wgpu_contracts::FrameworkWidgetContext<'_>, grant: RetainedCloneGrant, progress: &mut RetainedCloneProgress) -> semio_ui_wgpu_hosting::scene_slots::ScenePaintStep {
        use semio_ui_wgpu_hosting::scene_slots::ScenePaintStep;
        if self.closing || self.prepared || self.failed || self.preparing != 0 { return ScenePaintStep::Fault; }
        let mut found = None;
        for (index, payload) in self.slots.iter().enumerate() {
            if payload.as_deref().is_some_and(|payload| payload.matches_slot(slot)) {
                if found.is_some() { return ScenePaintStep::Fault; }
                found = Some(index);
            }
        }
        let Some(index) = found else { return ScenePaintStep::Fault };
        self.slots[index].as_deref_mut().expect("occupied scene slot").paint_step(slot, cursor, ctx, grant, progress)
    }

    /// 📋 Advances at most one funded preparation step.
    pub fn prepare_step(&mut self, grant: RetainedCloneGrant) -> (Result<bool, ()>, RetainedCloneProgress) {
        if self.closing || self.failed { return (Err(()), RetainedCloneProgress::default()); }
        if self.prepared { return (Ok(true), RetainedCloneProgress::default()); }
        if self.preparing == self.len { self.prepared = true; return (Ok(true), RetainedCloneProgress::default()); }
        let payload = self.slots[self.preparing].as_deref_mut().expect("occupied scene slot");
        if !covers(grant, payload.next_prepare_demand()) { return (Ok(false), RetainedCloneProgress::default()); }
        let (result, progress) = payload.prepare_step(grant);
        match result {
            Ok(true) => { self.preparing += 1; (Ok(false), progress) }
            Ok(false) => (Ok(false), progress),
            Err(()) => { self.failed = true; (Err(()), progress) }
        }
    }

    /// 🔓 Transfers a prepared scene to the enclosing unpublished frame.
    pub fn take_prepared(&mut self, index: usize) -> Option<Box<dyn CanvasMountedPayload>> {
        if !self.prepared || self.failed || self.closing || index >= self.len { return None; }
        self.slots[index].take()
    }
}

impl SceneFrameEffects for CanvasMountedFrameEffects {
    fn next_prepare_demand(&self) -> RetainedCloneGrant {
        if self.prepared || self.failed || self.closing || self.preparing == self.len { return RetainedCloneGrant::default(); }
        self.slots[self.preparing].as_deref().expect("occupied scene slot").next_prepare_demand()
    }

    fn next_close_demand(&self) -> RetainedCloneGrant {
        let Some(payload) = self.slots.iter().rev().flatten().next() else { return RetainedCloneGrant::default() };
        if self.child_empty {
            RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: std::mem::size_of_val(payload.as_ref()), maximum_depth: 1, ..Default::default() }
        } else { payload.next_close_demand() }
    }

    fn close_step(&mut self, grant: RetainedCloneGrant) -> (bool, RetainedCloneProgress) {
        self.closing = true;
        let Some(index) = self.slots.iter().rposition(Option::is_some) else { return (true, RetainedCloneProgress::default()) };
        let demand = self.next_close_demand();
        if !covers(grant, demand) { return (false, RetainedCloneProgress::default()); }
        if self.child_empty {
            self.slots[index] = None;
            self.child_empty = false;
            return (false, RetainedCloneProgress { released_bytes: demand.maximum_release_bytes, ..Default::default() });
        }
        let (empty, progress) = self.slots[index].as_deref_mut().expect("occupied scene slot").close_step(grant);
        self.child_empty = empty;
        (false, progress)
    }
}
