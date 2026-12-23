//! 🏁️ The commit side of the CAD interaction engine: the scene a commit reads, every commit family and the outcome it
//! answers, one action at a time through [`perform`]. The interaction crate drives it and re-exports what clients use.

use semio_framework_3d_brep_engine::{Brep, BrepKernel, CurvePiece};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::{CadObject, CadObjectName, CadPrimitiveSlot};
use std::collections::HashMap;

#[path = "../🧵️wires/🦀️.rs"]
pub mod wires;
#[path = "../🧲️scene/🦀️.rs"]
pub mod scene;
#[path = "../🎯️operands/🦀️.rs"]
pub mod operands;
#[path = "../🧱️results/🦀️.rs"]
pub mod results;
#[path = "../〰️curves/🦀️.rs"]
pub mod curves;
#[path = "../🔀️solids/🦀️.rs"]
pub mod solids;
#[path = "../🌀️surfaces/🦀️.rs"]
pub mod surfaces;
#[path = "../📏️measures/🦀️.rs"]
pub mod measures;
#[path = "../🏗️construct/🦀️.rs"]
pub mod construct;
#[path = "../📐️quantities/🦀️.rs"]
pub mod quantities;
#[path = "../🚫️refusal/🦀️.rs"]
pub mod refusal;
#[path = "../🔄️transforms/🦀️.rs"]
pub mod transforms;
#[path = "../🧊️parts/🦀️.rs"]
pub mod parts;
#[path = "../🏠️hosts/🦀️.rs"]
pub mod hosts;

pub use measures::{Measurement, Quantity};
pub use refusal::{CommitRefusal, RefusalReason};
pub use results::{CreatedObject, Replacement};
pub use scene::CommitScene;

/// 📍️ A point as its `[x, y, z]` value.
pub fn vec3_json(point: [f64; 3]) -> DslValue {
    DslValue::Array(vec![DslValue::float(point[0]), DslValue::float(point[1]), DslValue::float(point[2])])
}

/// 📍️ The point an `[x, y, z, …]` value names.
pub fn parse_vec3(value: &DslValue) -> Option<[f64; 3]> {
    let array = value.as_array()?;
    if array.len() < 3 {
        return None;
    }
    Some([array[0].as_f64()?, array[1].as_f64()?, array[2].as_f64()?])
}

/// 🏷️ The object id a selection target names: an `{ id, kind }` record or a bare id string.
pub fn target_id(target: &DslValue) -> Option<String> {
    target.as_str().map(str::to_string).or_else(|| target.get("id").and_then(|id| id.as_str()).map(str::to_string))
}

/// 📏️ The shortest length the kernel builds a solid or an arc from, metres.
const SMALLEST_SIZE: f64 = 1e-6;

fn buildable(size: f64) -> bool {
    size.is_finite() && size > SMALLEST_SIZE
}

pub fn commit_primitive_box(kernel: &mut Brep, params: &HashMap<String, DslValue>, name: CadObjectName, next_id: impl Fn(&str) -> String) -> Option<CommitOutcome> {
    let corner_a = params.get("cornerA").and_then(parse_vec3)?;
    let corner_b = params.get("cornerB").and_then(parse_vec3)?;
    let rise = params.get("height").and_then(|value| value.as_f64()).unwrap_or(1.0);
    if !buildable(rise.abs()) {
        return Some(CommitOutcome::Rejected(RefusalReason::ZeroHeight.into()));
    }
    let height = rise.abs();
    let yaw = params.get("yaw").and_then(|value| value.as_f64()).unwrap_or(0.0);
    let low = if yaw == 0.0 { [corner_a[0].min(corner_b[0]), corner_a[1].min(corner_b[1]), corner_a[2].min(corner_b[2])] } else { corner_a };
    let width = (corner_b[0] - corner_a[0]).abs();
    let depth = (corner_b[1] - corner_a[1]).abs();
    if !buildable(width) || !buildable(depth) {
        return Some(CommitOutcome::Rejected(RefusalReason::ZeroSize.into()));
    }
    let solid = kernel.box_prim(width, depth, height).ok()?;
    Some(CommitOutcome::Objects(vec![CadObject {
        id: next_id("object"),
        label: name,
        typology: "spatial.shape.primitive.box".into(),
        visible: true,
        locked: false,
        origin: [low[0], low[1], low[2] + rise.min(0.0)],
        orientation: Some([0.0, 0.0, (yaw * 0.5).sin(), (yaw * 0.5).cos()]),
        scale: None,
        mesh_url: None,
        extent: Some([width, depth, height]),
        solid_handle: Some(solid.0.clone()),
        primitives: vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id: solid.0, kind: "solid".into() }],
    }]))
}

/// 🧱️ One solid object sized by `extent` at `origin` — the persisted shape every committed solid takes
/// (`CadObjectSpec` carries typology + placement + extent; `typology_brep_mesh` rebuilds the kernel
/// primitive from those at render time, so the ephemeral handle minted here only seeds the first
/// tessellation).
pub fn solid_object(kernel: &mut Brep, typology: &str, label: CadObjectName, origin: [f64; 3], extent: [f64; 3], orientation: [f64; 4], next_id: impl Fn(&str) -> String) -> Option<CadObject> {
    let solid = match semio_s_artifact_cad_cad_inferences::typology_mesh_kind(typology) {
        "cylinder" => kernel.cylinder_prim(extent[0].max(extent[1]) * 0.5, extent[2]).ok()?,
        "sphere" => kernel.sphere_prim(extent[0].max(extent[1]).max(extent[2]) * 0.5).ok()?,
        _ => kernel.box_prim(extent[0], extent[1], extent[2]).ok()?,
    };
    Some(CadObject {
        id: next_id("object"),
        label,
        typology: typology.into(),
        visible: true,
        locked: false,
        origin,
        orientation: Some(orientation),
        scale: None,
        mesh_url: None,
        extent: Some(extent),
        solid_handle: Some(solid.0.clone()),
        primitives: vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id: solid.0, kind: "solid".into() }],
    })
}

fn context_points_list(context: &HashMap<String, DslValue>) -> Vec<[f64; 3]> {
    context.get("points").and_then(|value| value.as_array()).map(|points| points.iter().filter_map(parse_vec3).collect()).unwrap_or_default()
}

fn context_named_point(context: &HashMap<String, DslValue>, key: &str) -> Option<[f64; 3]> {
    context.get("points").and_then(|points| points.get(key)).and_then(parse_vec3)
}

/// 📏️ The distance between two points.
pub fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// 🧵️ One run as the curve object of the session; a run of no length commits nothing.
fn curve_outcome(run: &[CurvePiece], typology: &str, name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Option<CommitOutcome> {
    if run.is_empty() {
        return None;
    }
    Some(rejected(wires::curve_object(typology, name.clone(), run, next_id).map(|created| CommitOutcome::Curves(vec![created]))))
}

/// 🎯️ What a committed session asks the document to do.
#[derive(Clone, Debug, PartialEq)]
pub enum CommitOutcome {
    /// 🧱️ New parametric objects for the session's pane.
    Objects(Vec<CadObject>),
    /// 🧵️ New curves for the session's pane, each carrying its exact wire.
    Curves(Vec<CreatedObject>),
    /// 🚚️ Move the selected `targets` by `delta`.
    Move { targets: Vec<String>, delta: [f64; 3] },
    /// 📋️ Duplicate the selected `targets` `count` times, the n-th copy offset by n times `delta`.
    Copy { targets: Vec<String>, delta: [f64; 3], count: u32 },
    /// 🌀️ Turn each of the `targets` about `axis` by `angle` (radians), then move it by its entry of `offsets`.
    Rotate { targets: Vec<String>, axis: [f64; 3], angle: f64, offsets: Vec<(String, [f64; 3])> },
    /// ⚖️ Scale each of the `targets` by `factors` along its own axes, then move it by its entry of `offsets`.
    Scale { targets: Vec<String>, factors: [f64; 3], offsets: Vec<(String, [f64; 3])> },
    /// 🔁️ A topology edit: objects created (parametric or carrying exact owned topology) and objects consumed.
    Replace(Replacement),
    /// 📏️ A measure: nothing changes in the document, the HUD shows the value.
    Measured(Measurement),
    /// 📞️ A caller whose result is the one its callee already committed.
    Delegated,
    /// 🚫️ The operands cannot take this commit (a cutter that misses, a kernel refusal); the session closes and the HUD says why.
    Rejected(CommitRefusal),
}

/// 🎯️ The selected object ids under context field `field`: `{ id, kind }` records or bare id strings.
pub fn context_ids(context: &HashMap<String, DslValue>, field: &str) -> Vec<String> {
    context.get(field).and_then(|value| value.as_array()).map(|targets| targets.iter().filter_map(target_id).collect()).unwrap_or_default()
}

/// 📨️ Everything a commit family reads: the scene, the session context, the evaluated commit params, the typology
/// and name a result takes, and the id source.
pub struct Request<'a, F: Fn(&str) -> String> {
    pub scene: &'a CommitScene,
    pub context: &'a HashMap<String, DslValue>,
    pub params: &'a HashMap<String, DslValue>,
    pub typology: &'a str,
    pub name: &'a CadObjectName,
    pub next_id: &'a F,
}

fn rejected(result: Result<CommitOutcome, CommitRefusal>) -> CommitOutcome {
    result.unwrap_or_else(CommitOutcome::Rejected)
}

/// 🍴️ `command.finish` dispatches by the commit's `resultKind` param, reading whatever context fields
/// that interaction's machine populated (`points.<key>`, `radius`, `height`, `angle`, …).
pub fn commit_command_finish(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Option<CommitOutcome> {
    let (params, context, name, next_id) = (request.params, request.context, request.name, request.next_id);
    let Some(result_kind) = params.get("resultKind").and_then(|value| value.as_str()) else {
        return Some(CommitOutcome::Delegated);
    };
    let radius_of = |center: [f64; 3]| context.get("radius").and_then(|value| value.as_f64()).or_else(|| context_named_point(context, "radiusPoint").map(|point| distance(point, center))).unwrap_or(1.0);
    match result_kind {
        "sphere" => {
            let center = context_named_point(context, "center")?;
            let radius = radius_of(center);
            if !buildable(radius) {
                return Some(CommitOutcome::Rejected(RefusalReason::ZeroRadius.into()));
            }
            let object = solid_object(kernel, "spatial.shape.solid.sphere", name.clone(), center, [radius * 2.0; 3], [0.0, 0.0, 0.0, 1.0], next_id)?;
            Some(CommitOutcome::Objects(vec![object]))
        }
        "cylinder" => {
            let base = context_named_point(context, "base")?;
            let radius = radius_of(base);
            let rise = context.get("height").and_then(|value| value.as_f64()).or_else(|| context_named_point(context, "end").map(|end| end[2] - base[2])).unwrap_or(1.0);
            if !buildable(radius) {
                return Some(CommitOutcome::Rejected(RefusalReason::ZeroRadius.into()));
            }
            if !buildable(rise.abs()) {
                return Some(CommitOutcome::Rejected(RefusalReason::ZeroHeight.into()));
            }
            let height = rise.abs();
            let origin = [base[0], base[1], base[2] + if rise < 0.0 { -height } else { 0.0 }];
            let object = solid_object(kernel, "spatial.shape.solid.cylinder", name.clone(), origin, [radius * 2.0, radius * 2.0, height], [0.0, 0.0, 0.0, 1.0], next_id)?;
            Some(CommitOutcome::Objects(vec![object]))
        }
        "plane" => {
            let a = context_named_point(context, "cornerA")?;
            let b = context_named_point(context, "cornerB")?;
            let origin = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
            if !buildable((b[0] - a[0]).abs()) || !buildable((b[1] - a[1]).abs()) {
                return Some(CommitOutcome::Rejected(RefusalReason::ZeroSize.into()));
            }
            let object = solid_object(kernel, "spatial.shape.surface.plane", name.clone(), origin, [(b[0] - a[0]).abs(), (b[1] - a[1]).abs(), 0.02], [0.0, 0.0, 0.0, 1.0], next_id)?;
            Some(CommitOutcome::Objects(vec![object]))
        }
        "circle" | "arc" => {
            let arc = result_kind == "arc";
            let center = context_named_point(context, "center")?;
            let rim = context_named_point(context, if arc { "start" } else { "radiusPoint" });
            if arc && rim.is_none() {
                return None;
            }
            let reach = rim.map(|rim| (rim[0] - center[0]).hypot(rim[1] - center[1]));
            let radius = context.get("radius").and_then(|value| value.as_f64()).filter(|_| !arc).or(reach).unwrap_or(1.0);
            if !buildable(radius) {
                return Some(CommitOutcome::Rejected(RefusalReason::ZeroRadius.into()));
            }
            let start_angle = rim.map_or(0.0, |rim| (rim[1] - center[1]).atan2(rim[0] - center[0]));
            let sweep = if arc {
                let end_angle = context.get("angle").and_then(|value| value.as_f64()).map(|degrees| start_angle + degrees.to_radians()).or_else(|| context_named_point(context, "end").map(|end| (end[1] - center[1]).atan2(end[0] - center[0])))?;
                let sweep = end_angle - start_angle;
                if sweep <= 0.0 { sweep + std::f64::consts::TAU } else { sweep }
            } else {
                std::f64::consts::TAU
            };
            let from = [center[0] + radius * start_angle.cos(), center[1] + radius * start_angle.sin(), center[2]];
            let piece = CurvePiece::Arc { center, normal: [0.0, 0.0, 1.0], from, sweep };
            curve_outcome(&[piece], if arc { wires::ARC_TYPOLOGY } else { wires::CIRCLE_TYPOLOGY }, name, next_id)
        }
        "booleanUnion" => Some(rejected(solids::boolean(kernel, request, solids::Boolean::Union))),
        "booleanIntersection" => Some(rejected(solids::boolean(kernel, request, solids::Boolean::Intersection))),
        "booleanDifference" => Some(rejected(solids::boolean(kernel, request, solids::Boolean::Difference))),
        "split" | "trim" => {
            let trim = result_kind == "trim";
            let (cutters, targets) = (context_ids(context, "cutters"), request.scene.operand_objects(context_ids(context, if trim { "trimmedObjects" } else { "splitObjects" })));
            Some(rejected(solids::cutting_planes(request.scene, &cutters).and_then(|planes| {
                let on_curves = if trim { curves::trim_wires(request.scene, &targets, &planes, name, next_id)? } else { curves::split_wires(request.scene, &targets, &planes, name, next_id)? };
                let on_solids = solids::cut_targets(kernel, request, &targets, &planes, trim)?;
                let (consumed, created): (Vec<String>, Vec<CreatedObject>) = on_curves.into_iter().chain(on_solids).fold((Vec::new(), Vec::new()), |(mut consumed, mut created), (ids, objects)| {
                    consumed.extend(ids);
                    created.extend(objects);
                    (consumed, created)
                });
                if consumed.is_empty() {
                    return Err(RefusalReason::SelectToCut.into());
                }
                Ok(CommitOutcome::Replace(Replacement::new(created, consumed)))
            })))
        }
        "fillet" | "chamfer" => {
            let (first, second) = (context_ids(context, "firstCurve"), context_ids(context, "secondCurve"));
            let size = |key: &str| context.get(key).and_then(|value| value.as_f64());
            Some(rejected(curves::corner_wire(request.scene, (first.as_slice(), second.as_slice()), size("radius"), size("distance"), name, next_id, result_kind == "fillet")))
        }
        "explode" => {
            let targets = request.scene.operand_objects(context_ids(context, "targets"));
            let curve_part = match curves::explode_wires(request.scene, &targets, name, next_id) {
                Ok(outcome) => outcome,
                Err(reason) => return Some(CommitOutcome::Rejected(reason)),
            };
            let solid_part = match solids::explode_solids(request, &targets) {
                Ok(outcome) => outcome,
                Err(reason) => return Some(CommitOutcome::Rejected(reason)),
            };
            let (mut consumed, mut created) = (Vec::new(), Vec::new());
            for outcome in curve_part.into_iter().chain(solid_part) {
                if let CommitOutcome::Replace(replacement) = outcome {
                    consumed.extend(replacement.consumed);
                    created.extend(replacement.created);
                }
            }
            Some(if created.is_empty() { CommitOutcome::Rejected(RefusalReason::SelectToExplode.into()) } else { CommitOutcome::Replace(Replacement::new(created, consumed)) })
        }
        "join" => Some(rejected(curves::join_wires(request.scene, &context_ids(context, "targets"), name, next_id))),
        "extrusion" => Some(rejected(surfaces::extrude_curves(request))),
        other => Some(CommitOutcome::Rejected(RefusalReason::UnknownAction.of(other))),
    }
}

/// 🎯️ Runs one commit `action` over `request`: every commit family the model-definition assets declare.
pub fn perform(kernel: &mut Brep, action: &str, request: &Request<'_, impl Fn(&str) -> String>) -> Option<CommitOutcome> {
    let (params, context, name, typology, next_id) = (request.params, request.context, request.name, request.typology, request.next_id);
    if action == "primitive.createBoxFromCorners" {
        return commit_primitive_box(kernel, params, name.clone(), next_id);
    }
    if action == "curve.line" {
        let p0 = params.get("p0").and_then(parse_vec3).or_else(|| context_named_point(context, "start"))?;
        let p1 = params.get("p1").and_then(parse_vec3).or_else(|| context_named_point(context, "end"))?;
        return curve_outcome(&wires::line_run(&[p0, p1], false), typology, name, next_id);
    }
    if action == "command.finish" {
        return commit_command_finish(kernel, request);
    }
    if action == "curve.polyline" {
        let closed = context.get("closed").and_then(|value| value.as_bool()).unwrap_or(false);
        return curve_outcome(&wires::line_run(&context_points_list(context), closed), typology, name, next_id);
    }
    if action == "transform.move" {
        let targets: Vec<String> = params.get("targets").and_then(DslValue::as_array).map(|targets| targets.iter().filter_map(target_id).collect()).unwrap_or_default();
        let (from, to) = (params.get("from").and_then(parse_vec3)?, params.get("to").and_then(parse_vec3)?);
        return Some(CommitOutcome::Move { targets, delta: scene::sub(to, from) });
    }
    Some(match action {
        "transform.copy" => rejected(transforms::copy(request)),
        "transform.rotate" => rejected(transforms::rotate_selection(request)),
        "transform.mirror" => rejected(transforms::mirror(request)),
        "transform.scale1d" => rejected(transforms::scale_selection(request, true)),
        "transform.scale3d" => rejected(transforms::scale_selection(request, false)),
        "surface.sweep1" => rejected(surfaces::sweep1(kernel, request)),
        "surface.sweep2" => rejected(surfaces::sweep2(kernel, request)),
        "surface.network" => rejected(surfaces::network(kernel, request)),
        "curve.controlPoint" => rejected(curves::spline(kernel, request, false)),
        "curve.interpolate" => rejected(curves::spline(kernel, request, true)),
        "surface.loft" => rejected(surfaces::loft(kernel, request)),
        "construct.parts" => rejected(construct::parts(kernel, request)),
        "construct.hosted" => rejected(construct::hosted(kernel, request)),
        "feature.offsetFaces" => rejected(surfaces::offset_surfaces(request)),
        "feature.extrudeWireToSolid" => rejected(surfaces::extrude_wire_to_solid(kernel, request)),
        "entity.createAnchor" => rejected(measures::create_anchor(request)),
        "measure.vertexDistance" => rejected(measures::vertex_distance(request)),
        "measure.faceArea" => rejected(measures::face_area(kernel, request)),
        "measure.solidVolume" => rejected(measures::solid_volume(kernel, request)),
        other => CommitOutcome::Rejected(RefusalReason::UnknownAction.of(other)),
    })
}
