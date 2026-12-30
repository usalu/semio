//! 🧵️ Lowpoly retained commands: the migrated tool ids, the retained payload limits, the command disposition and admission, the resumable reducer, the command work cursor and the owned tool job factory.

use super::*;
use semio_s_artifact_lowpoly_lowpoly_commands::paint::{anchor_edit, brush_size_steps};
use crate::{lowpoly_paint_publish, lowpoly_paint_step, lowpoly_paint_window, lowpoly_uv_step};
use semio_s_artifact_lowpoly_lowpoly_commands::staged::{self, StagedWork};
use semio_s_artifact_lowpoly_lowpoly_kit::running::RunningJob;
use semio_s_artifact_lowpoly_lowpoly_commands::uv::UvWork;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;

//#region 🧵️RetainedCommands
const LOWPOLY_RETAINED_PAYLOAD_SCHEMA: &str = "lowpoly.command.v1";

pub(super) const LOWPOLY_RETAINED_RAW_BYTES: usize = 16_384;
/// 🧱️ Variant, record, two field ids and two raw UTF-8 string lengths fit this Pack framing bound.
const LOWPOLY_IMPORT_WIRE_FRAMING_BYTES: usize = 32;
pub(super) const LOWPOLY_IMPORT_RAW_BYTES: usize = media::LOWPOLY_MESH_FILE_BYTES + LOWPOLY_RETAINED_FIELD_BYTES + LOWPOLY_IMPORT_WIRE_FRAMING_BYTES;
pub(super) const LOWPOLY_IMPORT_TOOL_IDS: &[&str] = &["importMeshFile", "importPaintTexture", "importSnapshotJson", "replaceSnapshotJson"];
pub(super) const LOWPOLY_SNAPSHOT_JSON_BYTES: usize = semio_s_artifact_lowpoly_lowpoly_commands::document::LOWPOLY_SNAPSHOT_JSON_BYTES;
pub(super) const LOWPOLY_SNAPSHOT_JSON_RAW_BYTES: usize = LOWPOLY_SNAPSHOT_JSON_BYTES + LOWPOLY_IMPORT_WIRE_FRAMING_BYTES;

pub(super) const LOWPOLY_RETAINED_WORK_ITEMS: usize = 258;

const LOWPOLY_RETAINED_FIELD_BYTES: usize = 4_096;

pub(super) const LOWPOLY_MIGRATED_TOOL_IDS: &[&str] = &[
    "patchObject",
    "addPaintLayer",
    "paintLayer",
    "paintColor",
    "resizePaintTexture",
    "exportPaintTexture",
    "loadPaintTextureRequest",
    "setActiveObject",
    "setActivePaintLayer",
    "setUtilityParam",
    "engagementInput",
    "toggleShowEdges",
    "toggleSun",
    "setSunAzimuth",
    "setSunElevation",
    "setSunIntensity",
    "setCamera",
    "exportMesh",
    "loadMeshRequest",
    "deleteSelection",
    "duplicateObject",
    "paintSample",
    "extrude",
    "inset",
    "bevel",
    "loopCut",
    "subdivide",
    "triangulate",
    "mirror",
    "decimate",
    "flipFaces",
    "merge",
    "dissolve",
    "snap",
    "toggleSmooth",
    "unwrapActive",
    "markUvSeam",
    "clearSeam",
    "packUvIslands",
    "averageUvScale",
    "projectUv",
    "seamByAngle",
    "transformUv",
    "snapUv",
    "alignUv",
    "distributeUv",
    "translateSelection",
    "rotateSelection",
    "scaleSelection",
    "paintFill",
    "fillBucket",
    "engagementSubmit",
    "paintStroke",
    "paintAt",
    "canvasPointerDown",
    "canvasPointerMove",
    "canvasPointerUp",
    "addPrimitive",
    "startOperation",
    "updateOperation",
    "confirmOperation",
    "cancelOperation",
    "repeatOperation",
    "toggleSnapping",
    "cameraView",
    "frameCamera",
    "adjustOperation",
    "canvasEscape",
    "worldPointerDown",
    "worldPointerMove",
    "worldPointerUp",
    "worldPointerCancel",
    "updatePrimitive",
    "knife",
    "knifePath",
    "fillHoles",
    "bridge",
    "recalculateNormals",
    "selectNone",
    "selectInvert",
    "selectGrow",
    "selectShrink",
    "selectLoop",
    "selectRing",
    "selectLinked",
    "selectSimilar",
    "toggleObjectHidden",
    "toggleObjectLocked",
    "moveObjectOrder",
    "joinObjects",
    "separateSelection",
    "setObjectOrigin",
    "applyTransform",
    "setObjectTransform",
    "alignObjects",
    "distributeObjects",
    "isolateSelection",
    "showAllObjects",
    "groupObjects",
    "ungroupObjects",
    "renameGroup",
    "selectGroup",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum LowpolyCommandDisposition {
    Artifact = 1,
    Config = 2,
    HostOnly = 3,
    ArtifactTransient = 6,
    /// 🌱️ `addPrimitive` only: its handler unconditionally emits both an `Artifact` mutation
    /// (`CreateObject`) and a `Config` mutation (`SetActiveObject`), AND — like every other
    /// `session::build_doc`/`mesh_edit` reacher — republishes the transient, so it needs the same rehydrate-then-republish treatment `ArtifactTransient` documents.
    /// The coordinator's own schema edit (`schema://s.lowpoly/LowpolyInteractiveJobPartition`'s 8th
    /// `oneOf` arm, `["Artifact","Config","Transient"]`/`["Artifact","Config"]`) is what makes this
    /// representable.
    ArtifactConfigTransient = 7,
}

pub(super) fn lowpoly_command_disposition(tool_id: &str) -> Option<LowpolyCommandDisposition> {
    Some(match tool_id {
        "moveObjectOrder" | "setObjectTransform" | "alignObjects" | "distributeObjects" | "groupObjects" | "ungroupObjects" | "renameGroup" => LowpolyCommandDisposition::Artifact,
        "selectGroup" => LowpolyCommandDisposition::HostOnly,
        "selectNone" | "selectInvert" | "selectGrow" | "selectShrink" | "selectLoop" | "selectRing" | "selectLinked" | "selectSimilar" => LowpolyCommandDisposition::HostOnly,
        "knife" | "knifePath" | "fillHoles" | "bridge" | "recalculateNormals" | "joinObjects" | "separateSelection" | "setObjectOrigin" | "applyTransform" => LowpolyCommandDisposition::ArtifactTransient,
        "patchObject" | "addPaintLayer" | "paintLayer" | "resizePaintTexture" | "paintFill" | "fillBucket" | "translateSelection" | "rotateSelection" | "scaleSelection" => LowpolyCommandDisposition::Artifact,
        "extrude" | "inset" | "bevel" | "loopCut" | "subdivide" | "triangulate" | "mirror" | "decimate" | "flipFaces" | "merge" | "dissolve" | "snap" | "toggleSmooth" | "unwrapActive" | "markUvSeam" | "clearSeam" | "deleteSelection" => LowpolyCommandDisposition::ArtifactTransient,
        "packUvIslands" | "averageUvScale" | "projectUv" | "seamByAngle" | "snapUv" | "alignUv" | "distributeUv" => LowpolyCommandDisposition::ArtifactTransient,
        "transformUv" => LowpolyCommandDisposition::ArtifactConfigTransient,
        "importSnapshotJson" | "replaceSnapshotJson" | "exportMesh" | "loadMeshRequest" | "exportPaintTexture" | "loadPaintTextureRequest" => LowpolyCommandDisposition::HostOnly,
        "importMeshFile" | "importPaintTexture" => LowpolyCommandDisposition::Artifact,
        "paintStroke" | "paintAt" | "canvasPointerDown" | "canvasPointerMove" | "canvasPointerUp" | "canvasEscape" => LowpolyCommandDisposition::ArtifactConfigTransient,
        "addPrimitive" | "updatePrimitive" | "duplicateObject" | "confirmOperation" | "engagementSubmit" => LowpolyCommandDisposition::ArtifactConfigTransient,
        tool_id if LOWPOLY_MIGRATED_TOOL_IDS.contains(&tool_id) => LowpolyCommandDisposition::Config,
        _ => return None,
    })
}

/// ⚙️ Fuel of one worker step: a staged command floods up to this many pixels or runs as many kernel chunks as its deadline
/// admits before it yields.
pub(super) const LOWPOLY_WORK_UNITS_PER_STEP: u64 = 4_096;

pub(super) fn lowpoly_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(LOWPOLY_RETAINED_RAW_BYTES, LOWPOLY_RETAINED_WORK_ITEMS, LOWPOLY_WORK_UNITS_PER_STEP, 32 * 1024 * 1024, 7_500, 1, 1)
}

pub(super) fn lowpoly_import_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(LOWPOLY_IMPORT_RAW_BYTES, LOWPOLY_RETAINED_WORK_ITEMS, LOWPOLY_WORK_UNITS_PER_STEP, 32 * 1024 * 1024, 7_500, 1, 1)
}

pub(super) fn lowpoly_command_maximum_raw_bytes(command: &LowpolyCommand) -> usize {
    match command {
        LowpolyCommand::ImportMeshFile(_) | LowpolyCommand::ImportPaintTexture(_) => LOWPOLY_IMPORT_RAW_BYTES,
        LowpolyCommand::ImportSnapshotJson(_) | LowpolyCommand::ReplaceSnapshotJson(_) => LOWPOLY_SNAPSHOT_JSON_RAW_BYTES,
        _ => LOWPOLY_RETAINED_RAW_BYTES,
    }
}

pub(super) fn lowpoly_snapshot_admitted(snapshot: &LowpolySnapshot) -> bool {
    snapshot.schema.len() <= LOWPOLY_RETAINED_FIELD_BYTES
        && snapshot.objects.iter().all(|object| {
            object.id.len() <= LOWPOLY_RETAINED_FIELD_BYTES
                && object.name.len() <= LOWPOLY_RETAINED_FIELD_BYTES
                && object.mesh.as_ref().is_none_or(|mesh| mesh.child_id.len() <= LOWPOLY_RETAINED_FIELD_BYTES && mesh.target.to_uri().len() <= LOWPOLY_RETAINED_FIELD_BYTES)
                && object.paint_layers.iter().all(|layer| layer.name.len() <= LOWPOLY_RETAINED_FIELD_BYTES && layer.blend_mode.len() <= LOWPOLY_RETAINED_FIELD_BYTES && layer.validate_pixels().is_ok())
        })
}

pub(super) fn lowpoly_command_admitted(command: &LowpolyCommand, snapshot: &LowpolySnapshot, config: &LowpolyConfig) -> bool {
    let field = |value: &str| value.len() <= LOWPOLY_RETAINED_FIELD_BYTES;
    snapshot.schema.len() <= LOWPOLY_RETAINED_FIELD_BYTES
        && lowpoly_config_retained_bytes(config) <= LOWPOLY_CONFIG_STORE_MAXIMUM_BYTES
        && match command {
            LowpolyCommand::PatchObject(payload) => field(&payload.object_id) && field(&payload.field) && payload.value_json.as_deref().is_none_or(field),
            LowpolyCommand::AddPaintLayer(payload) => payload.object_id.as_deref().is_none_or(field) && payload.name.as_deref().is_none_or(field),
            LowpolyCommand::PaintColor(payload) => field(&payload.value),
            LowpolyCommand::ExportPaintTexture(payload) => payload.object_id.as_deref().is_none_or(field),
            LowpolyCommand::LoadPaintTextureRequest(_) => true,
            LowpolyCommand::ImportPaintTexture(payload) => field(&payload.name) && payload.object_id.as_deref().is_none_or(field) && payload.payload.len() <= media::LOWPOLY_MESH_FILE_BYTES,
            LowpolyCommand::ResizePaintTexture(payload) => payload.object_id.as_deref().is_none_or(field) && field(&payload.value),
            LowpolyCommand::PaintLayer(payload) => field(&payload.op) && payload.object_id.as_deref().is_none_or(field) && payload.value_json.as_deref().is_none_or(field),
            LowpolyCommand::SetActiveObject(payload) => field(&payload.object_id),
            LowpolyCommand::SetUtilityParam(payload) => field(&payload.key) && field(&payload.value_json),
            LowpolyCommand::EngagementInput(payload) => field(&payload.value),
            LowpolyCommand::ImportSnapshotJson(payload) => payload.json.len() <= LOWPOLY_SNAPSHOT_JSON_BYTES,
            LowpolyCommand::ReplaceSnapshotJson(payload) => payload.json.len() <= LOWPOLY_SNAPSHOT_JSON_BYTES,
            LowpolyCommand::ExportMesh(payload) => field(&payload.format) && payload.up_axis.as_deref().is_none_or(field),
            LowpolyCommand::LoadMeshRequest(payload) => payload.mode.as_deref().is_none_or(field),
            LowpolyCommand::ImportMeshFile(payload) => field(&payload.name) && payload.mode.as_deref().is_none_or(field) && payload.payload.len() <= media::LOWPOLY_MESH_FILE_BYTES,
            LowpolyCommand::UpdatePrimitive(_) => true,
            LowpolyCommand::Knife(_) => true,
            LowpolyCommand::KnifePath(payload) => payload.points.len() <= 256,
            LowpolyCommand::FillHoles(_) => true,
            LowpolyCommand::Bridge(_) => true,
            LowpolyCommand::RecalculateNormals(_) => true,
            LowpolyCommand::SelectNone(_) => true,
            LowpolyCommand::SelectInvert(_) => true,
            LowpolyCommand::SelectGrow(_) => true,
            LowpolyCommand::SelectShrink(_) => true,
            LowpolyCommand::SelectLoop(_) => true,
            LowpolyCommand::SelectRing(_) => true,
            LowpolyCommand::SelectLinked(_) => true,
            LowpolyCommand::SelectSimilar(_) => true,
            LowpolyCommand::ToggleObjectHidden(payload) => payload.object_id.as_deref().is_none_or(field),
            LowpolyCommand::ToggleObjectLocked(payload) => payload.object_id.as_deref().is_none_or(field),
            LowpolyCommand::MoveObjectOrder(payload) => payload.object_id.as_deref().is_none_or(field) && payload.target_row_id.as_deref().is_none_or(field) && payload.drop_position.as_deref().is_none_or(field),
            LowpolyCommand::IsolateSelection(_) | LowpolyCommand::ShowAllObjects(_) => true,
            LowpolyCommand::GroupObjects(payload) => payload.name.as_deref().is_none_or(field),
            LowpolyCommand::UngroupObjects(payload) => payload.group_id.as_deref().is_none_or(field),
            LowpolyCommand::RenameGroup(payload) => field(&payload.group_id) && field(&payload.value),
            LowpolyCommand::SelectGroup(payload) => field(&payload.group_id),
            LowpolyCommand::JoinObjects(_) => true,
            LowpolyCommand::SeparateSelection(_) => true,
            LowpolyCommand::SetObjectOrigin(payload) => payload.to.as_deref().is_none_or(field),
            LowpolyCommand::ApplyTransform(_) => true,
            LowpolyCommand::SetObjectTransform(payload) => payload.object_id.as_deref().is_none_or(field) && field(&payload.field) && field(&payload.axis),
            LowpolyCommand::AlignObjects(payload) => payload.axis.as_deref().is_none_or(field) && payload.mode.as_deref().is_none_or(field),
            LowpolyCommand::DistributeObjects(payload) => payload.axis.as_deref().is_none_or(field),
            LowpolyCommand::DeleteSelection(_) => true,
            LowpolyCommand::DuplicateObject(payload) => payload.object_id.as_deref().is_none_or(field),
            LowpolyCommand::PaintSample(payload) => payload.object_id.as_deref().is_none_or(field),
            LowpolyCommand::SetActivePaintLayer(_)
            | LowpolyCommand::ToggleShowEdges(_)
            | LowpolyCommand::ToggleSun(_)
            | LowpolyCommand::SetSunAzimuth(_)
            | LowpolyCommand::SetSunElevation(_)
            | LowpolyCommand::SetSunIntensity(_)
            | LowpolyCommand::SetCamera(_)
            | LowpolyCommand::UpdateOperation(_)
            | LowpolyCommand::ConfirmOperation(_)
            | LowpolyCommand::CancelOperation(_)
            | LowpolyCommand::RepeatOperation(_)
            | LowpolyCommand::ToggleSnapping(_)
            | LowpolyCommand::AdjustOperation(_)
            | LowpolyCommand::CanvasEscape(_)
            | LowpolyCommand::WorldPointerDown(_)
            | LowpolyCommand::WorldPointerMove(_)
            | LowpolyCommand::WorldPointerUp(_)
            | LowpolyCommand::WorldPointerCancel(_) => true,
            LowpolyCommand::StartOperation(payload) => field(&payload.kind),
            LowpolyCommand::CameraView(payload) => field(&payload.view),
            LowpolyCommand::FrameCamera(payload) => payload.scope.as_deref().is_none_or(field),
            LowpolyCommand::Extrude(_)
            | LowpolyCommand::Inset(_)
            | LowpolyCommand::Bevel(_)
            | LowpolyCommand::LoopCut(_)
            | LowpolyCommand::Subdivide(_)
            | LowpolyCommand::Triangulate(_)
            | LowpolyCommand::Decimate(_)
            | LowpolyCommand::Merge(_)
            | LowpolyCommand::Dissolve(_)
            | LowpolyCommand::Snap(_)
            | LowpolyCommand::ToggleSmooth(_)
            | LowpolyCommand::UnwrapActive(_)
            | LowpolyCommand::ClearSeam(_)
            | LowpolyCommand::PackUvIslands(_)
            | LowpolyCommand::AverageUvScale(_)
            | LowpolyCommand::SeamByAngle(_)
            | LowpolyCommand::SnapUv(_)
            | LowpolyCommand::TranslateSelection(_)
            | LowpolyCommand::RotateSelection(_)
            | LowpolyCommand::ScaleSelection(_)
            | LowpolyCommand::CanvasPointerUp(_) => true,
            LowpolyCommand::Mirror(payload) => payload.axis.as_deref().is_none_or(field),
            LowpolyCommand::FlipFaces(payload) => payload.object_id.as_deref().is_none_or(field) && payload.mesh_revision.as_deref().is_none_or(field),
            LowpolyCommand::MarkUvSeam(_) => true,
            LowpolyCommand::ProjectUv(payload) => payload.kind.as_deref().is_none_or(field) && payload.model_window_id.as_deref().is_none_or(field),
            LowpolyCommand::TransformUv(payload) => payload.mirror.as_deref().is_none_or(field),
            LowpolyCommand::AlignUv(payload) => payload.edge.as_deref().is_none_or(field),
            LowpolyCommand::DistributeUv(payload) => payload.axis.as_deref().is_none_or(field),
            LowpolyCommand::EngagementSubmit(payload) => payload.value.as_deref().is_none_or(field),
            LowpolyCommand::PaintFill(payload) => payload.object_id.as_deref().is_none_or(field),
            LowpolyCommand::FillBucket(payload) => payload.object_id.as_deref().is_none_or(field),
            LowpolyCommand::PaintStroke(payload) => payload.object_id.as_deref().is_none_or(field) && payload.phase.as_deref().is_none_or(field) && payload.reason.as_deref().is_none_or(field),
            LowpolyCommand::PaintAt(payload) => payload.object_id.as_deref().is_none_or(field) && payload.phase.as_deref().is_none_or(field) && payload.reason.as_deref().is_none_or(field),
            LowpolyCommand::CanvasPointerDown(payload) => payload.object_id.as_deref().is_none_or(field),
            LowpolyCommand::CanvasPointerMove(payload) => payload.object_id.as_deref().is_none_or(field),
            LowpolyCommand::AddPrimitive(payload) => payload.kind.as_deref().is_none_or(field),
        }
}

fn lowpoly_sample_pixel(snapshot: &LowpolySnapshot, config: &LowpolyConfig, payload: &paint_sample::PaintSample) -> Emit<LowpolyMutation, LowpolyConfigMutation> {
    let Some((u, v)) = semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::paint_uv_from_command(payload.u, payload.v, payload.x, payload.y) else { return Emit::default() };
    let object_id = payload.object_id.clone().unwrap_or_else(|| resolve_active_object_id(snapshot, config));
    let Some(object) = snapshot.objects.iter().find(|object| object.id == object_id) else { return Emit::default() };
    let size = object.texture_side();
    let x = ((u.clamp(0.0, 1.0) * (size as f32 - 1.0)).round() as usize).min(size - 1);
    let y = (((1.0 - v.clamp(0.0, 1.0)) * (size as f32 - 1.0)).round() as usize).min(size - 1);
    let offset = (y * size + x) * 4;
    let mut under = [1.0_f64; 3];
    for layer in object.paint_layers.iter().filter(|layer| layer.visible) {
        let source: [u8; 4] = if layer.pixels.is_empty() {
            [0; 4]
        } else {
            let Some(texel) = layer.pixels.get(offset..offset + 4) else { continue };
            [texel[0], texel[1], texel[2], texel[3]]
        };
        let alpha = f64::from(source[3]) / 255.0 * f64::from(layer.opacity.clamp(0.0, 1.0));
        if alpha <= 0.0 {
            continue;
        }
        let blend = semio_s_artifact_lowpoly_lowpoly_model::paint_texture::PaintBlend::from_id(&layer.blend_mode);
        for channel in 0..3 {
            under[channel] += alpha * (blend.mix(under[channel], f64::from(source[channel]) / 255.0) - under[channel]);
        }
    }
    let [red, green, blue] = under.map(|channel| (channel * 255.0).round().clamp(0.0, 255.0) as u8);
    Emit::config(vec![LowpolyConfigMutation::SetPaintColor(SetPaintColorEdit { r: red, g: green, b: blue, a: 255 })])
}

/// 🕹️ The selection one dispatch acts on, read from the interaction state.
struct LowpolyDispatch {
    selection: semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySelection,
    selection_object_id: Option<String>,
    selected_object_ids: Vec<String>,
}

impl LowpolyDispatch {
    fn new(snapshot: &LowpolySnapshot, config: &LowpolyConfig, interaction: &protocol::InteractionState) -> Self {
        let empty = protocol::DomainSelection::default();
        let domain = interaction.selection.get(MESH_INTERACTION_DOMAIN).unwrap_or(&empty);
        let active_object_id = semio_s_artifact_lowpoly_lowpoly_view::active_object_for_selection(snapshot, config, domain);
        let mut selection = selection_from_state(&active_object_id, domain);
        selection.keys = domain.ids.clone();
        Self {
            selection,
            selection_object_id: semio_s_artifact_lowpoly_lowpoly_view::selection_object_id(snapshot, domain),
            selected_object_ids: domain.ids.iter().filter_map(|raw| semio_s_artifact_lowpoly_lowpoly_view::parse_mesh_target_id(raw)).filter(|(_, component)| component.is_none()).map(|(object_id, _)| object_id).collect(),
        }
    }

    /// 🧵️ The scratch of a command that republishes the transient.
    fn scratch(&self, context: &ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>) -> LowpolyScratch {
        let mut scratch = LowpolyScratch::from_transient(&context.transient, self.selection.clone());
        scratch.set_selection_object_id(self.selection_object_id.clone());
        scratch.set_selected_object_ids(self.selected_object_ids.clone());
        scratch.set_model_camera(crate::model_window_config::from_snapshot(context.window_config.as_ref()));
        scratch
    }

    /// 🫙️ The scratch of a command that leaves the transient alone.
    fn bounded(&self, context: &ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>) -> LowpolyScratch {
        let mut scratch = LowpolyScratch::default();
        scratch.set_selection_object_id(self.selection_object_id.clone());
        scratch.set_selected_object_ids(self.selected_object_ids.clone());
        scratch.set_model_camera(crate::model_window_config::from_snapshot(context.window_config.as_ref()));
        scratch
    }
}

fn lowpoly_complete_with_transient(emit: Emit<LowpolyMutation, LowpolyConfigMutation>, scratch: &LowpolyScratch) -> ArtifactCommandWorkStep<EditorApp<LowpolyPlayApp>> {
    ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: EphemeralEmit { presence: Vec::new(), transient: vec![LowpolyTransientMutation::Snapshot { transient: scratch.transient_snapshot() }], window_transient: Vec::new() } }
}

/// ⏳️ The commands that can take long on a large mesh, texture or file and therefore run as [`StagedWork`].
pub(super) const LOWPOLY_STAGED_TOOL_IDS: &[&str] = &["decimate", "subdivide", "triangulate", "unwrapActive", "packUvIslands", "averageUvScale", "joinObjects", "paintFill", "fillBucket", "importMeshFile"];

const LOWPOLY_WRITING_PREVIEW: &[u8] = "{\"en\":\"Writing result\",\"de\":\"Ergebnis wird geschrieben\"}".as_bytes();

fn lowpoly_staged_work(command: &LowpolyCommand, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, scratch: &mut LowpolyScratch) -> Result<Box<dyn StagedWork>, Fault> {
    match command {
        LowpolyCommand::Decimate(payload) => staged::decimate(payload, doc, cfg, scratch),
        LowpolyCommand::Subdivide(_) => staged::subdivide(doc, cfg, scratch),
        LowpolyCommand::Triangulate(_) => staged::triangulate(doc, cfg, scratch),
        LowpolyCommand::UnwrapActive(_) => staged::unwrap(UvWork::Unwrap, doc, cfg, scratch),
        LowpolyCommand::PackUvIslands(_) => staged::unwrap(UvWork::Pack, doc, cfg, scratch),
        LowpolyCommand::AverageUvScale(_) => staged::unwrap(UvWork::AverageScale, doc, cfg, scratch),
        LowpolyCommand::JoinObjects(_) => staged::join(doc, cfg, scratch),
        LowpolyCommand::PaintFill(payload) => staged::fill("paintFill", payload.object_id.as_deref().or(scratch.selection_object_id()), payload.u, payload.v, payload.x, payload.y, doc, cfg),
        LowpolyCommand::FillBucket(payload) => staged::fill("fillBucket", payload.object_id.as_deref().or(scratch.selection_object_id()), payload.u, payload.v, payload.x, payload.y, doc, cfg),
        LowpolyCommand::ImportMeshFile(payload) => Ok(staged::import(&payload.name, &payload.payload, payload.mode.as_deref())),
        _ => Err(LowpolyFaultKind::Internal.fault("lowpoly-command-not-staged")),
    }
}

/// 🪣️ The fill a paint gesture command opens: its phase, window, object and press point.
struct LowpolyOpeningFill {
    phase: GesturePhase,
    window: String,
    object_id: String,
    point: (f32, f32),
}

fn uv_owns_pointer(context: &ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>) -> bool {
    context.view_state.as_deref().and_then(|view| view.window_utility(None)).is_some_and(semio_s_artifact_lowpoly_lowpoly_commands::uv::is_uv_utility)
}

/// 🖌️ A canvas press paints only when its window has no utility and the app has a paint tool.
fn canvas_paint_enabled(context: &ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>) -> bool {
    context.view_state.as_deref().is_some_and(|view| {
        view.window_utility(None).is_none()
            && view.active_tool_id.as_deref().is_some_and(semio_s_artifact_lowpoly_lowpoly_view::is_paint_tool)
    })
}

/// 🔎️ Whether `command` computes a flood: a fill press or one-shot fill click. A move or release of an open fill computes nothing.
fn lowpoly_opening_fill(command: &LowpolyCommand, snapshot: &LowpolySnapshot, config: &LowpolyConfig, context: &ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>) -> Option<LowpolyOpeningFill> {
    let tool = context.view_state.as_deref().and_then(|view| view.active_tool_id.as_deref());
    if matches!(command, LowpolyCommand::CanvasPointerDown(_)) && !canvas_paint_enabled(context) {
        return None;
    }
    if tool != Some("fill") {
        return None;
    }
    let (phase, reason, object_id, points) = match command {
        LowpolyCommand::PaintAt(payload) => (payload.phase.as_deref(), payload.reason.as_deref(), payload.object_id.as_deref(), payload.points()),
        LowpolyCommand::PaintStroke(payload) => (payload.phase.as_deref(), payload.reason.as_deref(), payload.object_id.as_deref(), payload.points()),
        LowpolyCommand::CanvasPointerDown(payload) => (Some("stream"), None, payload.object_id.as_deref(), payload.points()),
        _ => return None,
    };
    let phase = GesturePhase::parse(phase, reason)?;
    let window = lowpoly_paint_window(context);
    let held = context.transient.paint(&window).is_some();
    if matches!(phase, GesturePhase::Abort(_)) || (held && phase != GesturePhase::Once) {
        return None;
    }
    let object_id = object_id.map_or_else(|| resolve_active_object_id(snapshot, config), str::to_string);
    Some(LowpolyOpeningFill { phase, window, object_id, point: *points.first()? })
}

fn lowpoly_retained_reduce(
    command: &LowpolyCommand,
    snapshot: &LowpolySnapshot,
    config: &LowpolyConfig,
    history: &HistoryView,
    interaction: &protocol::InteractionState,
    context: &ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>,
    operation: &AppOperationContext,
) -> Result<ArtifactCommandWorkStep<EditorApp<LowpolyPlayApp>>, Fault> {
    if let Some(result) = crate::uv_window_config::window_emit(command, context.view_state.as_deref(), context.window_config.as_ref()) { return result.map(ArtifactCommandWorkStep::Complete); }
    let doc = ArtifactView::with_operation(snapshot, history, operation.clone());
    let cfg = ConfigView { snapshot: config, window: None };
    let dispatch = LowpolyDispatch::new(snapshot, config, interaction);
    macro_rules! threaded {
        ($handle:expr) => {{
            let mut threaded = dispatch.scratch(context);
            let step_emit = ($handle)(&doc, &cfg, &mut threaded)?;
            return Ok(lowpoly_complete_with_transient(step_emit, &threaded));
        }};
    }
    macro_rules! read_threaded {
        ($handle:expr) => {{
            let mut threaded = dispatch.scratch(context);
            return Ok(ArtifactCommandWorkStep::Complete(($handle)(&doc, &cfg, &mut threaded)?));
        }};
    }
    let mut bounded = dispatch.bounded(context);
    if matches!(command, LowpolyCommand::SetCamera(_) | LowpolyCommand::CameraView(_) | LowpolyCommand::FrameCamera(_)) {
        let threaded = dispatch.scratch(context);
        if let Some(result) = crate::model_window_config::model_emit(command, context.view_state.as_deref(), context.window_config.as_ref(), &doc, &cfg, &threaded) {
            return result.map(ArtifactCommandWorkStep::Complete);
        }
    }
    let emit = match command {
        LowpolyCommand::PatchObject(payload) => patch_object::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::AddPaintLayer(payload) => add_paint_layer::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::PaintLayer(payload) => paint_layer::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::PaintColor(payload) => paint_color::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::ExportPaintTexture(payload) => export_paint_texture::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::LoadPaintTextureRequest(payload) => load_paint_texture_request::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::ImportPaintTexture(payload) => import_paint_texture::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::ResizePaintTexture(payload) => resize_paint_texture::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::SetActiveObject(payload) => set_active_object::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::SetActivePaintLayer(payload) => set_active_paint_layer::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::SetUtilityParam(payload) => set_utility_param::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::EngagementInput(payload) => engagement_input::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::ToggleShowEdges(payload) => toggle_show_edges::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::ToggleSun(payload) => toggle_sun::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::SetSunAzimuth(payload) => set_sun_azimuth::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::SetSunElevation(payload) => set_sun_elevation::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::SetSunIntensity(payload) => set_sun_intensity::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::SetCamera(payload) => set_camera::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::CameraView(payload) => camera_view::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::AdjustOperation(payload) => adjust_operation::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::CanvasEscape(_) if context.transient.paint(&lowpoly_paint_window(context)).is_some() => return lowpoly_paint_step(Some("abort"), Some("captureLost"), None, &[], false, false, snapshot, config, context, operation),
        LowpolyCommand::CanvasEscape(payload) => canvas_escape::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::WorldPointerDown(payload) => world_pointer_down::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::WorldPointerMove(payload) => world_pointer_move::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::WorldPointerUp(payload) => world_pointer_up::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::WorldPointerCancel(payload) => world_pointer_cancel::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::CancelOperation(payload) => cancel_operation::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::UpdateOperation(payload) => {
            let tool = context.view_state.as_deref().and_then(|view| view.active_tool_id.as_deref());
            let operating = semio_s_artifact_lowpoly_lowpoly_kit::operation::LowpolyOperation::read(&semio_s_artifact_lowpoly_lowpoly_view::utility_params_value(config), semio_s_artifact_lowpoly_lowpoly_kit::operation::OPERATION_PARAM).is_some();
            if let Some(mutation) = brush_size_steps(config, tool, payload.steps, operating) {
                return Ok(ArtifactCommandWorkStep::Complete(Emit::config(vec![mutation])));
            }
            read_threaded!(|doc, cfg, ctx| update_operation::handle(payload, doc, cfg, ctx))
        }
        LowpolyCommand::ToggleSnapping(payload) => toggle_snapping::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::StartOperation(payload) => read_threaded!(|doc, cfg, ctx| start_operation::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::RepeatOperation(payload) => read_threaded!(|doc, cfg, ctx| repeat_operation::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::FrameCamera(payload) => read_threaded!(|doc, cfg, ctx| frame_camera::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::ConfirmOperation(payload) => threaded!(|doc, cfg, ctx| confirm_operation::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::ImportSnapshotJson(payload) => set_snapshot_json::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::ReplaceSnapshotJson(payload) => replace_snapshot_json::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::ExportMesh(payload) => export_mesh::handle_in_view(payload, &doc, &cfg, &mut bounded, context.view_state.as_deref()),
        LowpolyCommand::LoadMeshRequest(payload) => load_mesh_request::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::ImportMeshFile(payload) => import_mesh_file::handle_in_view(payload, &doc, context.view_state.as_deref()),
        LowpolyCommand::PaintSample(payload) => return Ok(ArtifactCommandWorkStep::Complete(lowpoly_sample_pixel(snapshot, config, payload))),
        LowpolyCommand::Extrude(payload) => threaded!(|doc, cfg, ctx| extrude::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::Inset(payload) => threaded!(|doc, cfg, ctx| inset::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::Bevel(payload) => threaded!(|doc, cfg, ctx| bevel::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::LoopCut(payload) => threaded!(|doc, cfg, ctx| loop_cut::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::Subdivide(payload) => threaded!(|doc, cfg, ctx| subdivide::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::Triangulate(payload) => threaded!(|doc, cfg, ctx| triangulate::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::Mirror(payload) => threaded!(|doc, cfg, ctx| mirror::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::Decimate(payload) => threaded!(|doc, cfg, ctx| decimate::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::FlipFaces(payload) => threaded!(|doc, cfg, ctx| flip_faces::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::Merge(payload) => threaded!(|doc, cfg, ctx| merge::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::Dissolve(payload) => threaded!(|doc, cfg, ctx| dissolve::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::Snap(payload) => threaded!(|doc, cfg, ctx| snap::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::ToggleSmooth(payload) => threaded!(|doc, cfg, ctx| toggle_smooth::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::UnwrapActive(payload) => threaded!(|doc, cfg, ctx| unwrap_active::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::MarkUvSeam(payload) => threaded!(|doc, cfg, ctx| mark_uv_seam::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::ClearSeam(payload) => threaded!(|doc, cfg, ctx| clear_seam::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::PackUvIslands(payload) => threaded!(|doc, cfg, ctx| pack_uv_islands::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::AverageUvScale(payload) => threaded!(|doc, cfg, ctx| average_uv_scale::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::ProjectUv(payload) => threaded!(|doc, cfg, ctx| project_uv::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SeamByAngle(payload) => threaded!(|doc, cfg, ctx| seam_by_angle::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::TransformUv(payload) => {
            let (payload, reset) = crate::uv_window_config::resolve_transform(payload, context.view_state.as_deref(), context.window_config.as_ref())?;
            let mut threaded = dispatch.scratch(context);
            let mut emit = transform_uv::handle(&payload, &doc, &cfg, &mut threaded)?;
            emit.window_config_mutations.extend(reset);
            return Ok(lowpoly_complete_with_transient(emit, &threaded));
        },
        LowpolyCommand::SnapUv(payload) => threaded!(|doc, cfg, ctx| snap_uv::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::AlignUv(payload) => threaded!(|doc, cfg, ctx| align_uv::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::DistributeUv(payload) => threaded!(|doc, cfg, ctx| distribute_uv::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::EngagementSubmit(payload) => threaded!(|doc, cfg, ctx| engagement_submit::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::TranslateSelection(payload) => read_threaded!(|doc, cfg, ctx| translate_selection::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::RotateSelection(payload) => read_threaded!(|doc, cfg, ctx| rotate_selection::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::ScaleSelection(payload) => read_threaded!(|doc, cfg, ctx| scale_selection::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::PaintStroke(payload) => return lowpoly_paint_step(payload.phase.as_deref(), payload.reason.as_deref(), payload.object_id.as_deref(), &payload.points(), true, true, snapshot, config, context, operation),
        LowpolyCommand::PaintAt(payload) => return lowpoly_paint_step(payload.phase.as_deref(), payload.reason.as_deref(), payload.object_id.as_deref(), &payload.points(), true, true, snapshot, config, context, operation),
        LowpolyCommand::CanvasPointerDown(_) | LowpolyCommand::CanvasPointerMove(_) | LowpolyCommand::CanvasPointerUp(_) if uv_owns_pointer(context) => {
            return lowpoly_uv_step(command, snapshot, config, interaction, context)?.ok_or_else(|| LowpolyFaultKind::Internal.fault("lowpoly-uv-pointer-unrouted"));
        }
        LowpolyCommand::CanvasPointerDown(_) if !canvas_paint_enabled(context) => return Ok(ArtifactCommandWorkStep::Complete(Emit::default())),
        LowpolyCommand::CanvasPointerDown(payload) => {
            let tool = context.view_state.as_deref().and_then(|view| view.active_tool_id.as_deref());
            let points = payload.line_points(snapshot, config, tool.unwrap_or_default());
            return lowpoly_paint_step(Some("stream"), None, payload.object_id.as_deref(), &points, true, false, snapshot, config, context, operation);
        }
        LowpolyCommand::CanvasPointerMove(payload) => return lowpoly_paint_step(Some("stream"), None, payload.object_id.as_deref(), &payload.points(), false, false, snapshot, config, context, operation),
        LowpolyCommand::CanvasPointerUp(payload) => {
            let (phase, reason) = payload.phase();
            let mut step = lowpoly_paint_step(Some(phase), reason, None, &[], false, false, snapshot, config, context, operation)?;
            if let ArtifactCommandWorkStep::Complete(emit) | ArtifactCommandWorkStep::CompleteWithEphemeral { emit, .. } = &mut step {
                let end = emit.artifact_mutations.iter().find_map(|mutation| match mutation {
                    LowpolyMutation::ApplyPaintStroke(stroke) => stroke.points.last().map(|point| anchor_edit(config, &stroke.object_id, *point)),
                    _ => None,
                });
                emit.config_mutations.extend(end);
            }
            return Ok(step);
        }
        LowpolyCommand::AddPrimitive(payload) => threaded!(|doc, cfg, ctx| add_primitive::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::DeleteSelection(payload) => threaded!(|doc, cfg, ctx| delete_selection::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::DuplicateObject(payload) => threaded!(|doc, cfg, ctx| duplicate_object::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::UpdatePrimitive(payload) => threaded!(|doc, cfg, ctx| update_primitive::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::Knife(payload) => threaded!(|doc, cfg, ctx| knife::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::KnifePath(payload) => threaded!(|doc, cfg, ctx| knife_path::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::FillHoles(payload) => threaded!(|doc, cfg, ctx| fill_holes::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::Bridge(payload) => threaded!(|doc, cfg, ctx| bridge::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::RecalculateNormals(payload) => threaded!(|doc, cfg, ctx| recalculate_normals::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SelectNone(payload) => read_threaded!(|doc, cfg, ctx| select_none::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SelectInvert(payload) => read_threaded!(|doc, cfg, ctx| select_invert::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SelectGrow(payload) => read_threaded!(|doc, cfg, ctx| select_grow::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SelectShrink(payload) => read_threaded!(|doc, cfg, ctx| select_shrink::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SelectLoop(payload) => read_threaded!(|doc, cfg, ctx| select_loop::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SelectRing(payload) => read_threaded!(|doc, cfg, ctx| select_ring::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SelectLinked(payload) => read_threaded!(|doc, cfg, ctx| select_linked::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SelectSimilar(payload) => read_threaded!(|doc, cfg, ctx| select_similar::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::IsolateSelection(payload) => read_threaded!(|doc, cfg, ctx| isolate_selection::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::ShowAllObjects(payload) => read_threaded!(|doc, cfg, ctx| show_all_objects::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::GroupObjects(payload) => read_threaded!(|doc, cfg, ctx| group_objects::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::UngroupObjects(payload) => read_threaded!(|doc, cfg, ctx| ungroup_objects::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::RenameGroup(payload) => read_threaded!(|doc, cfg, ctx| rename_group::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SelectGroup(payload) => read_threaded!(|doc, cfg, ctx| select_group::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::ToggleObjectHidden(payload) => read_threaded!(|doc, cfg, ctx| toggle_object_hidden::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::ToggleObjectLocked(payload) => read_threaded!(|doc, cfg, ctx| toggle_object_locked::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::MoveObjectOrder(payload) => read_threaded!(|doc, cfg, ctx| move_object_order::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::JoinObjects(payload) => threaded!(|doc, cfg, ctx| join_objects::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SeparateSelection(payload) => threaded!(|doc, cfg, ctx| separate_selection::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SetObjectOrigin(payload) => threaded!(|doc, cfg, ctx| set_object_origin::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::ApplyTransform(payload) => threaded!(|doc, cfg, ctx| apply_transform::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::SetObjectTransform(payload) => read_threaded!(|doc, cfg, ctx| set_object_transform::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::AlignObjects(payload) => read_threaded!(|doc, cfg, ctx| align_objects::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::DistributeObjects(payload) => read_threaded!(|doc, cfg, ctx| distribute_objects::handle(payload, doc, cfg, ctx)),
        LowpolyCommand::PaintFill(payload) => paint_fill::handle(payload, &doc, &cfg, &mut bounded),
        LowpolyCommand::FillBucket(payload) => fill_bucket::handle(payload, &doc, &cfg, &mut bounded),
    }?;
    Ok(ArtifactCommandWorkStep::Complete(emit))
}

/// 🔒️ Refuses a modal operation or a brush before it starts on a locked object; every other edit is checked on its leaves.
fn lowpoly_guard_target(command: &LowpolyCommand, snapshot: &LowpolySnapshot, config: &LowpolyConfig, interaction: &protocol::InteractionState) -> Result<(), Fault> {
    let named = match command {
        LowpolyCommand::StartOperation(_) | LowpolyCommand::RepeatOperation(_) | LowpolyCommand::AdjustOperation(_) => None,
        LowpolyCommand::PaintStroke(payload) => payload.object_id.clone(),
        LowpolyCommand::PaintAt(payload) => payload.object_id.clone(),
        LowpolyCommand::CanvasPointerDown(payload) => payload.object_id.clone(),
        LowpolyCommand::PaintFill(payload) => payload.object_id.clone(),
        LowpolyCommand::FillBucket(payload) => payload.object_id.clone(),
        _ => return Ok(()),
    };
    let empty = protocol::DomainSelection::default();
    let selected = interaction.selection.get(MESH_INTERACTION_DOMAIN).unwrap_or(&empty);
    let id = named.unwrap_or_else(|| semio_s_artifact_lowpoly_lowpoly_view::active_object_for_selection(snapshot, config, selected));
    semio_s_artifact_lowpoly_lowpoly_view::ensure_objects_unlocked(config, std::slice::from_ref(&id))
}

fn lowpoly_tool_identity(tool_id: &str) -> u64 {
    tool_id.bytes().fold(0xcbf2_9ce4_8422_2325, |digest, byte| (digest ^ u64::from(byte)).wrapping_mul(0x1000_0000_01b3))
}

/// 🕸️ A single mesh topology seal paid from the command's original turn budget.
pub(super) struct LowpolyTopologySealWork {
    object_index: usize,
    object_id: String,
    cursor: semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyTopologySealCursor,
}

/// 📶️ The progress of a paid topology-sealing turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LowpolyTopologySealStep { Pending, Ready, Cancelled }

impl LowpolyTopologySealWork {
    /// 🆕️ Binds the cursor to a snapshot slot and its current content-addressed mesh.
    pub(super) fn new(snapshot: &LowpolySnapshot, object_index: usize) -> Result<Self, Fault> {
        let object = snapshot.objects.get(object_index).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault("topology object disappeared"))?;
        let revision = object.mesh.as_ref().map(|mesh| mesh.child_id.as_str()).ok_or_else(|| LowpolyFaultKind::MeshMissing.fault(object.id.clone()))?;
        let state = object.mesh_state.as_ref().ok_or_else(|| LowpolyFaultKind::MeshMissing.fault(object.id.clone()))?;
        Ok(Self { object_index, object_id: object.id.clone(), cursor: semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyTopologySealCursor::new(revision, state) })
    }

    /// 🔥️ Advances only while the original command turn admits work.
    pub(super) fn step(&mut self, snapshot: &LowpolySnapshot, cx: &mut semio_framework_job::StepContext<'_>) -> Result<LowpolyTopologySealStep, Fault> {
        if cx.is_cancelled() { self.cursor.cancel(); return Ok(LowpolyTopologySealStep::Cancelled); }
        let Some(object) = snapshot.objects.get(self.object_index).filter(|object| object.id == self.object_id) else { self.cursor.cancel(); return Err(LowpolyFaultKind::GestureStale.fault("topology object changed")); };
        let Some(revision) = object.mesh.as_ref().map(|mesh| mesh.child_id.as_str()) else { self.cursor.cancel(); return Err(LowpolyFaultKind::GestureStale.fault("topology mesh disappeared")); };
        let Some(state) = object.mesh_state.as_ref() else { self.cursor.cancel(); return Err(LowpolyFaultKind::GestureStale.fault("topology state disappeared")); };
        self.cursor.advance(revision, state, 0).map_err(|reason| LowpolyFaultKind::GestureStale.fault(reason))?;
        if self.cursor.ready() { return Ok(LowpolyTopologySealStep::Ready); }
        if cx.should_yield() { return Ok(LowpolyTopologySealStep::Pending); }
        let fuel = cx.fuel_remaining().min(64) as usize;
        let spent = self.cursor.advance(revision, state, fuel).map_err(|reason| LowpolyFaultKind::GestureStale.fault(reason))?;
        cx.consume_fuel(spent as u64);
        Ok(if self.cursor.ready() { LowpolyTopologySealStep::Ready } else { LowpolyTopologySealStep::Pending })
    }

    /// 📊️ Reports paid work and total rows.
    pub(super) fn progress(&self) -> (usize, usize) { self.cursor.progress() }

    /// 📤️ Takes a finished revision-bound seal once.
    pub(super) fn take(&mut self) -> Option<semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyTopologySeal> { self.cursor.take() }
}

pub(super) struct LowpolyRetainedCommandWork {
    pub(super) tool_id: &'static str,
    pub(super) disposition: LowpolyCommandDisposition,
    pub(super) operation_id: u64,
    pub(super) generation: u64,
    pub(super) base_revision: [u8; 32],
    context_identity: u64,
    stage: u8,
    replay_target: Option<u8>,
    staged: Option<Box<dyn StagedWork>>,
    running: Option<RunningJob>,
    units: u64,
    replay_units: u64,
    complete: bool,
    closing: bool,
}

impl LowpolyRetainedCommandWork {
    pub(super) fn new(tool_id: &'static str, disposition: LowpolyCommandDisposition, operation_id: u64, generation: u64, base_revision: [u8; 32], context_identity: u64) -> Self {
        Self { tool_id, disposition, operation_id, generation, base_revision, context_identity, stage: 0, replay_target: None, staged: None, running: None, units: 0, replay_units: 0, complete: false, closing: false }
    }
}

impl LowpolyRetainedCommandWork {
    /// 📶️ A turn that published nothing: `Replay` while a restored work is catching up with its checkpoint, else `Progress`.
    fn turn(&mut self, stage: &'static str, preview: &'static [u8]) -> ArtifactCommandWorkStep<EditorApp<LowpolyPlayApp>> {
        if self.units < self.replay_units {
            return ArtifactCommandWorkStep::Replay { stage, preview };
        }
        self.replay_units = 0;
        ArtifactCommandWorkStep::Progress { stage, preview }
    }

    /// 🪜️ One turn of a staged command: prepare, then units of work while the turn's fuel and time last, then the one publication.
    fn staged_step(
        &mut self,
        command: &LowpolyCommand,
        doc: ArtifactView<'_, LowpolySnapshot>,
        cfg: ConfigView<'_, LowpolyConfig>,
        dispatch: LowpolyDispatch,
        opening: Option<LowpolyOpeningFill>,
        context: &ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>,
        operation: &AppOperationContext,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<ArtifactCommandWorkStep<EditorApp<LowpolyPlayApp>>, Fault> {
        let republishes = self.disposition == LowpolyCommandDisposition::ArtifactTransient;
        let mut scratch = if republishes { dispatch.scratch(context) } else { dispatch.bounded(context) };
        let Some(work) = self.staged.as_mut() else {
            self.staged = Some(match &opening {
                Some(fill) => staged::fill_at(&fill.object_id, fill.point, &doc, &cfg)?,
                None => lowpoly_staged_work(command, &doc, &cfg, &mut scratch)?,
            });
            self.running = Some(RunningJob::begin(self.operation_id, self.generation));
            return Ok(self.turn("lowpoly-command-prepare", b"{\"en\":\"Preparing Lowpoly command\",\"de\":\"Lowpoly-Befehl wird vorbereitet\"}"));
        };
        if work.pending().is_some() {
            while work.pending().is_some() && cx.fuel_remaining() > 0 && !cx.is_cancelled() && !cx.should_yield() {
                let spent = work.advance(cx.fuel_remaining())?;
                if spent == 0 {
                    break;
                }
                cx.consume_fuel(spent);
                self.units += spent;
            }
            let (stage, preview) = work.pending().unwrap_or(("lowpoly-command-write", LOWPOLY_WRITING_PREVIEW));
            return Ok(self.turn(stage, preview));
        }
        let work = self.staged.take().ok_or_else(|| LowpolyFaultKind::Internal.fault("lowpoly-staged-work-absent"))?;
        self.running = None;
        if let Some(fill) = opening {
            let step = lowpoly_paint_publish(&fill.window, fill.phase, work.leaf()?, None, doc.snapshot, context, operation)?;
            if let ArtifactCommandWorkStep::Complete(emit) | ArtifactCommandWorkStep::CompleteWithEphemeral { emit, .. } = &step {
                object::refuse_locked(cfg.snapshot, &emit.artifact_mutations)?;
            }
            self.complete = true;
            return Ok(step);
        }
        let emit = work.publish(&doc, &cfg, &mut scratch)?;
        object::refuse_locked(cfg.snapshot, &emit.artifact_mutations)?;
        self.complete = true;
        Ok(if republishes { lowpoly_complete_with_transient(emit, &scratch) } else { ArtifactCommandWorkStep::Complete(emit) })
    }
}

impl ArtifactCommandWork<EditorApp<LowpolyPlayApp>> for LowpolyRetainedCommandWork {
    fn work_demands(&self, _input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<LowpolyPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() })
    }
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn workspace_identity(&self) -> u64 {
        lowpoly_tool_identity(self.tool_id) ^ self.operation_id.rotate_left(17) ^ self.generation.rotate_left(31) ^ self.context_identity.rotate_left(43) ^ (u64::from(self.disposition as u8) << 56)
    }

    fn extent(&self, command: &LowpolyCommand, _snapshot: &LowpolySnapshot, _interaction: &protocol::InteractionState, _context: Option<&ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>>) -> Option<usize> {
        (lowpoly_command_disposition(command.command_id()).is_some()).then_some(2)
    }

    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<LowpolyPlayApp>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<LowpolyPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        let semio_plugin::retained_command::ArtifactCommandInputs { snapshot_owner: _, snapshot_read: _, command, snapshot, config, history, interaction, hover: _hover, context, operation } = *input;
        if self.complete {
            return Err(LowpolyFaultKind::Internal.fault("lowpoly-retained-work-repeated"));
        }
        if self.closing {
            return Err(LowpolyFaultKind::Internal.fault("lowpoly-retained-work-closing"));
        }
        let context = context.ok_or_else(|| LowpolyFaultKind::Internal.fault("lowpoly-retained-context-absent"))?;
        if operation.operation_id != self.operation_id || operation.generation != self.generation || operation.canonical_base_revision != self.base_revision {
            return Err(LowpolyFaultKind::GestureStale.fault("lowpoly-retained-operation-freshness-drift"));
        }
        if context.identity_digest() != self.context_identity {
            return Err(LowpolyFaultKind::GestureStale.fault("lowpoly-retained-context-freshness-drift"));
        }
        if !lowpoly_command_admitted(command, snapshot, config) {
            return Err(LowpolyFaultKind::DocumentTooLarge.fault("lowpoly-retained-command-capacity"));
        }
        if self.stage == 0 {
            self.stage = 1;
            if let Some(target) = self.replay_target {
                if self.stage == target {
                    self.replay_target = None;
                }
                return Ok(ArtifactCommandWorkStep::Replay { stage: "lowpoly-command-workspace-replay", preview: b"{\"en\":\"Restoring Lowpoly workspace\",\"de\":\"Lowpoly-Arbeitsbereich wird wiederhergestellt\"}" });
            }
            return Ok(ArtifactCommandWorkStep::Progress { stage: "lowpoly-command-scan", preview: b"{\"en\":\"Preparing Lowpoly command\",\"de\":\"Lowpoly-Befehl wird vorbereitet\"}" });
        }
        let opening = lowpoly_opening_fill(command, snapshot, config, context);
        if LOWPOLY_STAGED_TOOL_IDS.contains(&self.tool_id) || opening.is_some() {
            lowpoly_guard_target(command, snapshot, config, interaction)?;
            let doc = ArtifactView::with_operation(snapshot, history, operation.clone());
            let cfg = ConfigView { snapshot: config, window: None };
            return self.staged_step(command, doc, cfg, LowpolyDispatch::new(snapshot, config, interaction), opening, context, operation, cx);
        }
        lowpoly_guard_target(command, snapshot, config, interaction)?;
        let step = lowpoly_retained_reduce(command, snapshot, config, history, interaction, context, operation)?;
        if let ArtifactCommandWorkStep::Complete(emit) | ArtifactCommandWorkStep::CompleteWithEphemeral { emit, .. } = &step {
            object::refuse_locked(config, &emit.artifact_mutations)?;
        }
        self.complete = true;
        Ok(step)
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    fn checkpoint_byte(&self, index: usize) -> Option<u8> {
        match index {
            0..=3 => Some(b"LPC4"[index]),
            4 => Some(self.disposition as u8),
            5 => Some(u8::from(self.complete)),
            6 => Some(self.stage),
            7 => Some(0),
            8..=15 => Some(lowpoly_tool_identity(self.tool_id).to_le_bytes()[index - 8]),
            16..=23 => Some(self.operation_id.to_le_bytes()[index - 16]),
            24..=31 => Some(self.generation.to_le_bytes()[index - 24]),
            32..=63 => Some(self.base_revision[index - 32]),
            64..=71 => Some(self.context_identity.to_le_bytes()[index - 64]),
            72..=79 => Some(self.units.max(self.replay_units).to_le_bytes()[index - 72]),
            _ => None,
        }
    }

    fn restore(&mut self, checkpoint: &[u8]) -> Result<(), Fault> {
        if checkpoint.len() != 80 || &checkpoint[..4] != b"LPC4" || checkpoint[4] != self.disposition as u8 || checkpoint[5] > 1 || checkpoint[6] > 1 || checkpoint[7] != 0 {
            return Err(Fault::from("lowpoly-retained-checkpoint-invalid"));
        }
        let tool = u64::from_le_bytes(checkpoint[8..16].try_into().map_err(|_| Fault::from("lowpoly-retained-checkpoint-tool"))?);
        let operation_id = u64::from_le_bytes(checkpoint[16..24].try_into().map_err(|_| Fault::from("lowpoly-retained-checkpoint-operation"))?);
        let generation = u64::from_le_bytes(checkpoint[24..32].try_into().map_err(|_| Fault::from("lowpoly-retained-checkpoint-generation"))?);
        let context_identity = u64::from_le_bytes(checkpoint[64..72].try_into().map_err(|_| Fault::from("lowpoly-retained-checkpoint-context"))?);
        if tool != lowpoly_tool_identity(self.tool_id) || operation_id != self.operation_id || generation != self.generation || checkpoint[32..64] != self.base_revision || context_identity != self.context_identity {
            return Err(Fault::from("lowpoly-retained-checkpoint-identity-mismatch"));
        }
        self.staged = None;
        self.running = None;
        self.units = 0;
        self.replay_units = u64::from_le_bytes(checkpoint[72..80].try_into().map_err(|_| Fault::from("lowpoly-retained-checkpoint-units"))?);
        self.stage = 0;
        self.replay_target = (checkpoint[6] != 0).then_some(checkpoint[6]);
        self.complete = checkpoint[5] == 1;
        Ok(())
    }

    fn begin_close(&mut self) {
        self.staged = None;
        self.running = None;
        self.closing = true;
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        semio_framework_job::close_original_granted_step(cx,|_grant|{
            semio_framework_value::RetainedWorkOutcome::<_, semio_framework_value::ValueError> { result: Ok(if self.closing { InteractiveJobCloseStep::Complete { progress: Default::default() } } else { InteractiveJobCloseStep::Blocked }), work: 0 }
        })
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.closing.then_some(size_of::<Self>())
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing
    }
}

macro_rules! lowpoly_command_factory {
    ($factory:ident, $tools:ident, $contract:ident, $maximum:ident) => {
        pub(super) struct $factory { keys: Vec<ToolFactoryKey> }
        impl $factory {
            pub(super) fn new(controller_id: &str) -> Self { Self { keys: $tools.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() } }
        }
        impl ToolJobFactory for $factory {
            type Payload = ArtifactRetainedCommandPayload<EditorApp<LowpolyPlayApp>>;
            type Job = ArtifactRetainedCommandJob<EditorApp<LowpolyPlayApp>>;
            fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
            fn payload_schema_id(&self) -> &str { LOWPOLY_RETAINED_PAYLOAD_SCHEMA }
            fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
            fn execution_contract(&self) -> ToolExecutionContract { $contract() }
            semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: $maximum, checkpoint_resume: true);
        }
    };
}
lowpoly_command_factory!(LowpolyCommandJobFactory, LOWPOLY_MIGRATED_TOOL_IDS, lowpoly_contract, LOWPOLY_RETAINED_RAW_BYTES);
lowpoly_command_factory!(LowpolyImportJobFactory, LOWPOLY_IMPORT_TOOL_IDS, lowpoly_import_contract, LOWPOLY_IMPORT_RAW_BYTES);

impl ArtifactOwnedToolJobFactory for LowpolyImportJobFactory {
    type Owner = EditorApp<LowpolyPlayApp>;
    const TOOL_IDS: &'static [&'static str] = LOWPOLY_IMPORT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = LOWPOLY_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[
        semio_plugin::ArtifactToolPublicationContract { tool_id: "importMeshFile", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "importPaintTexture", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "importSnapshotJson", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "replaceSnapshotJson", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    ];
}

/// ⚖️ A tool without a publication contract stops the plugin at its start, so it stops the build here.
const _: () = {
    assert!(<LowpolyCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS.len() == LOWPOLY_MIGRATED_TOOL_IDS.len(), "every retained tool states its publication lanes");
    assert!(<LowpolyImportJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS.len() == LOWPOLY_IMPORT_TOOL_IDS.len(), "every import tool states its publication lanes");
};

impl ArtifactOwnedToolJobFactory for LowpolyCommandJobFactory {
    type Owner = EditorApp<LowpolyPlayApp>;
    const TOOL_IDS: &'static [&'static str] = LOWPOLY_MIGRATED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = LOWPOLY_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[
        semio_plugin::ArtifactToolPublicationContract { tool_id: "patchObject", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addPaintLayer", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "paintLayer", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "resizePaintTexture", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "exportPaintTexture", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "loadPaintTextureRequest", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "paintColor", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setActiveObject", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setActivePaintLayer", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setUtilityParam", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "engagementInput", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "toggleShowEdges", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "toggleSun", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setSunAzimuth", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setSunElevation", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setSunIntensity", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "startOperation", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "updateOperation", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "cancelOperation", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "repeatOperation", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "toggleSnapping", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "cameraView", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "frameCamera", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "confirmOperation", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::Transient], },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "adjustOperation", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "canvasEscape", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "worldPointerDown", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "worldPointerMove", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "worldPointerUp", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "worldPointerCancel", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "updatePrimitive", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "knife", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "knifePath", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "fillHoles", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "bridge", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "recalculateNormals", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "selectNone", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "selectInvert", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "selectGrow", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "selectShrink", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "selectLoop", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "selectRing", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "selectLinked", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "selectSimilar", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "toggleObjectHidden", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "toggleObjectLocked", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "isolateSelection", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "showAllObjects", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "groupObjects", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "ungroupObjects", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "renameGroup", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "selectGroup", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "moveObjectOrder", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "joinObjects", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "separateSelection", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setObjectOrigin", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "applyTransform", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setObjectTransform", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "alignObjects", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "distributeObjects", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "exportMesh", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "loadMeshRequest", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "deleteSelection", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract {
            tool_id: "duplicateObject",
            lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::Transient],
        },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "paintSample", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "extrude", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "inset", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "bevel", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "loopCut", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "subdivide", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "triangulate", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "mirror", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "decimate", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "flipFaces", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "merge", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "dissolve", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "snap", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "toggleSmooth", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "unwrapActive", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "markUvSeam", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "clearSeam", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "packUvIslands", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "averageUvScale", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "projectUv", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "seamByAngle", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "transformUv", lanes: &[semio_plugin::ArtifactToolPublicationLane::WindowConfig, semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "snapUv", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "alignUv", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "distributeUv", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "engagementSubmit", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Transient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "translateSelection", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "rotateSelection", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "scaleSelection", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract {
            tool_id: "paintStroke",
            lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::Transient],
        },
        semio_plugin::ArtifactToolPublicationContract {
            tool_id: "paintAt",
            lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::Transient],
        },
        semio_plugin::ArtifactToolPublicationContract {
            tool_id: "canvasPointerDown",
            lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::Transient],
        },
        semio_plugin::ArtifactToolPublicationContract {
            tool_id: "canvasPointerMove",
            lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::Transient],
        },
        semio_plugin::ArtifactToolPublicationContract {
            tool_id: "canvasPointerUp",
            lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::Transient],
        },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "paintFill", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "fillBucket", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract {
            tool_id: "addPrimitive",
            lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::Transient],
        },
    ];
}
//#endregion 🧵️RetainedCommands

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/🪜️staged/🦀️.rs"]
mod staged_tests;

