//! 🧲️ Lowpoly play app commands — the transform gumball: translate, rotate and scale the mesh-domain selection.
//!
//! 🛠️ Every gumball gesture runs through the lowpoly TOOL (`🖌️session`'s `lowpoly_tool` statechart under the
//! `🛠️tool-machine` runner). Both hosts accumulate a drag locally (`World3dHost`'s instance preview, the wgpu world
//! engine's gesture) and dispatch its NET pose delta once on release, so one gesture is one dispatch, one
//! `ToolTransaction`, one edit and one history row whose relative leaves (`move-`/`rotate-`/`scale-selection`, the
//! literal object, vertices, pivot and parameters) time travel edits. A cancelled drag dispatches nothing and leaves
//! zero trace (design `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §5,
//! §17.6).

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation};
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::session::lowpoly_tool_emit, editor::lowpoly::session::LowpolyScratch};
use semio_s_artifact_lowpoly_lowpoly_view::try_build_doc;
use semio_s_artifact_lowpoly_lowpoly_kit::gumball::world_origin_in;
pub use semio_s_artifact_lowpoly_lowpoly_kit::gumball::LowpolyPivot;
use semio_s_artifact_lowpoly_lowpoly_mut_objects::{move_object::MoveObject, rotate_object::RotateObject, scale_object::ScaleObject};
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_framework_3d::mesh::operations::Placement;
use semio_s_artifact_lowpoly_lowpoly_mut_geometry::{move_selection::MoveSelection, rotate_selection::RotateSelection, scale_selection::ScaleSelection};
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyObject, LowpolySnapshot};
use semio_framework_3d::mesh::{EdgeId, FaceId, VertexId};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

//#region 🎯️Selection
/// 🎯️ The motion one gumball dispatch states, before it is bound to the selection's objects and vertices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LowpolyGumballMotion {
    Translate([f32; 3]),
    Rotate { axis: [f32; 3], angle: f32 },
    Scale([f32; 3]),
}

type Matrix = [[f64; 3]; 3];

fn product(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|row| std::array::from_fn(|column| (0..3).map(|k| a[row][k] * b[k][column]).sum()))
}

fn apply(m: Matrix, v: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|row| (0..3).map(|k| m[row][k] * v[k]).sum())
}

fn axis_matrix(axis: [f64; 3], angle: f64) -> Matrix {
    let length = axis.iter().map(|c| c * c).sum::<f64>().sqrt();
    let [x, y, z] = axis.map(|c| c / length);
    let ((s, c), t) = (angle.sin_cos(), 1.0 - angle.cos());
    [[t * x * x + c, t * x * y - s * z, t * x * z + s * y], [t * x * y + s * z, t * y * y + c, t * y * z - s * x], [t * x * z - s * y, t * y * z + s * x, t * z * z + c]]
}

/// 🧭️ The object rotation (degrees, X then Y then Z) after turning it by `angle` radians about a document axis.
pub fn turned_rotation(rotation: [f32; 3], axis: [f32; 3], angle: f32) -> [f32; 3] {
    let single = |index: usize| {
        let mut unit = [0.0; 3];
        unit[index] = 1.0;
        axis_matrix(unit, f64::from(rotation[index]).to_radians())
    };
    let held = product(single(2), product(single(1), single(0)));
    let m = product(axis_matrix(axis.map(f64::from), f64::from(angle)), held);
    let y = (-m[2][0]).clamp(-1.0, 1.0).asin();
    let (x, z) = if m[2][0].abs() < 0.999_999 { (m[2][1].atan2(m[2][2]), m[1][0].atan2(m[0][0])) } else { ((-m[1][2]).atan2(m[1][1]), 0.0) };
    [x, y, z].map(|radians| radians.to_degrees() as f32)
}

/// 🧊️ The transform leaves of an object selection: each object's own position, rotation or scale changes, its mesh stays.
fn object_leaves(objects: &[&LowpolyObject], pivot_kind: LowpolyPivot, last: Option<[f64; 3]>, motion: LowpolyGumballMotion) -> Vec<LowpolyMutation> {
    let origins: Vec<[f64; 3]> = objects.iter().map(|object| object.transform.position.map(f64::from)).collect();
    let pivot = pivot_kind.of(&origins, origins.first().copied().unwrap_or_default(), last, [0.0; 3]);
    let narrow = |v: [f64; 3]| v.map(|c| c as f32);
    let mut leaves = Vec::new();
    for object in objects {
        let id = object.id.clone();
        let held = object.transform.position.map(f64::from);
        let around = |map: &dyn Fn([f64; 3]) -> [f64; 3]| {
            let turned = map(std::array::from_fn(|axis| held[axis] - pivot[axis]));
            narrow(std::array::from_fn(|axis| pivot[axis] + turned[axis]))
        };
        let (position, rest) = match motion {
            LowpolyGumballMotion::Translate(offset) => (narrow(std::array::from_fn(|axis| held[axis] + f64::from(offset[axis]))), None),
            LowpolyGumballMotion::Rotate { axis, angle } => {
                if angle == 0.0 || axis == [0.0; 3] {
                    continue;
                }
                let matrix = axis_matrix(axis.map(f64::from), f64::from(angle));
                let new_rotation = turned_rotation(object.transform.rotation, axis, angle);
                (around(&|v| apply(matrix, v)), Some(LowpolyMutation::RotateObject(RotateObject { id: id.clone(), new_rotation })))
            }
            LowpolyGumballMotion::Scale(factor) => {
                if factor == [1.0; 3] || factor.contains(&0.0) {
                    continue;
                }
                let new_scale = std::array::from_fn(|axis| object.transform.scale[axis] * factor[axis]);
                (around(&|v| std::array::from_fn(|axis| v[axis] * f64::from(factor[axis]))), Some(LowpolyMutation::ScaleObject(ScaleObject { id: id.clone(), new_scale })))
            }
        };
        leaves.extend(rest);
        if position != object.transform.position {
            leaves.push(LowpolyMutation::MoveObject(MoveObject { id, new_position: position }));
        }
    }
    leaves
}

/// 🧮️ The leaves one gumball dispatch yields on `projection`: a component selection (vertices, edges, faces of the active
/// object) moves its vertices; an object selection (the active one when none is named) changes the objects' transforms. The
/// leaves name what the selection resolves to NOW, literally, so they replay without the selection.
pub fn lowpoly_gumball_leaves(projection: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch, motion: LowpolyGumballMotion) -> Result<Vec<LowpolyMutation>, Fault> {
    let doc = try_build_doc(projection, config, ctx).map_err(|error| LowpolyFaultKind::MeshInvalid.fault(format!("lowpoly gumball: compute session refused: {error}")))?;
    let pivot_kind = LowpolyPivot::read(config);
    if !matches!(doc.selection().mode.as_str(), "vertex" | "edge" | "face") {
        let named: Vec<&LowpolyObject> = projection.objects.iter().filter(|object| ctx.selected_object_ids().contains(&object.id)).collect();
        let chosen: Vec<&LowpolyObject> = if named.is_empty() { projection.objects.iter().filter(|object| object.id == doc.active_object_id()).collect() } else { named };
        let objects: Vec<&LowpolyObject> = chosen.iter().copied().filter(|object| crate::object::unlocked(config, std::slice::from_ref(&object.id)).is_ok()).collect();
        if let Some(held) = chosen.first().filter(|_| objects.is_empty()) {
            crate::object::unlocked(config, std::slice::from_ref(&held.id))?;
        }
        let last = ctx.selected_object_ids().last().and_then(|id| projection.objects.iter().find(|object| &object.id == id)).map(|object| object.transform.position.map(f64::from));
        return Ok(object_leaves(&objects, pivot_kind, last, motion));
    }
    let vertex_ids: Vec<u32> = doc.selection_vertex_ids().map_err(|error| LowpolyFaultKind::SelectionStale.fault(format!("lowpoly gumball: {error}")))?.into_iter().map(|vertex| vertex.0).collect();
    if vertex_ids.is_empty() {
        return Err(LowpolyFaultKind::SelectionEmpty.fault("the gumball needs selected vertices"));
    }
    let object_id = doc.active_object_id().to_string();
    crate::object::unlocked(config, std::slice::from_ref(&object_id))?;
    let Some(mesh) = doc.object_index(&object_id).ok().and_then(|index| doc.mesh_at(index)) else { return Err(LowpolyFaultKind::MeshMissing.fault(object_id)) };
    let points: Vec<[f64; 3]> = vertex_ids.iter().filter_map(|&vertex| mesh.vertex_position(VertexId(vertex)).ok()).map(|position| position.0.map(f64::from)).collect();
    let last = doc.selection().ids.last().and_then(|id| {
        let vertices: Vec<VertexId> = match doc.selection().mode.as_str() {
            "vertex" => vec![VertexId(*id)],
            "edge" => mesh.edge_endpoints(EdgeId(*id)).ok().map(|(a, b)| vec![a, b])?,
            _ => mesh.face_vertex_ids(FaceId(*id)).ok()?,
        };
        let held: Vec<[f64; 3]> = vertices.iter().filter_map(|&vertex| mesh.vertex_position(vertex).ok()).map(|position| position.0.map(f64::from)).collect();
        (!held.is_empty()).then(|| LowpolyPivot::Median.of(&held, [0.0; 3], None, [0.0; 3]))
    });
    let transform = projection.objects.iter().find(|object| object.id == object_id).map(|object| object.transform.clone()).unwrap_or_default();
    let world = world_origin_in(&transform);
    let pivot = pivot_kind.of(&points, [0.0; 3], last, world).map(|value| value as f32);
    Ok(vec![match motion {
        LowpolyGumballMotion::Translate(offset) => LowpolyMutation::MoveSelection(MoveSelection { object_id, vertex_ids, offset: Placement { position: [0.0; 3], rotation: transform.rotation, scale: transform.scale }.invert(offset), topology: None }),
        LowpolyGumballMotion::Rotate { axis, angle } => {
            let axis = Placement { rotation: transform.rotation, ..Placement::default() }.invert(axis);
            let angle = if transform.scale.iter().filter(|factor| **factor < 0.0).count() % 2 == 1 { -angle } else { angle };
            LowpolyMutation::RotateSelection(RotateSelection { object_id, vertex_ids, pivot, axis, angle, topology: None })
        }
        LowpolyGumballMotion::Scale(factor) => LowpolyMutation::ScaleSelection(ScaleSelection { object_id, vertex_ids, pivot, factor, topology: None }),
    }])
}

/// 📤️ One gumball dispatch through the tool: its leaves as ONE committed transaction of `<appId>#<verb>`, or nothing.
fn gumball_emit(verb: &str, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &LowpolyScratch, motion: LowpolyGumballMotion) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
    lowpoly_tool_emit(verb, doc, lowpoly_gumball_leaves(doc.snapshot, cfg.snapshot, ctx, motion)?)
}
//#endregion 🎯️Selection

//#region 🔖️TranslateSelection
pub mod translate_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "translate-selection")]
    pub struct TranslateSelection {
        pub dx: f32,
        pub dy: f32,
        pub dz: f32,
    }

    pub fn handle(payload: &TranslateSelection, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        gumball_emit("translateSelection", doc, cfg, ctx, LowpolyGumballMotion::Translate([payload.dx, payload.dy, payload.dz]))
    }
}
//#endregion 🔖️TranslateSelection

//#region 🔖️RotateSelection
pub mod rotate_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "rotate-selection")]
    pub struct RotateSelection {
        pub ax: f32,
        pub ay: f32,
        pub az: f32,
        pub angle: f32,
    }

    pub fn handle(payload: &RotateSelection, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        gumball_emit("rotateSelection", doc, cfg, ctx, LowpolyGumballMotion::Rotate { axis: [payload.ax, payload.ay, payload.az], angle: payload.angle })
    }
}
//#endregion 🔖️RotateSelection

//#region 🔖️ScaleSelection
pub mod scale_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "scale-selection")]
    pub struct ScaleSelection {
        pub sx: f32,
        pub sy: f32,
        pub sz: f32,
    }

    pub fn handle(payload: &ScaleSelection, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        gumball_emit("scaleSelection", doc, cfg, ctx, LowpolyGumballMotion::Scale([payload.sx, payload.sy, payload.sz]))
    }
}
//#endregion 🔖️ScaleSelection

//#region 🧪️Tests
//#endregion 🧪️Tests
