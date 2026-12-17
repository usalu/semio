
use semio_renderer_wgpu_scene_canvas2d::{CanvasGroupPainter, CanvasPainterClose, CanvasPainterCloseStep};
use semio_renderer_wgpu_scene_state::CanvasSceneUpdate;
use semio_ui_declaration::{layout::ActionDescriptor, ui::SurfaceKind};
use semio_ui_theme::geometry::Rect;
use semio_ui_wgpu_hosting::scene_slots::{ScenePaintCursor, ScenePaintStep, SceneSlot, SlotContent};
use semio_ui_wgpu_input::{DragAxis, HitKind, HitTarget, StagedHitReservation};

enum MountedPainter {
    Private(CanvasGroupPainter),
    Retiring(CanvasPainterClose),
    Empty,
}

/// 🎨 Owns a decoded Canvas painter, its exact commit update and its ordered input reservation.
pub struct CanvasGroupedMountedScene {
    painter: MountedPainter,
    update: CanvasSceneUpdate,
    bounds: Rect,
    hit_control: Option<String>,
    staged_hit: Option<StagedHitReservation>,
    rendered: bool,
    awaiting_rasters: bool,
}

impl CanvasGroupedMountedScene {
    /// 📥 Transfers the caller's already admitted painter and identity allocations.
    pub fn new(painter: CanvasGroupPainter, update: CanvasSceneUpdate, bounds: Rect, hit_control: String) -> Self {
        Self {
            painter: MountedPainter::Private(painter), update, bounds,
            hit_control: Some(hit_control), staged_hit: None, rendered: false, awaiting_rasters: false,
        }
    }

    fn raster_pending(&self) -> bool {
        matches!(&self.painter, MountedPainter::Private(painter) if painter.has_raster_requests())
    }

    fn reserve_hit(
        &mut self,
        ctx: &mut semio_renderer_wgpu_contracts::FrameworkWidgetContext<'_>,
        cursor: &mut ScenePaintCursor,
        grant: RetainedCloneGrant,
        progress: &mut RetainedCloneProgress,
    ) -> ScenePaintStep {
        let bytes = std::mem::size_of::<HitTarget<ActionDescriptor>>();
        let demand = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: bytes, maximum_depth: 1, ..Default::default() };
        if !covers(grant, demand) {
            return ScenePaintStep::Pending;
        }
        let Some(control) = self.hit_control.take() else { return ScenePaintStep::Fault };
        let target = HitTarget { rect: self.bounds, event: None, control_id: Some(control),
            kind: HitKind::Generic, drag_axis: Some(DragAxis::Both), drag_data: None };
        match ctx.input.reserve_staged_hit(target) {
            Ok(reservation) => {
                self.staged_hit = Some(reservation);
                *progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
                cursor.finish()
            }
            Err(target) => {
                self.hit_control = target.control_id;
                ScenePaintStep::Fault
            }
        }
    }
}

impl CanvasMountedPayload for CanvasGroupedMountedScene {
    fn acceptance_update(&self) -> Option<&CanvasSceneUpdate> { Some(&self.update) }

    fn acceptance_update_mut(&mut self) -> Option<&mut CanvasSceneUpdate> { Some(&mut self.update) }

    fn staged_hit(&self) -> Option<StagedHitReservation> { self.staged_hit }

    fn can_accept(&self) -> bool {
        self.rendered && self.staged_hit.is_some() && !self.raster_pending() && !self.awaiting_rasters
            && matches!(self.painter, MountedPainter::Private(_))
    }

    fn pending_rasters(&self) -> bool { self.raster_pending() }

    fn take_rasters(&mut self) -> Option<CanvasRasterRequests> {
        if !self.rendered || !self.raster_pending() { return None; }
        let MountedPainter::Private(painter) = &mut self.painter else { return None };
        let requests = painter.take_requests()?;
        self.awaiting_rasters = true;
        Some(requests)
    }

    fn acknowledge_rasters(&mut self) -> bool {
        if !self.awaiting_rasters || self.raster_pending() {
            return false;
        }
        self.awaiting_rasters = false;
        true
    }

    fn matches_slot(&self, slot: &SceneSlot<'_>) -> bool {
        let SlotContent::Scene(scene) = &slot.content else { return false };
        let owner = &self.update.owner;
        scene.component_kind == SurfaceKind::Canvas2d
            && owner.kind == scene.component_kind
            && scene.host_id == owner.host_id
            && scene.surface_id == owner.surface_id
            && slot.document_id == Some(owner.document_id)
            && slot.node == owner.node
            && slot.key == &owner.key
            && slot.component_generation == owner.component_generation
            && slot.rect == self.bounds
    }

    fn paint_step(
        &mut self, slot: &SceneSlot<'_>, cursor: &mut ScenePaintCursor,
        ctx: &mut semio_renderer_wgpu_contracts::FrameworkWidgetContext<'_>,
        grant: RetainedCloneGrant, progress: &mut RetainedCloneProgress,
    ) -> ScenePaintStep {
        if !self.matches_slot(slot) || self.staged_hit.is_some()
            || self.hit_control.as_deref() != Some(self.update.owner.host_id.as_str())
        {
            return ScenePaintStep::Fault;
        }
        if self.rendered {
            return self.reserve_hit(ctx, cursor, grant, progress);
        }
        let SlotContent::Scene(scene) = &slot.content else { return ScenePaintStep::Fault };
        let MountedPainter::Private(painter) = &mut self.painter else { return ScenePaintStep::Fault };
        if !painter.matches_frame(self.bounds, self.update.viewport) {
            return ScenePaintStep::Fault;
        }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return ScenePaintStep::Pending;
        }
        *progress = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        match painter.step(scene, ctx) {
            Ok(complete) => {
                self.rendered = complete;
                match cursor.advance_item() {
                    Ok(()) => ScenePaintStep::Pending,
                    Err(_) => ScenePaintStep::Fault,
                }
            }
            Err(_) => ScenePaintStep::Fault,
        }
    }

    fn next_prepare_demand(&self) -> RetainedCloneGrant { Default::default() }

    fn prepare_step(&mut self, _: RetainedCloneGrant) -> (Result<bool, ()>, RetainedCloneProgress) {
        (if self.rendered && self.staged_hit.is_some() { Ok(true) } else { Err(()) }, Default::default())
    }

    fn next_close_demand(&self) -> RetainedCloneGrant {
        if let Some(control) = self.hit_control.as_ref() {
            return RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<String>(),
                maximum_release_bytes: control.capacity(), maximum_depth: 1, ..Default::default() };
        }
        match &self.painter {
            MountedPainter::Private(_) => CanvasGroupPainter::close_begin_demand(),
            MountedPainter::Retiring(close) => close.next_demand().unwrap_or_default(),
            MountedPainter::Empty => Default::default(),
        }
    }

    fn close_step(&mut self, grant: RetainedCloneGrant) -> (bool, RetainedCloneProgress) {
        let demand = self.next_close_demand();
        if !covers(grant, demand) {
            return (false, Default::default());
        }
        if let Some(control) = self.hit_control.take() {
            drop(control);
            return (false, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.maximum_copy_bytes,
                released_bytes: demand.maximum_release_bytes, ..Default::default() });
        }
        match &mut self.painter {
            MountedPainter::Empty => (true, Default::default()),
            MountedPainter::Retiring(close) => match close.close_step(grant) {
                Ok((CanvasPainterCloseStep::Complete, progress)) => {
                    self.painter = MountedPainter::Empty;
                    (true, progress)
                }
                Ok((_, progress)) => (false, progress),
                Err(_) => (false, Default::default()),
            },
            MountedPainter::Private(_) => {
                let MountedPainter::Private(painter) = std::mem::replace(&mut self.painter, MountedPainter::Empty) else { unreachable!() };
                match painter.begin_close(grant) {
                    Ok((close, progress)) => {
                        self.painter = MountedPainter::Retiring(close);
                        (false, progress)
                    }
                    Err(painter) => {
                        self.painter = MountedPainter::Private(painter);
                        (false, Default::default())
                    }
                }
            }
        }
    }
}
