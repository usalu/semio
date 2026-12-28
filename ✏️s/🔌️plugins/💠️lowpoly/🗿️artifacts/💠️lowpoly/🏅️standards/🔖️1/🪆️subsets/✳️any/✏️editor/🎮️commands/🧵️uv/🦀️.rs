//! 🧵️ Lowpoly play app commands of the texture channel: unwrap, pack, texel density, projections, seams, typed and dragged island
//! transforms, snapping, alignment and the pointer of the UV window. Every edit is one history step that changes only texture
//! coordinates and seam marks, so topology and paint stay.

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetUtilityParamsEdit};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::{lowpoly_fit_leaves, LowpolyScratch, LowpolyUvDrag};
use semio_s_artifact_lowpoly_lowpoly_view::{utility_param_bool, utility_param_f32, utility_params_value};
use semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_mut_geometry::splice_mesh::SpliceMesh;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::{LowpolyMeshDelta, LowpolyMeshState};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyObject, LowpolySelection, LowpolySnapshot};
use semio_s_artifact_lowpoly_lowpoly_model::paint_texture::LOWPOLY_UV_CANVAS_EXTENT;
use semio_framework_3d::mesh::operations::{self, MeshSelection};
use semio_framework_3d::mesh::{EdgeId, FaceId, HalfedgeMesh, MeshKernelError, MeshSurfaceJob, UvAlign, UvAxis, UvPackOptions, UvProjection, UvTransform, UvView, VertexId};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use std::collections::BTreeSet;
#[cfg(test)]
use serde::{Deserialize, Serialize};

//#region 🔖️Shared
type Edit = Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault>;

/// 📐️ How far from a vertex or edge a click still takes it, in texture units.
const PICK_DISTANCE: f32 = 4.0 / LOWPOLY_UV_CANVAS_EXTENT;

/// 🎚️ The utility params that hold the typed transform shown as a preview until it is applied.
pub const UV_PENDING_PARAMS: [&str; 5] = ["uvMoveU", "uvMoveV", "uvAngle", "uvScaleU", "uvScaleV"];

/// 🧵️ Whether a utility of the UV window edits texture coordinates with the pointer.
pub fn is_uv_utility(utility: &str) -> bool {
    matches!(utility, "uvSelect" | "uvLasso" | "uvMove" | "uvRotate" | "uvScale")
}

fn kernel(error: MeshKernelError) -> Fault {
    let kind = match &error {
        MeshKernelError::InvalidInput(cause) if cause == "unwrap-margin-too-large" => LowpolyFaultKind::UvMargin,
        MeshKernelError::InvalidInput(cause) if cause == "projection-behind-camera" => LowpolyFaultKind::UvBehindCamera,
        MeshKernelError::InvalidInput(cause) if cause == "distribute-needs-three" => LowpolyFaultKind::UvIslandsNeeded,
        MeshKernelError::InvalidInput(cause) if cause == "angle-out-of-range" => LowpolyFaultKind::NumberInvalid,
        MeshKernelError::EmptySelection => LowpolyFaultKind::SelectionEmpty,
        MeshKernelError::InvalidHandle => LowpolyFaultKind::SelectionStale,
        _ => LowpolyFaultKind::UvUnwrap,
    };
    kind.fault(format!("lowpoly uv: {error}"))
}

/// 📦️ The margin (texels of the paint texture) and rotation the config asks the packer for.
pub fn pack_options(config: &LowpolyConfig, side: usize) -> UvPackOptions {
    let params = utility_params_value(config);
    UvPackOptions { margin: utility_param_f32(&params, "uvMargin", 2.0).clamp(0.0, 64.0) / side as f32, rotate: utility_param_bool(&params, "uvRotate", true) }
}

/// 🏭️ The kinds of island work that take more than one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvWork {
    Unwrap,
    Pack,
    AverageScale,
}

/// ⏱️ The stepping form of island work: step the job under a budget, report its progress, cancel it, and install the finished mesh.
pub fn uv_job(work: UvWork, mesh: &HalfedgeMesh, config: &LowpolyConfig, side: usize) -> Result<MeshSurfaceJob, Fault> {
    let mesh = mesh.clone();
    match work {
        UvWork::Unwrap => mesh.unwrap_uv_job_with(pack_options(config, side)),
        UvWork::Pack => mesh.pack_uv_job(pack_options(config, side)),
        UvWork::AverageScale => mesh.average_uv_scale_job(),
    }
    .map_err(kernel)
}

/// 🔧️ Runs one texture-channel change on the target object and the current selection as one history step of sparse splices.
fn rechart(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch, run: impl FnOnce(&HalfedgeMesh, &MeshSelection) -> Result<HalfedgeMesh, Fault>) -> Edit {
    let object = crate::mesh_edit::target_object(doc.snapshot, cfg.snapshot, ctx)?;
    let mesh = cached_mesh(object)?;
    let next = run(&mesh.halfedge, &crate::mesh_edit::component_selection(ctx.current_selection()))?;
    let leaf = leaf_to(object, next)?.ok_or_else(|| LowpolyFaultKind::NothingChanged.fault("the texture channel is already like that"))?;
    Ok(Emit::mutations(lowpoly_fit_leaves(doc.snapshot, vec![leaf])))
}

fn run_work(work: UvWork, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
    let side = crate::mesh_edit::target_object(doc.snapshot, cfg.snapshot, ctx)?.texture_side();
    rechart(doc, cfg, ctx, |mesh, _| uv_job(work, mesh, cfg.snapshot, side)?.finish_with_progress().map_err(kernel))
}

fn written(mesh: &HalfedgeMesh, rows: Result<Vec<(u32, [f32; 2])>, MeshKernelError>) -> Result<HalfedgeMesh, Fault> {
    let mut next = mesh.clone();
    next.set_corner_uvs(&rows.map_err(kernel)?).map_err(kernel)?;
    Ok(next)
}

/// 🎯️ The corners a selection moves, and the same corners grouped by island: whole islands the selection touches, or with
/// `islands` off only the selected elements as one group.
pub fn selected_corners(mesh: &HalfedgeMesh, selection: &MeshSelection, islands: bool) -> Result<(Vec<u32>, Vec<Vec<u32>>), Fault> {
    let refused = |fault: operations::MeshFault| LowpolyFaultKind::of_mesh(fault).fault(fault.code());
    let (faces, vertices): (BTreeSet<u32>, BTreeSet<u32>) = match selection {
        MeshSelection::All => ((0..mesh.face_count() as u32).collect(), BTreeSet::new()),
        MeshSelection::Faces(_) => (operations::selected_faces(mesh, selection).map_err(refused)?.into_iter().collect(), BTreeSet::new()),
        _ => (BTreeSet::new(), operations::selected_vertices(mesh, selection).map_err(refused)?.into_iter().collect()),
    };
    if !islands {
        let corners = mesh.uv_corners_of(&faces, &vertices);
        if corners.is_empty() {
            return Err(LowpolyFaultKind::SelectionEmpty.fault("no texture corner is selected"));
        }
        return Ok((corners.clone(), vec![corners]));
    }
    let mut groups = Vec::new();
    for island in mesh.uv_islands().map_err(kernel)? {
        let touched = island.iter().any(|face| faces.contains(&face.0) || mesh.face_vertex_ids(*face).is_ok_and(|held| held.iter().any(|vertex| vertices.contains(&vertex.0))));
        if touched {
            let mut group = Vec::new();
            for face in island {
                group.extend(mesh.face_halfedge_ids(face).map_err(kernel)?);
            }
            groups.push(group);
        }
    }
    if groups.is_empty() {
        return Err(LowpolyFaultKind::SelectionEmpty.fault("no island is selected"));
    }
    Ok((groups.concat(), groups))
}

fn islands_scope(config: &LowpolyConfig) -> bool {
    utility_params_value(config).get("uvScope").and_then(serde_json::Value::as_str).unwrap_or("island") != "selection"
}
//#endregion 🔖️Shared

//#region 🔖️UnwrapActive
pub mod unwrap_active {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "unwrap-active")]
    pub struct UnwrapActive {}

    pub fn handle(_payload: &UnwrapActive, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        run_work(UvWork::Unwrap, doc, cfg, ctx)
    }

    /// 📤️ Installs a mesh the stepped island work finished as the command's one edit.
    pub fn publish(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch, mesh: HalfedgeMesh) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        rechart(doc, cfg, ctx, |_, _| Ok(mesh))
    }
}
//#endregion 🔖️UnwrapActive

//#region 🔖️PackUvIslands
pub mod pack_uv_islands {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "pack-uv-islands")]
    pub struct PackUvIslands {}

    pub fn handle(_payload: &PackUvIslands, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        run_work(UvWork::Pack, doc, cfg, ctx)
    }
}
//#endregion 🔖️PackUvIslands

//#region 🔖️AverageUvScale
pub mod average_uv_scale {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "average-uv-scale")]
    pub struct AverageUvScale {}

    pub fn handle(_payload: &AverageUvScale, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        run_work(UvWork::AverageScale, doc, cfg, ctx)
    }
}
//#endregion 🔖️AverageUvScale

//#region 🔖️ProjectUv
pub mod project_uv {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "project-uv")]
    pub struct ProjectUv {
        pub kind: Option<String>,
    }

    /// 📽️ The projection a kind names: `x`/`y`/`z` (planar along an axis), `view` (planar along the camera), `camera` (the camera's
    /// perspective), `box`, `cylinderX`/`cylinderY`/`cylinder`.
    pub fn projection(kind: &str, config: &LowpolyConfig) -> Result<UvProjection, Fault> {
        let narrow = |value: [f64; 3]| value.map(|component| component as f32);
        let camera = || UvView::camera(narrow(config.world_camera_position), narrow(config.world_camera_target), [0.0, 0.0, 1.0], config.world_camera_fov as f32).ok_or_else(|| LowpolyFaultKind::UvBehindCamera.fault("the camera has no view direction"));
        Ok(match kind {
            "x" => UvProjection::Planar(UvView::along(UvAxis::X)),
            "y" => UvProjection::Planar(UvView::along(UvAxis::Y)),
            "z" => UvProjection::Planar(UvView::along(UvAxis::Z)),
            "view" => UvProjection::Planar(UvView { fov: None, ..camera()? }),
            "camera" => UvProjection::Planar(camera()?),
            "box" => UvProjection::Box,
            "cylinderX" => UvProjection::Cylinder(UvAxis::X),
            "cylinderY" => UvProjection::Cylinder(UvAxis::Y),
            "cylinder" => UvProjection::Cylinder(UvAxis::Z),
            other => return Err(LowpolyFaultKind::OperationRefused.fault(format!("unknown projection {other:?}"))),
        })
    }

    pub fn handle(payload: &ProjectUv, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let projection = projection(payload.kind.as_deref().unwrap_or("box"), cfg.snapshot)?;
        let everything = ctx.current_selection().ids.is_empty();
        rechart(doc, cfg, ctx, |mesh, selection| {
            let faces: Vec<FaceId> = if everything { (0..mesh.face_count() as u32).map(FaceId).collect() } else { operations::selected_faces(mesh, selection).map_err(|fault| LowpolyFaultKind::of_mesh(fault).fault(fault.code()))?.into_iter().map(FaceId).collect() };
            written(mesh, mesh.project_uv(&faces, &projection))
        })
    }
}
//#endregion 🔖️ProjectUv

//#region 🔖️MarkUvSeam
pub mod mark_uv_seam {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "mark-uv-seam")]
    pub struct MarkUvSeam {
        pub seam: Option<bool>,
    }

    pub fn handle(payload: &MarkUvSeam, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let seam = payload.seam.unwrap_or(true);
        rechart(doc, cfg, ctx, |mesh, selection| operations::mark_seam(mesh, selection, seam).map(|edit| edit.mesh).map_err(|fault| LowpolyFaultKind::of_mesh(fault).fault(fault.code())))
    }
}
//#endregion 🔖️MarkUvSeam

//#region 🔖️ClearSeam
pub mod clear_seam {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "clear-seam")]
    pub struct ClearSeam {}

    pub fn handle(_payload: &ClearSeam, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        mark_uv_seam::handle(&mark_uv_seam::MarkUvSeam { seam: Some(false) }, doc, cfg, ctx)
    }
}
//#endregion 🔖️ClearSeam

//#region 🔖️SeamByAngle
pub mod seam_by_angle {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "seam-by-angle")]
    pub struct SeamByAngle {
        pub angle: Option<f32>,
    }

    pub fn handle(payload: &SeamByAngle, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let angle = payload.angle.unwrap_or_else(|| utility_param_f32(&utility_params_value(cfg.snapshot), "uvSeamAngle", 60.0));
        rechart(doc, cfg, ctx, |mesh, _| {
            let mut next = mesh.clone();
            next.mark_uv_seam(&mesh.seam_edges_by_angle(angle).map_err(kernel)?, true);
            Ok(next)
        })
    }
}
//#endregion 🔖️SeamByAngle

//#region 🔖️TransformUv
pub mod transform_uv {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "transform-uv")]
    pub struct TransformUv {
        pub translate_u: Option<f32>,
        pub translate_v: Option<f32>,
        pub angle: Option<f32>,
        pub scale_u: Option<f32>,
        pub scale_v: Option<f32>,
        pub mirror: Option<String>,
    }

    /// 🧮️ The typed values as a transform about `pivot`: moves in texture units, the angle in degrees, `mirror` flips `u` or `v`.
    pub fn typed(payload: &TransformUv, pivot: [f32; 2]) -> Result<UvTransform, Fault> {
        let mirror = payload.mirror.as_deref();
        let flip = |axis: &str| if mirror == Some(axis) { -1.0 } else { 1.0 };
        let transform = UvTransform {
            pivot,
            translate: [payload.translate_u.unwrap_or(0.0), payload.translate_v.unwrap_or(0.0)],
            angle: payload.angle.unwrap_or(0.0).to_radians(),
            scale: [payload.scale_u.unwrap_or(1.0) * flip("u"), payload.scale_v.unwrap_or(1.0) * flip("v")],
        };
        let values = [transform.translate[0], transform.translate[1], transform.angle, transform.scale[0], transform.scale[1]];
        if values.iter().any(|value| !value.is_finite()) || transform.scale.contains(&0.0) {
            return Err(LowpolyFaultKind::NumberInvalid.fault("uv transform values"));
        }
        Ok(transform)
    }

    /// 👁️ The typed transform held in the utility params, `None` while they are all at rest.
    pub fn pending(config: &LowpolyConfig) -> Option<TransformUv> {
        let params = utility_params_value(config);
        let value = |key: &str| params.get(key).and_then(serde_json::Value::as_f64).map(|value| value as f32);
        let [translate_u, translate_v, angle, scale_u, scale_v] = UV_PENDING_PARAMS.map(value);
        let moved = [translate_u, translate_v, angle].into_iter().flatten().any(|value| value != 0.0) || [scale_u, scale_v].into_iter().flatten().any(|value| value != 1.0);
        moved.then_some(TransformUv { translate_u, translate_v, angle, scale_u, scale_v, mirror: None })
    }

    /// 👁️ `mesh` with the transform applied to the selection, the same call for the preview and the confirmed edit.
    pub fn transformed(mesh: &HalfedgeMesh, selection: &MeshSelection, config: &LowpolyConfig, payload: &TransformUv) -> Result<HalfedgeMesh, Fault> {
        let (corners, _) = selected_corners(mesh, selection, islands_scope(config))?;
        let transform = typed(payload, mesh.uv_centre(&corners).map_err(kernel)?)?;
        written(mesh, mesh.transform_uv_corners(&corners, &transform))
    }

    pub fn handle(payload: &TransformUv, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let typed = payload.translate_u.is_some() || payload.translate_v.is_some() || payload.angle.is_some() || payload.scale_u.is_some() || payload.scale_v.is_some() || payload.mirror.is_some();
        let values = if typed { payload.clone() } else { pending(cfg.snapshot).ok_or_else(|| LowpolyFaultKind::NothingChanged.fault("no transform value is set"))? };
        let mut emit = rechart(doc, cfg, ctx, |mesh, selection| transformed(mesh, selection, cfg.snapshot, &values))?;
        if !typed {
            let mut params = utility_params_value(cfg.snapshot);
            if let Some(object) = params.as_object_mut() {
                for key in UV_PENDING_PARAMS {
                    object.remove(key);
                }
            }
            emit.config_mutations.push(LowpolyConfigMutation::SetUtilityParams(SetUtilityParamsEdit { json: params.to_string() }));
        }
        Ok(emit)
    }
}
//#endregion 🔖️TransformUv

//#region 🔖️SnapUv
pub mod snap_uv {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "snap-uv")]
    pub struct SnapUv {}

    pub fn handle(_payload: &SnapUv, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let side = crate::mesh_edit::target_object(doc.snapshot, cfg.snapshot, ctx)?.texture_side() as u32;
        rechart(doc, cfg, ctx, |mesh, selection| {
            let (corners, _) = selected_corners(mesh, selection, false)?;
            written(mesh, mesh.snap_uv_corners(&corners, side))
        })
    }
}
//#endregion 🔖️SnapUv

//#region 🔖️AlignUv
pub mod align_uv {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "align-uv")]
    pub struct AlignUv {
        pub edge: Option<String>,
    }

    pub fn handle(payload: &AlignUv, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let align = match payload.edge.as_deref().unwrap_or("left") {
            "left" => UvAlign::Left,
            "right" => UvAlign::Right,
            "bottom" => UvAlign::Bottom,
            "top" => UvAlign::Top,
            "centerU" => UvAlign::CenterU,
            "centerV" => UvAlign::CenterV,
            other => return Err(LowpolyFaultKind::OperationRefused.fault(format!("unknown alignment {other:?}"))),
        };
        rechart(doc, cfg, ctx, |mesh, selection| {
            let (_, groups) = selected_corners(mesh, selection, true)?;
            written(mesh, mesh.align_uv_groups(&groups, align))
        })
    }
}
//#endregion 🔖️AlignUv

//#region 🔖️DistributeUv
pub mod distribute_uv {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "distribute-uv")]
    pub struct DistributeUv {
        pub axis: Option<String>,
    }

    pub fn handle(payload: &DistributeUv, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let horizontal = payload.axis.as_deref() != Some("v");
        rechart(doc, cfg, ctx, |mesh, selection| {
            let (_, groups) = selected_corners(mesh, selection, true)?;
            written(mesh, mesh.distribute_uv_groups(&groups, horizontal))
        })
    }
}
//#endregion 🔖️DistributeUv

//#region 🖱️Pointer
/// 🖱️ One pointer sample of the UV window, its position in canvas world units (texels, `v` down, centred).
#[derive(Clone, Debug, Default)]
pub struct UvPointer {
    pub window: String,
    pub utility: String,
    pub down: bool,
    pub up: bool,
    pub cancelled: bool,
    pub shift: bool,
    pub ctrl: bool,
    pub points: Vec<[f32; 2]>,
}

/// 📤️ What a pointer sample amounts to: the edit or selection to publish and, when it changed, the window's next drag.
pub struct UvOutcome {
    pub emit: Emit<LowpolyMutation, LowpolyConfigMutation>,
    pub drag: Option<Option<LowpolyUvDrag>>,
}

impl UvOutcome {
    fn rest() -> Self {
        Self { emit: Emit::default(), drag: None }
    }
}

/// 🔁️ Canvas world units to texture coordinates.
pub fn texture_point(world: [f32; 2]) -> [f32; 2] {
    let size = LOWPOLY_UV_CANVAS_EXTENT;
    [world[0] / size + 0.5, 0.5 - world[1] / size]
}

/// 🫳️ The transform a drag from `grab` to `point` means for the utility.
pub fn dragged(utility: &str, pivot: [f32; 2], grab: [f32; 2], point: [f32; 2], snap: Option<usize>, uniform: bool) -> UvTransform {
    let rest = UvTransform { pivot, ..Default::default() };
    let from = [grab[0] - pivot[0], grab[1] - pivot[1]];
    let to = [point[0] - pivot[0], point[1] - pivot[1]];
    match utility {
        "uvRotate" => UvTransform { angle: to[1].atan2(to[0]) - from[1].atan2(from[0]), ..rest },
        "uvScale" => {
            let length = from[0].hypot(from[1]);
            let factor = |axis: usize| if uniform || from[axis].abs() < 1e-4 { if length < 1e-4 { 1.0 } else { to[0].hypot(to[1]) / length } } else { to[axis] / from[axis] };
            let scale = [factor(0), factor(1)].map(|value: f32| if value.abs() < 1e-3 { 1e-3 } else { value });
            UvTransform { scale, ..rest }
        }
        _ => {
            let translate = [point[0] - grab[0], point[1] - grab[1]].map(|value| snap.map_or(value, |side| (value * side as f32).round() / side as f32));
            UvTransform { translate, ..rest }
        }
    }
}

fn inside(polygon: &[[f32; 2]], point: [f32; 2]) -> bool {
    let mut held = false;
    for index in 0..polygon.len() {
        let (a, b) = (polygon[index], polygon[(index + polygon.len() - 1) % polygon.len()]);
        if (a[1] > point[1]) != (b[1] > point[1]) && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0] {
            held = !held;
        }
    }
    held
}

fn distance_to_segment(point: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let length = along[0] * along[0] + along[1] * along[1];
    let t = if length <= 0.0 { 0.0 } else { (((point[0] - a[0]) * along[0] + (point[1] - a[1]) * along[1]) / length).clamp(0.0, 1.0) };
    (point[0] - a[0] - t * along[0]).hypot(point[1] - a[1] - t * along[1])
}

/// 🗺️ The texture outline of every face, corner by corner with its vertex.
fn outlines(mesh: &HalfedgeMesh) -> Result<Vec<Vec<(u32, [f32; 2])>>, Fault> {
    (0..mesh.face_count() as u32)
        .map(|face| mesh.face_halfedge_ids(FaceId(face)).map_err(kernel)?.into_iter().map(|corner| Ok((mesh.halfedges[corner as usize].vertex, mesh.corner_uv(EdgeId(corner)).map_err(kernel)?))).collect())
        .collect()
}

/// 🎯️ The elements of `granularity` inside the dragged `region`, or with one point the element nearest under it. `islands`
/// answers the faces of every island that holds a hit.
pub fn elements_at(mesh: &HalfedgeMesh, granularity: &str, region: &[[f32; 2]], islands: bool) -> Result<BTreeSet<u32>, Fault> {
    let faces = outlines(mesh)?;
    let click = region.len() < 2 || region.iter().all(|point| (point[0] - region[0][0]).abs() < PICK_DISTANCE && (point[1] - region[0][1]).abs() < PICK_DISTANCE);
    let polygon: Vec<[f32; 2]> = match region {
        [first, last] => vec![*first, [last[0], first[1]], *last, [first[0], last[1]]],
        _ => region.to_vec(),
    };
    let point = region.first().copied().unwrap_or_default();
    let granularity = if islands { "face" } else { granularity };
    let mut hits: BTreeSet<u32> = BTreeSet::new();
    match granularity {
        "vertex" => {
            if click {
                let nearest = faces.iter().flatten().map(|(vertex, uv)| ((uv[0] - point[0]).hypot(uv[1] - point[1]), *vertex)).min_by(|a, b| a.0.total_cmp(&b.0));
                hits.extend(nearest.filter(|(distance, _)| *distance <= PICK_DISTANCE).map(|(_, vertex)| vertex));
            } else {
                hits.extend(faces.iter().flatten().filter(|(_, uv)| inside(&polygon, *uv)).map(|(vertex, _)| *vertex));
            }
        }
        "edge" => {
            let mut nearest: Option<(f32, u32)> = None;
            for edge in mesh.edge_ids() {
                let held = &mesh.halfedges[edge.0 as usize];
                for side in std::iter::once(edge.0).chain(held.twin) {
                    let corner = &mesh.halfedges[side as usize];
                    if corner.face.is_none() {
                        continue;
                    }
                    let (a, b) = (mesh.corner_uv(EdgeId(side)).map_err(kernel)?, mesh.corner_uv(EdgeId(corner.next)).map_err(kernel)?);
                    let distance = distance_to_segment(point, a, b);
                    if click && distance <= PICK_DISTANCE && nearest.is_none_or(|(best, _)| distance < best) {
                        nearest = Some((distance, edge.0));
                    }
                    if !click && inside(&polygon, a) && inside(&polygon, b) {
                        hits.insert(edge.0);
                    }
                }
            }
            hits.extend(nearest.map(|(_, edge)| edge));
        }
        _ => {
            for (face, outline) in faces.iter().enumerate() {
                let shape: Vec<[f32; 2]> = outline.iter().map(|(_, uv)| *uv).collect();
                let held = if click { inside(&shape, point) } else { !shape.is_empty() && shape.iter().all(|uv| inside(&polygon, *uv)) };
                if held {
                    hits.insert(face as u32);
                }
            }
        }
    }
    if islands {
        for island in mesh.uv_islands().map_err(kernel)? {
            if island.iter().any(|face| hits.contains(&face.0)) {
                hits.extend(island.iter().map(|face| face.0));
            }
        }
    }
    Ok(hits)
}

fn selection_of(granularity: &str, ids: BTreeSet<u32>) -> MeshSelection {
    match granularity {
        "vertex" => MeshSelection::Vertices(ids.into_iter().map(VertexId).collect()),
        "edge" => MeshSelection::Edges(ids.into_iter().map(EdgeId).collect()),
        _ => MeshSelection::Faces(ids.into_iter().map(FaceId).collect()),
    }
}

/// 🧲️ One sparse leaf from the object's mesh to `next`, `None` when nothing changed.
fn leaf_to(object: &LowpolyObject, next: HalfedgeMesh) -> Result<Option<LowpolyMutation>, Fault> {
    let before = object.mesh_state.as_ref().ok_or_else(|| LowpolyFaultKind::MeshMissing.fault("the object has no managed mesh"))?;
    let delta = LowpolyMeshDelta::between(before, &LowpolyMeshState::from_mesh(next));
    Ok((!delta.is_empty()).then(|| LowpolyMutation::SpliceMesh(SpliceMesh { object_id: object.id.clone(), delta, base: None })))
}

/// 🖱️ Advances the window's UV gesture by one pointer sample against the committed document: a box or lasso ends in a
/// selection shared with the model view, a move, rotate or scale previews on every sample and ends in one history step.
pub fn pointer(event: &UvPointer, object: &LowpolyObject, config: &LowpolyConfig, selection: &LowpolySelection, granularity: &str, drag: Option<&LowpolyUvDrag>) -> Result<UvOutcome, Fault> {
    if event.cancelled {
        return Ok(UvOutcome { emit: Emit::default(), drag: Some(None) });
    }
    let selecting = matches!(event.utility.as_str(), "uvSelect" | "uvLasso");
    let params = utility_params_value(config);
    let whole = utility_param_bool(&params, "uvSelectIsland", false);
    let granularity = match granularity {
        "vertex" | "edge" if !whole => granularity,
        _ => "face",
    };
    let sampled: Vec<[f32; 2]> = event.points.iter().map(|point| texture_point(*point)).collect();
    if event.down {
        let Some(&start) = sampled.first() else { return Ok(UvOutcome::rest()) };
        let mut outcome = UvOutcome::rest();
        let mut corners = Vec::new();
        if !selecting {
            let mesh = cached_mesh(object)?;
            let mesh = &mesh.halfedge;
            let mut chosen = crate::mesh_edit::component_selection(selection);
            let held = !selection.ids.is_empty() && elements_at(mesh, &selection.mode, &[start], false)?.iter().any(|id| selection.ids.contains(id));
            if !held {
                let picked = elements_at(mesh, granularity, &[start], whole)?;
                if !picked.is_empty() {
                    chosen = selection_of(granularity, picked);
                    outcome.emit.effects.push(crate::mesh_edit::select_elements(&object.id, &chosen));
                } else if selection.ids.is_empty() {
                    return Ok(UvOutcome::rest());
                }
            }
            corners = selected_corners(mesh, &chosen, islands_scope(config))?.0;
        }
        outcome.drag = Some(Some(LowpolyUvDrag { window: event.window.clone(), object_id: object.id.clone(), mode: event.utility.clone(), path: vec![start], corners, leaf: None }));
        return Ok(outcome);
    }
    let Some(drag) = drag.filter(|drag| drag.object_id == object.id) else { return Ok(UvOutcome::rest()) };
    let mut next = drag.clone();
    if matches!(drag.mode.as_str(), "uvSelect") {
        next.path.truncate(1);
        next.path.extend(sampled.last().or(drag.path.get(1)).copied());
    } else {
        next.path.extend(sampled.iter().copied());
    }
    if matches!(drag.mode.as_str(), "uvSelect" | "uvLasso") {
        if !event.up {
            return Ok(UvOutcome { emit: Emit::default(), drag: Some(Some(next)) });
        }
        let mesh = cached_mesh(object)?;
        let mut hits = elements_at(&mesh.halfedge, granularity, &next.path, whole)?;
        if (event.shift || event.ctrl) && selection.mode == granularity {
            let held: BTreeSet<u32> = selection.ids.iter().copied().collect();
            hits = if event.ctrl { held.difference(&hits).copied().collect() } else { held.union(&hits).copied().collect() };
        }
        let effect = crate::mesh_edit::select_elements(&object.id, &selection_of(granularity, hits));
        return Ok(UvOutcome { emit: Emit { effects: vec![effect], ..Default::default() }, drag: Some(None) });
    }
    if let (Some(&grab), Some(&at)) = (next.path.first(), next.path.last()) {
        let mesh = cached_mesh(object)?;
        let pivot = mesh.halfedge.uv_centre(&next.corners).map_err(kernel)?;
        let transform = dragged(&next.mode, pivot, grab, at, utility_param_bool(&params, "uvPixelSnap", false).then(|| object.texture_side()), !utility_param_bool(&params, "uvScaleAxes", false));
        let moved = written(&mesh.halfedge, mesh.halfedge.transform_uv_corners(&next.corners, &transform))?;
        next.path = vec![grab, at];
        next.leaf = leaf_to(object, moved)?.map(|leaf| semio_framework_value::ToValue::to_value(&leaf));
    }
    if !event.up {
        return Ok(UvOutcome { emit: Emit::default(), drag: Some(Some(next)) });
    }
    let leaf: Option<LowpolyMutation> = next.leaf.map(semio_framework_value::FromValue::from_value).transpose().map_err(|_| LowpolyFaultKind::GestureRefused.fault("the uv drag leaf does not decode"))?;
    Ok(UvOutcome { emit: Emit::mutations(leaf.map_or_else(Vec::new, |leaf| lowpoly_fit_leaves(&LowpolySnapshot { schema: String::new(), objects: vec![object.clone()], groups: Vec::new() }, vec![leaf]))), drag: Some(None) })
}
//#endregion 🖱️Pointer

//#region 🪡️SeamLines
type Seams = std::rc::Rc<Vec<serde_json::Value>>;

thread_local! {
    static SEAMS: std::cell::RefCell<std::collections::HashMap<String, ([u32; 9], Seams)>> = Default::default();
}

/// 🪡️ The seams of every object as line segments in view space for the model view. An object's segments are kept per mesh
/// revision and placement, so a pointer or camera move walks no unchanged mesh.
pub fn seam_lines(snapshot: &LowpolySnapshot) -> Vec<serde_json::Value> {
    snapshot.objects.iter().flat_map(|object| object_seams(object).map(|seams| seams.to_vec()).unwrap_or_default()).collect()
}

/// 🪡️ One object's [`seam_lines`]; `None` without a mesh.
pub fn object_seams(object: &semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyObject) -> Option<Seams> {
    let revision = object.mesh.as_ref().map(|mesh| mesh.child_id.clone())?;
    let transform = &object.transform;
    let placed: [u32; 9] = std::array::from_fn(|slot| [transform.position, transform.rotation, transform.scale][slot / 3][slot % 3].to_bits());
    let key = format!("{}/{revision}", object.id);
    if let Some(seams) = SEAMS.with(|held| held.borrow().get(&key).filter(|held| held.0 == placed).map(|held| std::rc::Rc::clone(&held.1))) {
        return Some(seams);
    }
    let mut segments = Vec::new();
    {
        let mesh = cached_mesh(object).ok()?;
        let mesh = &mesh.halfedge;
        let transform = &object.transform;
        let [x, y, z, w] = semio_s_artifact_lowpoly_lowpoly_model::axes::euler_degrees_to_quaternion(transform.rotation);
        let world = |vertex: VertexId| -> Option<[f64; 3]> {
            let position = mesh.vertex_position(vertex).ok()?;
            let v: [f64; 3] = std::array::from_fn(|axis| f64::from(position.0[axis] * transform.scale[axis]));
            let t = [2.0 * (y * v[2] - z * v[1]), 2.0 * (z * v[0] - x * v[2]), 2.0 * (x * v[1] - y * v[0])];
            let turned = [v[0] + w * t[0] + (y * t[2] - z * t[1]), v[1] + w * t[1] + (z * t[0] - x * t[2]), v[2] + w * t[2] + (x * t[1] - y * t[0])];
            Some(semio_s_artifact_lowpoly_lowpoly_model::axes::to_view(std::array::from_fn(|axis| turned[axis] + f64::from(transform.position[axis]))))
        };
        for edge in mesh.edge_ids() {
            if !mesh.is_uv_seam(edge) {
                continue;
            }
            let Ok((from, to)) = mesh.edge_endpoints(edge) else { continue };
            let (Some(from), Some(to)) = (world(from), world(to)) else { continue };
            segments.push(serde_json::json!({ "kind": "segment", "role": "preview", "from": from, "to": to }));
        }
    }
    let seams = std::rc::Rc::new(segments);
    SEAMS.with(|held| {
        let mut held = held.borrow_mut();
        if held.len() >= semio_s_artifact_lowpoly_lowpoly_engine::LOWPOLY_CACHE_MESHES {
            held.clear();
        }
        held.insert(key, (placed, std::rc::Rc::clone(&seams)));
    });
    Some(seams)
}
//#endregion 🪡️SeamLines

//#region 🧪️Tests
//#endregion 🧪️Tests
