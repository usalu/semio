//! 🎬️ Request-owned Icon World scene construction and prepared-packet publication.
use semio_framework_job::{
    drive_step, InteractiveJob, InteractiveJobCloseStep, InteractiveStage, JobOutcomeKind,
    OriginalJobContinuation, OriginalJobOutcome, OriginalJobReturn, OriginalJobReturnOrigin,
    OriginalTurnFailure, StepContext,
};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, ValueError};
use std::collections::HashMap;
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_draw_contract::DrawList;
use semio_ui_text::FontAtlas;
use semio_ui_wgpu_input::InputState;
use semio_ui_prepared::{PreparedRenderInput, PreparedRenderInputRejected, PreparedRenderJob, PreparedRenderJobRejected, PreparedRenderPacket};
use semio_ui_prepared::retirement::{prepared_close_turn, PreparedClose};
use semio_ui_theme::geometry::Rect;
use semio_ui_theme::Theme;

use infinite_world::world::{
    begin_world3d_dynamic_retirement, close_world3d_draw_rebuild_step, publish_world3d_asset_mesh, step_world3d_draw_rebuild, step_world3d_dynamic_retirement, step_world3d_scene_bridge, step_world3d_snapshot, world3d_cursor_work_pending,
    world3d_dynamic_retirement_terminal_is_empty, World3dBuildContext, World3dBuildRejected, World3dMeshAsset, World3dSceneBridgeStep, World3dSnapshotApplyStep, World3dState, WorldCursorWakeAuthority, WorldDrawRebuildStep,
};

use crate::request::{icon_render_pose_json, icon_render_shadow_profile, icon_render_world_component_scene, IconRenderFormat, IconRenderLayerMappingFields, IconRenderRequestFields};
use super::raster::{raster_plan, without_mesh_edges, IconRasterComposite, IconRasterPlan};
use super::svg::{IconSvgExport, IconSvgParts};

const PREVIEW_GENERATION: u64 = 1;
/// 🏷️ The one model of an export scene. Its bytes are already decoded, so the scene names it by this handle instead of its url, which can be a whole embedded file.
const ICON_EXPORT_MESH_HANDLE: &str = "asset:inline:icon-export-model";
const DRAWING_STEPS_PER_ADVANCE: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconExportFormat {
    Png,
    Svg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Paint,
    Bridge,
    Transfer,
    Prepare,
    CloseJob,
    Complete,
    Close,
    Drawing,
}

pub struct IconExportSceneRejected {
    fault: String,
    asset: Option<World3dMeshAsset>,
}

impl std::fmt::Debug for IconExportSceneRejected {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("IconExportSceneRejected").field("fault", &self.fault).field("owns_asset", &self.asset.is_some()).finish()
    }
}

impl IconExportSceneRejected {
    pub fn fault(&self) -> &str {
        &self.fault
    }

    pub fn close_step(&mut self) -> bool {
        let Some(asset) = self.asset.as_mut() else { return true };
        if !asset.close_step() {
            return false;
        }
        self.asset = None;
        true
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.asset.is_none()
    }
}

pub struct IconExportPreparedScene {
    packet: Option<PreparedRenderPacket>,
    state: Option<World3dState>,
    dimensions: (u32, u32),
    format: IconExportFormat,
    raster: Option<IconRasterComposite>,
    closing: bool,
}

impl IconExportPreparedScene {
    pub fn dimensions(&self) -> (u32, u32) {
        self.dimensions
    }

    pub fn format(&self) -> IconExportFormat {
        self.format
    }

    /// 📦️ Transfers the accepted packet while retaining its mesh authority in this owner.
    pub fn take_packet(&mut self) -> Option<PreparedRenderPacket> {
        (!self.closing).then(|| self.packet.take()).flatten()
    }

    /// 🖍️ Transfers the vector drawing a PNG composites over the accepted packet.
    pub fn take_raster(&mut self) -> Option<IconRasterComposite> {
        (!self.closing).then(|| self.raster.take()).flatten()
    }

    pub fn begin_close(&mut self) {
        self.closing = true;
    }

    pub fn close_step(&mut self, context: &mut StepContext<'_>) -> Result<bool,super::IconExportFault> {
        let copy=context.retained_grant().maximum_copy_bytes;
        self.closing = true;
        if let Some(raster) = self.raster.as_mut() {
            if !raster.close_step() {
                return Ok(false);
            }
            self.raster = None;
            return Ok(false);
        }
        if let Some(packet) = self.packet.as_mut() {
            if !close_prepared(context,packet.next_close_demands(copy),|grant|packet.close_step(grant))? {
                return Ok(false);
            }
            self.packet = None;
            return Ok(false);
        }
        let Some(state) = self.state.as_mut() else { return Ok(true) };
        if state.dynamic_retirement_is_idle() && !world3d_dynamic_retirement_terminal_is_empty(state) {
            begin_world3d_dynamic_retirement(&mut state.session, &mut state.camera, &mut state.retirement, &mut state.scene, &mut state.assets);
            return Ok(false);
        }
        let terrain_grant=context.retained_grant();
        let terrain=infinite_world::world::step_world3d_terrain_retirement(&mut state.session, &mut state.terrain,terrain_grant,context);
        context.consume_retained(terrain.ownership).map_err(OriginalTurnFailure::from)?;
        match terrain.step {
            infinite_world::world::WorldTerrainMeshPublicationStep::Idle=>{},
            infinite_world::world::WorldTerrainMeshPublicationStep::Pending|infinite_world::world::WorldTerrainMeshPublicationStep::Complete=>return Ok(false),
            infinite_world::world::WorldTerrainMeshPublicationStep::Fault(fault)=>return Err(super::IconExportFault::World(fault)),
        }
        if !step_world3d_dynamic_retirement(state, context) {
            return Ok(false);
        }
        self.state = None;
        Ok(true)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.packet.is_none() && self.state.is_none() && self.raster.is_none()
    }
}

pub struct IconExportScenePreparation {
    phase: Phase,
    scene: semio_ui_declaration::ui::UiComponentSceneNode,
    state: Option<World3dState>,
    resources: World3dBuildContext,
    input: Option<PreparedRenderInput>,
    input_rejected: Option<PreparedRenderInputRejected>,
    job: Option<PreparedRenderJob>,
    job_rejected: Option<PreparedRenderJobRejected>,
    job_origin: OriginalJobReturnOrigin,
    returned_outcome: Option<OriginalJobOutcome>,
    returned_continuation: Option<OriginalJobContinuation>,
    packet: Option<PreparedRenderPacket>,
    world_rejected: Option<World3dBuildRejected>,
    dimensions: (u32, u32),
    format: IconExportFormat,
    viewport_mask: ui_scene::math::SceneViewportMask3d,
    shadow_profile: infinite_world::world::World3dShadowProfile,
    scene_revision: u64,
    vector: Option<IconSvgExport>,
    plan: Option<IconRasterPlan>,
    raster: Option<IconRasterComposite>,
    faulted: bool,
    cancelled: bool,
}

pub(super) struct ValidatedIconExportRequest {
    pub(super) request: IconRenderRequestFields,
    pub(super) dimensions: (u32, u32),
    pub(super) format: IconExportFormat,
}

impl IconExportScenePreparation {
    pub fn request_format(request_json: &str) -> Result<IconExportFormat, String> {
        validate_request(request_json).map(|validated| validated.format)
    }

    #[expect(clippy::result_large_err, reason = "Refusal returns the exact decoded mesh and appearance owners for bounded retirement.")]
    pub fn new(request_json: String, asset: World3dMeshAsset) -> Result<Self, IconExportSceneRejected> {
        let ValidatedIconExportRequest { mut request, dimensions: (width, height), format } = match validate_request(&request_json) {
            Ok(validated) => validated,
            Err(fault) => return Err(IconExportSceneRejected { fault, asset: Some(asset) }),
        };
        let shadow_profile = icon_render_shadow_profile(&request);
        let plan = match (format == IconExportFormat::Png).then(|| raster_plan(&request_json)).transpose() {
            Ok(plan) => plan,
            Err(fault) => return Err(IconExportSceneRejected { fault, asset: Some(asset) }),
        };
        if plan.is_some() {
            request.background = None;
            request.shape = None;
        }
        let viewport_mask = if request.shape.as_deref() == Some("ellipse") { ui_scene::math::SceneViewportMask3d::Ellipse } else { ui_scene::math::SceneViewportMask3d::Rectangle };
        let revision = asset.mesh.revision();
        if revision == 0 || revision == u64::MAX {
            return Err(IconExportSceneRejected { fault: "icon export mesh revision was invalid".into(), asset: Some(asset) });
        }
        let subject_bounds = match asset.mesh.aabb() {
            Ok(bounds) => bounds,
            Err(error) => {
                return Err(IconExportSceneRejected { fault: format!("icon export mesh bounds were unavailable: {error:?}"), asset: Some(asset) });
            }
        };
        let mesh_id = infinite_world::world::mesh_id_from_url(ICON_EXPORT_MESH_HANDLE);
        let surface_id = "icon-export-surface".to_string();
        let controller_id = "icon-export-controller".to_string();
        let vector = match plan.as_ref().map(|plan| IconSvgExport::new(&plan.vector_request, asset.lend())).transpose() {
            Ok(vector) => vector.map(|export| export.select(IconSvgParts { background: false, ..Default::default() })),
            Err(rejected) => return Err(IconExportSceneRejected { fault: rejected.fault().to_string(), asset: Some(asset) }),
        };
        let mut state = World3dState::request_owned(surface_id.clone(), controller_id.clone(), revision);
        if let Err(rejected) = publish_world3d_asset_mesh(&mut state.interaction, &mut state.scene, &mut state.assets, ICON_EXPORT_MESH_HANDLE, asset) {
            return Err(IconExportSceneRejected { fault: format!("icon export mesh publication was refused: {:?}", rejected.fault), asset: Some(rejected.value) });
        }
        let mut scene = icon_render_world_component_scene(&request, ICON_EXPORT_MESH_HANDLE, &mesh_id, Some(subject_bounds), 1.0, "icon-export-host".into(), surface_id, controller_id);
        if let Some(world) = scene.world_3d.as_mut().filter(|_| plan.is_some()) {
            world.environment_json = world.environment_json.as_deref().map(without_mesh_edges);
        }
        Ok(Self {
            phase: if vector.is_some() { Phase::Drawing } else { Phase::Paint },
            scene,
            state: Some(state),
            resources: World3dBuildContext::new(WorldCursorWakeAuthority::new()),
            input: None,
            input_rejected: None,
            job: None,
            job_rejected: None,
            job_origin: OriginalJobReturnOrigin::empty(),
            returned_outcome: None,
            returned_continuation: None,
            packet: None,
            world_rejected: None,
            dimensions: (width, height),
            format,
            viewport_mask,
            shadow_profile,
            scene_revision: revision,
            vector,
            plan,
            raster: None,
            faulted: false,
            cancelled: false,
        })
    }

    pub fn dimensions(&self) -> (u32, u32) {
        self.dimensions
    }

    pub fn format(&self) -> IconExportFormat {
        self.format
    }

    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.phase = Phase::Close;
        if let Some(job) = self.job.as_mut() {
            InteractiveJob::begin_close(job);
        }
    }

    pub fn advance(&mut self, context: &mut StepContext<'_>) -> Result<bool, super::IconExportFault> {
        if self.phase == Phase::Complete {
            return Ok(true);
        }
        if self.phase == Phase::Close {
            return self.close_step(context);
        }
        if context.is_cancelled() {
            self.cancel();
            return Err("icon export prepared job was cancelled".into());
        }
        if context.should_yield() { return Ok(false); }
        if let Err(fault) = self.advance_one(context) {
            self.faulted = true;
            self.phase = Phase::Close;
            return Err(fault);
        }
        Ok(self.phase == Phase::Complete)
    }

    fn advance_one(&mut self, context: &mut StepContext<'_>) -> Result<(), super::IconExportFault> {
        match self.phase {
            Phase::Drawing => self.drawing_step(context),
            Phase::Paint => self.paint_step(context),
            Phase::Bridge => self.bridge_step(context),
            Phase::Transfer => self.transfer_step(),
            Phase::Prepare => self.prepare_step(context),
            Phase::CloseJob => self.close_job_step(context),
            Phase::Complete | Phase::Close => Ok(()),
        }
    }

    /// 📐️ Runs the vector exporter over the lent mesh, then retires it before the World pass reads the same asset.
    fn drawing_step(&mut self, context: &mut StepContext<'_>) -> Result<(), super::IconExportFault> {
        for _ in 0..DRAWING_STEPS_PER_ADVANCE {
            let Some(vector) = self.vector.as_mut() else {
                self.phase = Phase::Paint;
                break;
            };
            if let Some(plan) = self.plan.as_ref() {
                if vector.advance()? {
                    let svg = vector.take_svg().ok_or("icon export drawing had no markup")?;
                    if let (Some(pose), Some(world)) = (vector.fitted_camera(), self.scene.world_3d.as_mut()) {
                        world.camera_json = icon_render_pose_json(pose, 1.0);
                    }
                    self.raster = Some(IconRasterComposite::new(plan, svg, self.dimensions.0, self.dimensions.1));
                    self.plan = None;
                }
            } else if vector.close_step() {
                self.vector = None;
            }
            if context.should_yield() { break; }
            context.consume_fuel(1);
        }
        Ok(())
    }

    fn paint_step(&mut self, context: &mut StepContext<'_>) -> Result<(), super::IconExportFault> {
        if !self.resources.prepare_step(context)? { return Ok(()); }
        let state = self.state.as_mut().ok_or("icon export World state was missing")?;
        let (width, height) = self.dimensions;
        let mut draw = DrawList::default();
        draw.set_screen_height(height as f32);
        let mut atlas = FontAtlas::builtin();
        let mut input = InputState::<ActionDescriptor>::default();
        let theme = Theme::default();
        let mut scroll = HashMap::new();
        let mut collapsed = HashMap::new();
        let mut selects = HashMap::new();
        {
            let mut context = crate::element_contracts::framework_widget_context(&mut draw, None, &mut atlas, None, &mut input, &theme, &mut scroll, &mut collapsed, &mut selects, None, height as f32);
            infinite_world::world::render_world_3d(&self.scene, Rect::new(0.0, 0.0, width as f32, height as f32), &mut context, state, &mut self.resources, self.shadow_profile);
        }
        if state.snapshot_fault().is_some() {
            return Err("icon export World scene faulted while building".into());
        }
        if world3d_cursor_work_pending(state) {
            self.phase = Phase::Bridge;
            return Ok(());
        }
        if state.scene.draws.is_empty() || state.scene.draws.iter().any(|draw| !state.scene.meshes.contains_key(&draw.mesh_key)) {
            return Err("icon export World scene lost its model before the paint".into());
        }
        if draw.scene_passes.is_empty() {
            return Err("icon export World scene published no 3D pass".into());
        }
        if draw.scene_passes.iter().any(|pass| pass.viewport_mask != self.viewport_mask) {
            return Err("icon export World scene lost the requested viewport mask".into());
        }
        match PreparedRenderInput::try_new_offscreen_scene(self.scene_revision, PREVIEW_GENERATION, draw) {
            Ok(input) => {
                self.input = Some(input);
                self.phase = Phase::Transfer;
            }
            Err(rejected) => {
                let fault = rejected.fault().to_string();
                self.input_rejected = Some(rejected);
                return Err(fault.into());
            }
        }
        Ok(())
    }

    fn bridge_step(&mut self, context: &mut StepContext<'_>) -> Result<(), super::IconExportFault> {
        let state = self.state.as_mut().ok_or("icon export World state was missing")?;
        match step_world3d_scene_bridge(state, context) {
            World3dSceneBridgeStep::Fault => return Err("icon export World bridge faulted".into()),
            World3dSceneBridgeStep::Idle | World3dSceneBridgeStep::Pending | World3dSceneBridgeStep::Complete => {}
        }
        match step_world3d_draw_rebuild(&mut state.session, &mut state.authority, &mut state.scene, context) {
            WorldDrawRebuildStep::Fault => return Err("icon export World draw publication faulted".into()),
            WorldDrawRebuildStep::Stale => {
                close_world3d_draw_rebuild_step(&mut state.scene, context);
            }
            WorldDrawRebuildStep::Pending | WorldDrawRebuildStep::Complete => {}
        }
        match step_world3d_snapshot(state, context) {
            World3dSnapshotApplyStep::Fault | World3dSnapshotApplyStep::Stale => return Err("icon export World snapshot faulted".into()),
            World3dSnapshotApplyStep::Idle | World3dSnapshotApplyStep::Pending | World3dSnapshotApplyStep::Complete => {}
        }
        self.phase = Phase::Paint;
        Ok(())
    }

    fn transfer_step(&mut self) -> Result<(), super::IconExportFault> {
        let input = self.input.as_mut().ok_or("icon export prepared input was missing")?;
        match self.resources.append_step(input) {
            Ok(true) => {
                let input = self.input.take().expect("validated input owner");
                match PreparedRenderJob::try_new(input) {
                    Ok(job) => {
                        self.job = Some(job);
                        self.phase = Phase::Prepare;
                    }
                    Err(rejected) => {
                        let fault = rejected.fault().to_string();
                        self.job_rejected = Some(rejected);
                        return Err(fault.into());
                    }
                }
            }
            Ok(false) => {}
            Err(rejected) => {
                self.world_rejected = Some(rejected);
                return Err("icon export World resource transfer was refused".into());
            }
        }
        Ok(())
    }

    fn prepare_step(&mut self, context: &mut StepContext<'_>) -> Result<(), super::IconExportFault> {
        if self.receive_job_return(context)? {
            return Ok(());
        }
        if let Some(continuation) = self.job_origin.continuation() {
            let view = continuation.view();
            let mut message = String::from("icon export prepared job returned a continuation");
            for cause in [view.callback, view.qualification, view.receipt_qualification].into_iter().flatten() {
                message.push_str(". ");
                message.push_str(cause.primary.message());
            }
            return Err(message.into());
        }
        let job = self.job.as_mut().ok_or("icon export prepared job was missing")?;
        let Some(outcome) = self.job_origin.outcome() else {
            if self.job_origin.body_ready() {
                let mut verdict = None;
                let receiver = self.job_origin.receiver().map_err(OriginalTurnFailure::from)?;
                match drive_step(job, context, receiver, "icon-export.prepare", InteractiveStage::InteractiveStep, &mut verdict)? {
                    OriginalJobReturn::Preparing | OriginalJobReturn::Pending => {}
                    OriginalJobReturn::Outcome(reply) => self.returned_outcome = Some(reply.into_descriptor()),
                    OriginalJobReturn::Continuation(continuation) => self.returned_continuation = Some(continuation),
                }
            } else {
                self.job_origin.admit(context)?;
            }
            return Ok(());
        };
        let kind = outcome.kind();
        if !outcome.is_acknowledged() {
            job.borrow_outcome(outcome).map_err(OriginalTurnFailure::from)?;
        }
        if !self.job_origin.acknowledge_outcome(context)? {
            return Ok(());
        }
        match kind {
            JobOutcomeKind::Yield => Ok(()),
            JobOutcomeKind::Complete => {
                self.packet = job.take_packet();
                if self.packet.is_none() {
                    return Err("icon export prepared job completed without a packet".into());
                }
                InteractiveJob::begin_close(job);
                self.phase = Phase::CloseJob;
                Ok(())
            }
            JobOutcomeKind::Cancelled | JobOutcomeKind::Fault => {
                Err(job.fault().unwrap_or("icon export prepared job was cancelled").into())
            }
            _ => {
                Err("icon export prepared job returned an unsupported host outcome".into())
            }
        }
    }

    fn receive_job_return(&mut self, context: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.returned_continuation.is_some() {
            self.job_origin.receive_continuation(context, &mut self.returned_continuation)?;
        } else if self.returned_outcome.is_some() {
            self.job_origin.receive_outcome(context, &mut self.returned_outcome)?;
        } else {
            return Ok(false);
        }
        Ok(true)
    }

    fn retire_job_origin(&mut self, context: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.receive_job_return(context)? {
            return Ok(false);
        }
        if !self.job_origin.terminal_is_empty() {
            self.job_origin.close_step(context)?;
        }
        Ok(self.job_origin.terminal_is_empty())
    }

    fn close_job_step(&mut self, context: &mut StepContext<'_>) -> Result<(), super::IconExportFault> {
        if !self.retire_job_origin(context)? {
            return Ok(());
        }
        if let Some(job) = self.job.as_mut() {
            if !matches!(InteractiveJob::close_step(job,context)?,semio_framework_job::InteractiveJobCloseStep::Complete{..}) {
                return Ok(());
            }
            self.job = None;
            return Ok(());
        }
        self.phase = Phase::Complete;
        Ok(())
    }

    pub fn take_prepared(&mut self) -> Option<IconExportPreparedScene> {
        if self.phase != Phase::Complete || self.cancelled || self.faulted || self.packet.is_none() || self.state.is_none() {
            return None;
        }
        let packet = self.packet.take().expect("validated Icon export packet owner");
        let state = self.state.take().expect("validated Icon export World owner");
        self.phase = Phase::Close;
        Some(IconExportPreparedScene { packet: Some(packet), state: Some(state), dimensions: self.dimensions, format: self.format, raster: self.raster.take(), closing: false })
    }

    pub fn progress(&self) -> (u8, usize, usize, usize) {
        if let Some(vector) = self.vector.as_ref().filter(|_| self.phase == Phase::Drawing) {
            let (_, completed, total) = vector.progress();
            return (self.phase as u8, completed, total, 0);
        }
        let detail = self.job.as_ref().map_or(0, |job| job.fault().is_some() as usize);
        (self.phase as u8, usize::from(self.phase == Phase::Complete), 1, detail)
    }

    pub fn terminal(&self) -> bool {
        self.phase == Phase::Complete || (self.phase == Phase::Close && self.terminal_is_empty())
    }

    fn close_step(&mut self, context: &mut StepContext<'_>) -> Result<bool,super::IconExportFault> {
        let copy=context.retained_grant().maximum_copy_bytes;
        if let Some(vector) = self.vector.as_mut() {
            if !vector.close_step() {
                return Ok(false);
            }
            self.vector = None;
            return Ok(false);
        }
        if let Some(raster) = self.raster.as_mut() {
            if !raster.close_step() {
                return Ok(false);
            }
            self.raster = None;
            return Ok(false);
        }
        if !self.retire_job_origin(context)? {
            return Ok(false);
        }
        if let Some(packet) = self.packet.as_mut() {
            if !close_prepared(context,packet.next_close_demands(copy),|grant|packet.close_step(grant))? {
                return Ok(false);
            }
            self.packet = None;
            return Ok(false);
        }
        if let Some(job) = self.job.as_mut() {
            InteractiveJob::begin_close(job);
            if !matches!(InteractiveJob::close_step(job,context)?,semio_framework_job::InteractiveJobCloseStep::Complete{..}) {
                return Ok(false);
            }
            self.job = None;
            return Ok(false);
        }
        if let Some(rejected) = self.job_rejected.as_mut() {
            if !close_prepared(context,rejected.next_close_demands(copy),|grant|rejected.close_step(grant))? {
                return Ok(false);
            }
            self.job_rejected = None;
            return Ok(false);
        }
        if let Some(input) = self.input.as_mut() {
            if !close_prepared(context,input.next_close_demands(copy),|grant|input.close_step(grant))? {
                return Ok(false);
            }
            self.input = None;
            return Ok(false);
        }
        if let Some(rejected) = self.input_rejected.as_mut() {
            if !close_prepared(context, rejected.next_close_demands(copy), |effect| {
                rejected.close_step(effect.grant()).map_err(Into::into)
            })? {
                return Ok(false);
            }
            self.input_rejected = None;
            return Ok(false);
        }
        if let Some(rejected) = self.world_rejected.as_mut() {
            if !close_prepared(context,rejected.next_close_demands(copy),|grant|rejected.close_step(grant))? {
                return Ok(false);
            }
            self.world_rejected = None;
            return Ok(false);
        }
        if !matches!(self.resources.close_step(context)?,semio_framework_job::InteractiveJobCloseStep::Complete{..}) {
            return Ok(false);
        }
        let Some(state) = self.state.as_mut() else { return Ok(true) };
        if state.dynamic_retirement_is_idle() && !world3d_dynamic_retirement_terminal_is_empty(state) {
            begin_world3d_dynamic_retirement(&mut state.session, &mut state.camera, &mut state.retirement, &mut state.scene, &mut state.assets);
            return Ok(false);
        }
        let terrain_grant=context.retained_grant();
        let terrain=infinite_world::world::step_world3d_terrain_retirement(&mut state.session, &mut state.terrain,terrain_grant,context);
        context.consume_retained(terrain.ownership).map_err(OriginalTurnFailure::from)?;
        match terrain.step {
            infinite_world::world::WorldTerrainMeshPublicationStep::Idle=>{},
            infinite_world::world::WorldTerrainMeshPublicationStep::Pending|infinite_world::world::WorldTerrainMeshPublicationStep::Complete=>return Ok(false),
            infinite_world::world::WorldTerrainMeshPublicationStep::Fault(fault)=>return Err(super::IconExportFault::World(fault)),
        }
        if !step_world3d_dynamic_retirement(state, context) {
            return Ok(false);
        }
        self.state = None;
        Ok(true)
    }

    fn terminal_is_empty(&self) -> bool {
        self.state.is_none()
            && self.vector.is_none()
            && self.raster.is_none()
            && self.input.is_none()
            && self.input_rejected.is_none()
            && self.job.is_none()
            && self.job_rejected.is_none()
            && self.job_origin.terminal_is_empty()
            && self.returned_outcome.is_none()
            && self.returned_continuation.is_none()
            && self.packet.is_none()
            && self.world_rejected.is_none()
            && self.resources.terminal_is_empty()
    }
}

const MAX_EXPORT_SIDE: u32 = 16_384;

fn exact_dimension(value: f64) -> Option<u32> {
    (value.is_finite() && value >= 1.0 && value <= f64::from(MAX_EXPORT_SIDE) && value.fract() == 0.0).then_some(value as u32)
}

fn validate_layer_mappings(mappings: &[IconRenderLayerMappingFields]) -> Result<(), String> {
    if mappings.len() > 256 {
        return Err("icon drawing layer mappings exceeded 256 entries".into());
    }
    let mut sources = std::collections::HashSet::new();
    for mapping in mappings {
        if std::iter::once(&mapping.source).chain(&mapping.target).any(|name| !(1..=256).contains(&name.chars().count())) {
            return Err("icon drawing layer names must have between one and 256 characters".into());
        }
        if mapping.width.is_some_and(|width| !(0.0..=64.0).contains(&width)) {
            return Err("icon drawing layer widths must be between zero and 64 pixels".into());
        }
        if !sources.insert(mapping.source.as_str()) {
            return Err("icon drawing layer mapping sources must be unique".into());
        }
    }
    Ok(())
}

fn is_drawing_color(color: &str) -> bool {
    color.strip_prefix('#').is_some_and(|hex| matches!(hex.len(), 3 | 6) && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

pub(super) fn validate_request(request_json: &str) -> Result<ValidatedIconExportRequest, String> {
    let request = serde_json::from_str::<IconRenderRequestFields>(request_json).map_err(|error| format!("icon export request was invalid: {error}"))?;
    if request.asset_url.is_empty() {
        return Err("icon export asset URL was empty".into());
    }
    if request.camera.position.iter().chain(request.camera.target.iter()).chain(request.camera.up.iter().flatten()).any(|value| !value.is_finite()) {
        return Err("icon export camera vectors must be finite".into());
    }
    if !request.camera.zoom.is_finite() || request.camera.zoom <= 0.0 {
        return Err("icon export camera zoom must be positive".into());
    }
    if request.camera.fov.is_some_and(|fov| !fov.is_finite() || fov <= 0.0 || fov >= 180.0) {
        return Err("icon export camera field of view must be between zero and 180 degrees".into());
    }
    if request.shape.as_deref().is_some_and(|shape| !matches!(shape, "rectangle" | "ellipse")) {
        return Err("icon export shape was invalid".into());
    }
    if request.resolution.is_some_and(|resolution| !(1.0..=2400.0).contains(&resolution)) {
        return Err("icon export resolution must be between one and 2400 dots per inch".into());
    }
    if request.scale.is_some_and(|scale| !(scale > 0.0 && scale <= 1_000_000.0)) {
        return Err("icon export drawing scale must be more than zero and at most 1000000".into());
    }
    if let Some(section) = &request.section {
        let normal = section.normal.iter().map(|value| value * value).sum::<f64>();
        if !section.origin.iter().all(|value| value.is_finite()) || !(normal > 0.0 && normal.is_finite()) {
            return Err("icon export section needs a finite origin and a non-zero normal".into());
        }
        if section.fill.as_ref().is_some_and(|color| !is_drawing_color(color)) {
            return Err("icon drawing colors must use three- or six-digit hex notation".into());
        }
    }
    if let Some(drawing) = &request.drawing {
        if drawing.section_width.is_some_and(|width| !(width > 0.0 && width <= 64.0)) {
            return Err("icon drawing stroke widths must be between zero and 64 pixels".into());
        }
        if [drawing.visible_width, drawing.hidden_width, drawing.outline_width].into_iter().any(|width| !(width > 0.0 && width <= 64.0)) {
            return Err("icon drawing stroke widths must be between zero and 64 pixels".into());
        }
        if !(0.0..=10.0).contains(&drawing.line_easing) {
            return Err("icon drawing line easing must be between zero and 10 pixels".into());
        }
        if !(0.0..=1.0).contains(&drawing.fill_opacity) {
            return Err("icon drawing fill opacity must be between zero and one".into());
        }
        if !(0.0..=180.0).contains(&drawing.crease_angle) {
            return Err("icon drawing crease angle must be between zero and 180 degrees".into());
        }
        if !(2..=16).contains(&drawing.fill_tones) {
            return Err("icon drawing fill tones must be between two and 16".into());
        }
        validate_layer_mappings(&drawing.layer_mappings)?;
        let mapping_colors = drawing.layer_mappings.iter().flat_map(|mapping| mapping.color.iter().chain(&mapping.fill_color));
        if drawing.fill_color.iter().chain(&drawing.visible_color).chain(&drawing.hidden_color).chain(&drawing.outline_color).chain(mapping_colors).any(|color| !is_drawing_color(color)) {
            return Err("icon drawing colors must use three- or six-digit hex notation".into());
        }
    }
    let dimension = |value: f64, axis: &str| exact_dimension(value).ok_or_else(|| format!("icon export {axis} must be a whole number of pixels between 1 and {MAX_EXPORT_SIDE}, not {value}"));
    let width = dimension(request.width, "width")?;
    let height = dimension(request.height, "height")?;
    semio_framework_pixels::editing::validate_extent(width, height).map_err(|error| error.to_string())?;
    let format = match request.format {
        IconRenderFormat::Png => IconExportFormat::Png,
        IconRenderFormat::Svg => IconExportFormat::Svg,
    };
    Ok(ValidatedIconExportRequest { request, dimensions: (width, height), format })
}

/// 🧾️ Settles one prepared owner close against the work and retained grant of the original caller.
pub fn close_prepared(
    context: &mut StepContext<'_>,
    quote: Result<RetainedCloneGrant, ValueError>,
    close: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> PreparedClose,
) -> Result<bool, super::IconExportFault> {
    let quote = quote.map_err(|error| OriginalTurnFailure::debit_original(error, context))?;
    Ok(matches!(prepared_close_turn(context, quote, close)?, InteractiveJobCloseStep::Complete { .. }))
}
