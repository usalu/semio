//! 🏁️ The commit side of the CAD interaction engine: the scene a commit reads, every commit family and the outcome it
//! answers, one action at a time through [`perform`]. The interaction crate drives it and re-exports what clients use.

use semio_framework_3d_brep_engine::{Brep, BrepKernel, CurvePiece};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::{CadObject, CadObjectName, CadPrimitiveSlot};
use std::collections::HashMap;

#[path = "../🌀️surfaces/🦀️.rs"]
pub mod surfaces;
#[path = "../🎨️edge-blends/🦀️.rs"]
pub mod edge_blends;
#[path = "../🧊️solid-tools/🦀️.rs"]
pub mod solid_tools;
#[path = "../✏️curve-tools/🦀️.rs"]
pub mod curve_tools;
#[path = "../🟦️surface-tools/🦀️.rs"]
pub mod surface_tools;
#[path = "../🧮️edits/🦀️.rs"]
pub mod edits;

pub use semio_s_artifact_cad_cad_interaction_scene::{annotations, construct, curves, hosts, measures, operands, parts, quantities, refusal, results, scene, solids, transforms, wires, work_plane};
pub use semio_s_artifact_cad_cad_interaction_scene::{context_ids, distance, parse_vec3, target_id, vec3_json, CommitOutcome, CommitRefusal, CommitScene, Copied, CreatedObject, Measurement, Quantity, RefusalReason, Replacement, Request};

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
        styling: Default::default(),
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
        styling: Default::default(),
    })
}

fn context_points_list(context: &HashMap<String, DslValue>) -> Vec<[f64; 3]> {
    context.get("points").and_then(|value| value.as_array()).map(|points| points.iter().filter_map(parse_vec3).collect()).unwrap_or_default()
}

fn context_named_point(context: &HashMap<String, DslValue>, key: &str) -> Option<[f64; 3]> {
    context.get("points").and_then(|points| points.get(key)).and_then(parse_vec3)
}

/// 🧵️ One run as the curve object of the session; a run of no length commits nothing.
fn curve_outcome(run: &[CurvePiece], typology: &str, name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Option<CommitOutcome> {
    if run.is_empty() {
        return None;
    }
    Some(rejected(wires::curve_object(typology, name.clone(), run, next_id).map(|created| CommitOutcome::Curves(vec![created]))))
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
    if let Some(edit) = edits::EditRequest::read(action, params).filter(|edit| !matches!(edit, edits::EditRequest::Tool { .. })) {
        let built = edits::EditJob::new(edit, typology, name).finish(request.scene, next_id);
        return Some(rejected(built.map(|edit| CommitOutcome::Replace(edit.replacement))));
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
        "solid.shell" => rejected(solid_tools::run(kernel, action, request)),
        "solid.offset" => rejected(solid_tools::run(kernel, action, request)),
        "solid.draft" => rejected(solid_tools::run(kernel, action, request)),
        "solid.revolve" => rejected(solid_tools::run(kernel, action, request)),
        "solid.pipe" => rejected(solid_tools::run(kernel, action, request)),
        "solid.cone" => rejected(solid_tools::cone(kernel, request)),
        "solid.torus" => rejected(solid_tools::torus(kernel, request)),
        "solid.pyramid" => rejected(solid_tools::pyramid(kernel, request, true)),
        "solid.prism" => rejected(solid_tools::pyramid(kernel, request, false)),
        "solid.tube" => rejected(solid_tools::tube(kernel, request)),
        "array.polar" => rejected(surface_tools::polar_array(request)),
        "array.grid" => rejected(surface_tools::grid_array(request)),
        "curve.ring" => rejected(curve_tools::ring(request)),
        "curve.ellipse" => rejected(curve_tools::ellipse(request)),
        "curve.slot" => rejected(curve_tools::slot(request)),
        "curve.helix" => rejected(curve_tools::helix(request)),
        "curve.offset" => rejected(curve_tools::offset(request)),
        "surface.planar" => rejected(surface_tools::planar(request)),
        "surface.trim" => rejected(surface_tools::trim(request)),
        "entity.createAnchor" => rejected(measures::create_anchor(request)),
        "measure.vertexDistance" => rejected(measures::vertex_distance(request)),
        "measure.faceArea" => rejected(measures::face_area(kernel, request)),
        "measure.solidVolume" => rejected(measures::solid_volume(kernel, request)),
        "measure.angle" => rejected(annotations::measure_angle(request)),
        "annotation.linear" => rejected(annotations::linear(request)),
        "annotation.aligned" => rejected(annotations::aligned(request)),
        "annotation.angular" => rejected(annotations::angular(request)),
        "annotation.radial" => rejected(annotations::radial(request)),
        "annotation.note" => rejected(annotations::note(request)),
        "plane.threePoints" => rejected(work_plane::three_points(request)),
        "plane.fromFace" => rejected(work_plane::from_face(request)),
        other => CommitOutcome::Rejected(RefusalReason::UnknownAction.of(other)),
    })
}
