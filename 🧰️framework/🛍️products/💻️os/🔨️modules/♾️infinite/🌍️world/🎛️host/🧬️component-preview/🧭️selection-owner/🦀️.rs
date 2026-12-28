//! 🧭️ Retains native component topology and absolute motion samples across admitted frame turns.

use super::{World3dState, WorldComponentPreviewMesh, WorldComponentPreviewMeshError, WorldComponentPreviewMeshStep};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_os_infinite_world_cursors::live_world3d_mesh_version;
use semio_os_infinite_world_model::World3dBuildContext;
use semio_ui_prepared::{PreparedMeshPreviewIdentity, PreparedMeshPreviewStatus};
use std::sync::atomic::{AtomicU64, Ordering};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use semio_os_infinite_world_bridge::WorldComponentPreviewMotion;
use semio_os_infinite_world_components::{world3d_transform_gumball_is_active, WorldComponentTransform};
use semio_os_infinite_world_interaction::{retained_component_preview, world_component_preview_handoff_active};
use ui_scene::math::{Mat4, Mesh3dFault, Mesh3dLease, Vec3};

#[path = "📤️mesh-pages.rs"]
mod mesh_pages;
use mesh_pages::SampleUpload;

const STEPS_PER_FRAME: usize = 4096;
static NEXT_PREVIEW_ALIAS: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, PartialEq, Eq)]
struct Source {
    mesh: Mesh3dLease,
    selection_revision: u64,
    mesh_version: u64,
    draw_index: usize,
}

#[derive(Clone, Copy, PartialEq)]
struct Pose {
    model: [[f32; 4]; 4],
    pivot: Vec3,
    translation: Vec3,
    axis: Vec3,
    angle: f32,
    scale: Vec3,
    scale_frame: [f32; 4],
}

impl Pose {
    fn new(model: Mat4, motion: WorldComponentPreviewMotion<'_>) -> Option<Self> {
        if motion.translation == Vec3::ZERO && motion.angle == 0.0 && motion.scale == Vec3::new(1.0, 1.0, 1.0) {
            return None;
        }
        Some(Self { model: model.cols, pivot: motion.pivot, translation: motion.translation, axis: motion.axis, angle: motion.angle, scale: motion.scale, scale_frame: motion.scale_frame })
    }

    fn motion(self, target: &WorldComponentTransform) -> WorldComponentPreviewMotion<'_> {
        WorldComponentPreviewMotion { target, pivot: self.pivot, translation: self.translation, axis: self.axis, angle: self.angle, scale: self.scale, scale_frame: self.scale_frame }
    }
}

struct Sample {
    pose: Pose,
    version: u64,
    settled: bool,
}

struct Preparation {
    source: Source,
    mesh: WorldComponentPreviewMesh,
    topology_ready: bool,
    sample: Option<Sample>,
    alias: u64,
    resident: Option<SampleUpload>,
    retiring: Option<SampleUpload>,
    upload: Option<SampleUpload>,
    refused_pose: Option<Pose>,
    retried_pose: Option<Pose>,
}

pub(crate) enum PreviewProgress {
    Geometry((u64, u64)),
    Upload((u64, u64)),
}

impl PreviewProgress {
    pub(crate) fn presentation(self, locale: &str) -> (&'static str, f32) {
        let ((completed, total), en, de) = match self {
            Self::Geometry(counts) => (counts, "Preparing geometry", "Geometrie wird vorbereitet"),
            Self::Upload(counts) => (counts, "Updating preview", "Vorschau wird aktualisiert"),
        };
        let fraction = completed.min(total) as f32 / total.max(1) as f32;
        (if locale == "de" { de } else { en }, fraction)
    }
}

#[derive(Default)]
pub(crate) struct WorldComponentSelectionOwner {
    cursor: Option<Preparation>,
    refused: Option<Source>,
    next_version: u64,
    previewing: bool,
}

fn input(state: &World3dState) -> Option<(Source, Option<Pose>)> {
    let mask = state.gumball.component_transform.as_ref()?;
    if mask.vertex_ids.is_empty() || state.gumball.gumball_live_dispatch || !world3d_transform_gumball_is_active(&state.session, &state.gumball) {
        return None;
    }
    let (draw_index, draw, instance) = state.scene.draws.iter().enumerate().find_map(|(index, draw)| {
        draw.instances.iter().find(|instance| instance.id == mask.instance_id).map(|instance| (index, draw, instance))
    })?;
    let mesh = *state.scene.meshes.get(&draw.mesh_key)?;
    let pose = retained_component_preview(&state.gumball, &state.authority, &state.interaction, &state.scene).and_then(|motion| Pose::new(instance.model, motion));
    Some((Source { mesh, selection_revision: state.gumball.component_transform_revision, mesh_version: live_world3d_mesh_version(&state.scene, &draw.mesh_key), draw_index }, pose))
}

fn component_retained_effect(context: &mut StepContext<'_>, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError>) -> Result<Option<RetainedCloneProgress>, OriginalTurnFailure> {
    let grant = context.retained_grant();
    let Some((result, work)) = context.with_original_effect(grant, |_, effect| run(effect))? else { return Ok(None); };
    context.consume_work(work);
    match result {
        Ok(progress) => {
            if let Some(progress) = progress { context.consume_retained(progress)?; }
            Ok(progress)
        }
        Err(error) => Err(OriginalTurnFailure::debit_original(error, context)),
    }
}

fn component_mesh_step(
    context: &mut StepContext<'_>,
    run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<WorldComponentPreviewMeshStep, WorldComponentPreviewMeshError>,
) -> Result<Option<Result<WorldComponentPreviewMeshStep, Mesh3dFault>>, OriginalTurnFailure> {
    let mut step = None;
    component_retained_effect(context, |effect| match run(effect) {
        Ok(value) => { let progress = value.progress; step = Some(Ok(value)); Ok(Some(progress)) }
        Err(WorldComponentPreviewMeshError::Mesh(fault)) => { step = Some(Err(fault)); Ok(None) }
        Err(WorldComponentPreviewMeshError::Funding(error)) => Err(error),
    })?;
    Ok(step)
}

impl WorldComponentSelectionOwner {
    pub(crate) fn is_empty(&self) -> bool {
        self.cursor.is_none()
    }

    pub(crate) fn retire_step(&mut self, context: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        for _ in 0..STEPS_PER_FRAME {
            let Some(cursor) = self.cursor.as_mut() else { return Ok(true); };
            if context.retirement_should_yield() || !cursor.close_transport(context)? { return Ok(false); }
            let mut step = None;
            component_retained_effect(context, |effect| {
                let retired = cursor.mesh.close_step(effect)?;
                let progress = retired.progress;
                step = Some(retired);
                Ok(Some(progress))
            })?;
            let Some(step) = step else { return Ok(false); };
            if step.complete {
                self.cursor = None;
                return Ok(true);
            }
            if !step.advanced { break; }
        }
        Ok(self.is_empty())
    }

    pub(crate) fn progress(&self) -> Option<PreviewProgress> {
        let cursor = self.cursor.as_ref()?;
        if !cursor.topology_ready { return Some(PreviewProgress::Geometry(cursor.mesh.preparation_progress())); }
        cursor.mesh.sample_progress().map(PreviewProgress::Geometry).or_else(|| {
            cursor.upload.as_ref()?.progress(cursor.mesh.patch_count()?).map(PreviewProgress::Upload)
        })
    }
}

pub(crate) fn world_component_selection_pending(state: &World3dState) -> bool {
    let owner = &state.component_preview_selection;
    match input(state) {
        None => !owner.is_empty(),
        Some((source, _)) if owner.refused == Some(source) => !owner.is_empty(),
        Some((source, pose)) => pose.is_some() && world_component_preview_handoff_active(&state.authority) || owner.cursor.as_ref().is_none_or(|cursor| {
            cursor.source != source || !cursor.topology_ready ||
                cursor.upload.is_some() || cursor.retiring.is_some() ||
                pose.map_or(cursor.sample.is_some() || cursor.resident.is_some(), |pose| {
                    cursor.resident.as_ref().is_some_and(SampleUpload::needs_draw) || cursor.refused_pose != Some(pose) && cursor.sample.as_ref().is_none_or(|sample| {
                        sample.pose != pose || !sample.settled || (owner.previewing && cursor.resident.as_ref().and_then(SampleUpload::sealed).is_none_or(|(resident, _)| resident.version() != sample.version))
                    })
                })
        }),
    }
}

/// 🧩️ Prepares component topology and samples the visible drag under the frame's retained grant.
pub fn step_world_component_selection(state: &mut World3dState, context: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    if context.is_cancelled() { return Ok(()); }
    let requested = input(state);
    let source = requested.map(|(source, _)| source);
    let owner = &mut state.component_preview_selection;
    if owner.cursor.as_ref().is_some_and(|held| Some(held.source) != source) && !owner.retire_step(context)? {
        return Ok(());
    }
    let Some((source, pose)) = requested else { owner.refused = None; return Ok(()); };
    if owner.refused == Some(source) {
        owner.retire_step(context)?;
        return Ok(());
    }
    if owner.cursor.is_none() {
        match WorldComponentPreviewMesh::new(source.mesh, source.selection_revision) {
            Ok(mesh) => {
                let Ok(alias) = NEXT_PREVIEW_ALIAS.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1)) else {
                    owner.refused = Some(source);
                    return Ok(());
                };
                owner.cursor = Some(Preparation { source, mesh, topology_ready: false, sample: None, alias, resident: None, retiring: None, upload: None, refused_pose: None, retried_pose: None });
            }
            Err(Mesh3dFault::Busy) => return Ok(()),
            Err(_) => { owner.refused = Some(source); return Ok(()); }
        }
    }
    let Some(cursor) = owner.cursor.as_mut() else { return Ok(()); };
    let Some(mask) = state.gumball.component_transform.as_ref() else { return Ok(()); };
    for _ in 0..STEPS_PER_FRAME {
        if context.should_yield() { break; }
        if !cursor.topology_ready {
            match component_mesh_step(context, |effect| cursor.mesh.prepare_step(&mask.vertex_ids, source.selection_revision, effect))? {
                Some(Ok(step)) => {
                    cursor.topology_ready = step.complete;
                    if !step.advanced && !step.complete { break; }
                }
                None | Some(Err(Mesh3dFault::Busy)) => break,
                Some(Err(_)) => { owner.refused = Some(source); break; }
            }
            continue;
        }
        if !cursor.advance_handoff(context)? { break; }
        let Some(pose) = pose else {
            if cursor.close_transport(context)? { cursor.sample = None; cursor.refused_pose = None; cursor.retried_pose = None; }
            break;
        };
        if cursor.refused_pose == Some(pose) { break; }
        if cursor.sample.as_ref().is_none_or(|sample| sample.pose != pose) {
            if let Some(upload) = cursor.upload.as_mut() {
                upload.cancel();
                if !upload.close_step(context)? { break; }
                cursor.upload = None;
            }
            let Some(version) = owner.next_version.checked_add(1) else { break; };
            if cursor.mesh.begin_sample(version, Mat4 { cols: pose.model }).is_err() { break; }
            owner.next_version = version;
            cursor.sample = Some(Sample { pose, version, settled: false });
            cursor.retried_pose = None;
        }
        if cursor.upload.is_some() { break; }
        let Some(sample) = cursor.sample.as_mut().filter(|sample| !sample.settled) else { break; };
        match component_mesh_step(context, |effect| cursor.mesh.sample_step(sample.pose.motion(mask), sample.version, effect))? {
            Some(Ok(step)) => {
                if !step.advanced && !step.complete { break; }
                sample.settled = step.complete;
                if step.complete { break; }
            }
            None | Some(Err(Mesh3dFault::Busy)) => break,
            Some(Err(_)) => { cursor.refused_pose = Some(sample.pose); cursor.sample = None; break; }
        }
    }
    Ok(())
}

impl Preparation {
    fn close_transport(&mut self, context: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        for slot in [&mut self.upload, &mut self.resident, &mut self.retiring] {
            let Some(sample) = slot.as_mut() else { continue; };
            sample.cancel();
            if !sample.close_step(context)? { return Ok(false); }
            *slot = None;
        }
        Ok(true)
    }

    fn advance_handoff(&mut self, context: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(retiring) = self.retiring.as_mut() {
            if retiring.close_step(context)? { self.retiring = None; }
        }
        if self.upload.as_ref().is_some_and(SampleUpload::presented) {
            if self.retiring.is_some() { return Ok(false); }
            self.retiring = self.resident.take();
            self.resident = self.upload.take();
        }
        Ok(true)
    }

    fn step_upload(&mut self, pose: Pose, base_key: &str, collision: bool, context: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.advance_handoff(context)? { return Ok(()); }
        if self.sample.as_ref().is_none_or(|sample| sample.pose != pose) {
            if let Some(upload) = self.upload.as_mut() {
                upload.cancel();
                if upload.close_step(context)? { self.upload = None; }
            }
            return Ok(());
        }
        if let Some(upload) = self.upload.as_mut() {
            match upload.status() {
                PreparedMeshPreviewStatus::Pending { .. } => return upload.prepare_page(&self.mesh, context),
                PreparedMeshPreviewStatus::Sealed { .. } => return upload.prepare_marker(context),
                PreparedMeshPreviewStatus::Invalid { .. } => {
                    if upload.close_step(context)? {
                        self.upload = None;
                        if let Some(sample) = self.sample.as_ref() {
                            if self.retried_pose == Some(sample.pose) {
                                self.refused_pose = Some(sample.pose);
                            } else {
                                self.retried_pose = Some(sample.pose);
                                self.sample = None;
                            }
                        }
                    }
                    return Ok(());
                }
            }
        }
        if self.resident.as_ref().is_some_and(SampleUpload::needs_draw) { return Ok(()); }
        let Some(sample) = self.sample.as_ref().filter(|sample| sample.settled && self.refused_pose != Some(sample.pose)) else { return Ok(()); };
        if self.resident.as_ref().and_then(SampleUpload::sealed).is_some_and(|(resident, _)| resident.version() == sample.version) {
            return Ok(());
        }
        let encoded = preview_key(self.alias);
        let key = std::str::from_utf8(&encoded).expect("fixed ASCII preview key");
        let Some(identity) = PreparedMeshPreviewIdentity::new(key, sample.version, base_key, self.source.mesh_version).filter(|_| !collision) else {
            self.refused_pose = Some(sample.pose);
            return Ok(());
        };
        if self.mesh.patch_count().is_none_or(|count| count == 0) {
            self.refused_pose = Some(sample.pose);
            return Ok(());
        }
        self.upload = SampleUpload::admit(identity, &self.mesh, context)?;
        Ok(())
    }
}

fn preview_key(id: u64) -> [u8; PreparedMeshPreviewIdentity::KEY_PREFIX.len() + 16] {
    let prefix = PreparedMeshPreviewIdentity::KEY_PREFIX.as_bytes();
    let mut key = [0; PreparedMeshPreviewIdentity::KEY_PREFIX.len() + 16];
    key[..prefix.len()].copy_from_slice(prefix);
    let hex = b"0123456789abcdef";
    for (shift, output) in key[prefix.len()..].iter_mut().rev().enumerate() {
        *output = hex[((id >> (shift * 4)) & 15) as usize];
    }
    key
}

/// 📤️ Funds the next sample page and the accepted alias used by the forthcoming paint turn.
pub fn step_world_component_preview_frame(state: &mut World3dState, context: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if context.is_cancelled() { return Ok(true); }
    let Some((source, Some(pose))) = input(state) else { return Ok(true); };
    state.component_preview_selection.previewing = true;
    let Some(draw) = state.scene.draws.get(source.draw_index) else { return Ok(true); };
    let Some(cursor) = state.component_preview_selection.cursor.as_mut().filter(|cursor| cursor.source == source && cursor.topology_ready) else { return Ok(true); };
    let encoded = preview_key(cursor.alias);
    let key = std::str::from_utf8(&encoded).expect("fixed ASCII preview key");
    if let Some(resident) = cursor.resident.as_mut() { resident.prepare_marker(context)?; }
    cursor.step_upload(pose, &draw.mesh_key, state.scene.meshes.contains_key(key), context)?;
    if let Some(upload) = cursor.upload.as_mut().filter(|upload| upload.presented()) { upload.prepare_marker(context)?; }
    if let Some(resident) = cursor.resident.as_mut() { resident.prepare_marker(context)?; }
    Ok(cursor.upload.as_ref().is_some_and(SampleUpload::marker_ready)
        || cursor.resident.as_ref().is_some_and(SampleUpload::marker_ready)
        || context.retained_progress().copied_items == 0)
}

pub(crate) fn paint_world_component_preview(state: &mut World3dState, context: &mut World3dBuildContext) -> Option<(PreparedMeshPreviewIdentity, ([f32; 3], [f32; 3]))> {
    let (source, Some(pose)) = input(state)? else { return None; };
    let cursor = state.component_preview_selection.cursor.as_mut().filter(|cursor| cursor.source == source)?;
    if let Some(upload) = cursor.upload.as_mut() {
        if cursor.sample.as_ref().is_some_and(|sample| sample.pose == pose) {
            upload.submit(context);
            if let Some(alias) = upload.use_alias(context) { return Some(alias); }
        } else if upload.presented() {
            if let Some(alias) = upload.use_alias(context) { return Some(alias); }
        }
    }
    cursor.resident.as_mut()?.use_alias(context)
}
