//! 🔄️ The transforms of the selection — copy, rotate, mirror and scale. A transform an object's placement can carry
//! stays parametric (a relative leaf, or the same object re-placed); one it cannot — a reflected computed solid, a scale
//! along a direction oblique to the object — persists the exact transformed topology in the object's own frame. A curve
//! is an object like any other, its topology a wire. Everything one commit does is one undo step.
//! @see [`super::commit_session`]

use super::{CommitRefusal, RefusalReason};
use super::results::{shape_bounds, topology_of, Copied, CreatedObject, Replacement};
use super::hosts::host_span;
use super::scene::{add, cross, dot, norm, openings_attribute, rotate, scale, sub, unit, Point};
use super::{parse_vec3, target_id, CommitOutcome, Request};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::{import_geometry_handles, resolve_primitive_handle, CadObject};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::body::body_from_snapshot;

const MAXIMUM_COPIES: f64 = 256.0;
const ALIGNED: f64 = 1e-9;

/// 🚩️ The boolean parameter `key`, false when absent.
pub fn flag(params: &std::collections::HashMap<String, DslValue>, key: &str) -> Result<bool, CommitRefusal> {
    match params.get(key).filter(|value| !value.is_null()) {
        None => Ok(false),
        Some(value) => value.as_bool().ok_or_else(|| RefusalReason::InvalidFlag.of(key)),
    }
}

fn point(request: &Request<'_, impl Fn(&str) -> String>, key: &str) -> Result<Point, CommitRefusal> {
    request.params.get(key).and_then(parse_vec3).ok_or_else(|| RefusalReason::NothingToCommit.into())
}

fn targets(request: &Request<'_, impl Fn(&str) -> String>) -> Result<Vec<String>, CommitRefusal> {
    let ids: Vec<String> = request.params.get("targets").and_then(DslValue::as_array).map(|targets| targets.iter().filter_map(target_id).collect()).unwrap_or_default();
    if ids.is_empty() {
        return Err(RefusalReason::SelectToTransform.into());
    }
    Ok(ids)
}

/// 🧺️ The selected objects.
fn selection(request: &Request<'_, impl Fn(&str) -> String>, ids: &[String]) -> Result<Vec<CadObject>, CommitRefusal> {
    ids.iter().map(|id| request.scene.object(id).cloned().ok_or_else(|| RefusalReason::NotInDocument.of(id))).collect()
}

fn plain(object: CadObject) -> CreatedObject {
    CreatedObject { object, geometry: None, attributes: Vec::new() }
}

/// 🕳️ `copy` recording the openings of `source`, from the other end of the axis where the copy reverses it.
fn keeping_openings(request: &Request<'_, impl Fn(&str) -> String>, source: &CadObject, reversed: bool, mut copy: CreatedObject) -> CreatedObject {
    if let Some(openings) = request.scene.openings.get(&source.id).filter(|openings| !openings.is_empty()) {
        let openings: Vec<_> = openings.iter().map(|opening| if reversed { opening.reversed() } else { *opening }).collect();
        copy.attributes.push(openings_attribute(&openings));
    }
    copy
}

/// 📋️ `count` copies of the selection, the n-th moved by n times `spacing` (by default from `from` to `to`).
pub fn copy(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let ids = targets(request)?;
    let count = match request.params.get("count").filter(|value| !value.is_null()) {
        None => 1,
        Some(value) => value.as_f64().filter(|count| count.fract() == 0.0 && (1.0..=MAXIMUM_COPIES).contains(count)).ok_or(RefusalReason::CopyCount)? as u32,
    };
    let spacing = match request.params.get("spacing").filter(|value| !value.is_null()) {
        Some(value) => parse_vec3(value).ok_or(RefusalReason::InvalidSpacing)?,
        None => sub(point(request, "to")?, point(request, "from")?),
    };
    Ok(CommitOutcome::Copy { targets: ids, delta: spacing, count })
}

/// 🧮️ The Hamilton product: the turn `second` followed by the turn `first`.
fn compose(first: [f64; 4], second: [f64; 4]) -> [f64; 4] {
    let ([ax, ay, az, aw], [bx, by, bz, bw]) = (first, second);
    [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz]
}

fn about_z(angle: f64) -> [f64; 4] {
    let (sine, cosine) = (angle * 0.5).sin_cos();
    [0.0, 0.0, sine, cosine]
}

fn orientation(object: &CadObject) -> [f64; 4] {
    object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0])
}

fn offsets(request: &Request<'_, impl Fn(&str) -> String>, ids: &[String], map: impl Fn(Point) -> Point) -> Vec<(String, Point)> {
    ids.iter()
        .filter_map(|id| {
            let origin = request.scene.object(id)?.origin;
            let offset = sub(map(origin), origin);
            (norm(offset) > ALIGNED).then(|| (id.clone(), offset))
        })
        .collect()
}

/// 🌀️ Turns the selection by `angle` radians in plan about `center`; with `keepOriginal` turned copies are added.
pub fn rotate_selection(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let ids = targets(request)?;
    let center = point(request, "center")?;
    let angle = request.params.get("angle").and_then(DslValue::as_f64).filter(|angle| angle.is_finite()).ok_or(RefusalReason::NothingToCommit)?;
    let turn = about_z(angle);
    let map = |point: Point| add(center, rotate(turn, sub(point, center)));
    if !flag(request.params, "keepOriginal")? {
        let offsets = offsets(request, &ids, map);
        return Ok(CommitOutcome::Rotate { targets: ids, axis: [0.0, 0.0, 1.0], angle, offsets });
    }
    let objects = selection(request, &ids)?;
    let created: Vec<CreatedObject> = objects.iter().map(|object| keeping_openings(request, object, false, plain(CadObject { id: (request.next_id)("object"), origin: map(object.origin), orientation: Some(compose(turn, orientation(object))), ..object.clone() }))).collect();
    let copies = objects.iter().zip(&created).map(|(source, copy)| Copied { id: copy.object.id.clone(), source: source.id.clone(), reflected: false }).collect();
    Ok(CommitOutcome::Replace(Replacement { copies, ..Replacement::new(created, Vec::new()) }))
}

type Imported = std::cell::OnceCell<std::collections::HashMap<String, String>>;

/// 🧊️ Whether the object's shape is authored topology rather than the primitive its typology and extent describe.
/// 🧰️ `imported` holds the handles of the scene's raw geometry, read once per commit.
fn authored(request: &Request<'_, impl Fn(&str) -> String>, object: &CadObject, imported: &Imported) -> bool {
    let Some(geometry) = request.scene.geometry.as_ref() else { return false };
    object.solid_handle.as_ref().is_some_and(|id| geometry.owned_breps.contains_key(id))
        || (!object.primitives.is_empty() && resolve_primitive_handle(&object.primitives, imported.get_or_init(|| import_geometry_handles(&mut Brep::new(), geometry))).is_some())
}

/// 🧱️ The object's solids and sheets in its own frame, without its placement or scale.
fn local_shapes(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>, object: &CadObject) -> Result<Vec<GeometryHandle>, CommitRefusal> {
    let geometry = request.scene.geometry.as_ref();
    let owned = object.solid_handle.as_ref().and_then(|id| geometry?.owned_breps.get(id)).and_then(|lease| lease.0.as_deref());
    let shapes = match owned {
        Some(snapshot) => kernel.merge_representation(body_from_snapshot(snapshot).map_err(|error| RefusalReason::Kernel.of(format!("{error:?}")))?),
        None => {
            let unplaced = CadObject { origin: [0.0; 3], orientation: None, scale: None, visible: true, ..object.clone() };
            semio_s_artifact_cad_cad_inferences::pane_world_solids(kernel, std::slice::from_ref(&unplaced), geometry)
        }
    };
    if shapes.is_empty() {
        return Err(RefusalReason::NoKernelSolid.of(&object.id));
    }
    Ok(shapes)
}

/// 🪨️ `object` carrying `shapes` as its exact topology.
fn computed(kernel: &mut Brep, object: CadObject, shapes: &[GeometryHandle]) -> Result<CreatedObject, CommitRefusal> {
    let mut extent: Option<(Point, Point)> = None;
    for shape in shapes {
        let (low, high) = shape_bounds(kernel, shape)?;
        let (least, most) = extent.get_or_insert((low, high));
        for axis in 0..3 {
            least[axis] = least[axis].min(low[axis]);
            most[axis] = most[axis].max(high[axis]);
        }
    }
    let geometry = topology_of(kernel, shapes);
    let extent = extent.map(|(low, high)| sub(high, low));
    Ok(CreatedObject { object: CadObject { extent, solid_handle: None, primitives: Vec::new(), ..object }, geometry: Some(geometry), attributes: Vec::new() })
}

/// 🪞️ The reflected twin of `object` in the vertical plane at plan angle `heading` through `through`: its frame is the
/// reflected frame made right-handed again, and its local shape is reflected across the middle of its own depth.
fn reflected(request: &Request<'_, impl Fn(&str) -> String>, object: &CadObject, imported: &Imported, heading: f64, reflect: &impl Fn(Point) -> Point, id: String) -> Result<CreatedObject, CommitRefusal> {
    let [x, y, z, w] = orientation(object);
    let turned = compose(about_z(2.0 * heading), [-x, y, -z, w]);
    let stretch = object.scale.unwrap_or([1.0; 3])[1];
    let mut kernel = Brep::new();
    if object.mesh_url.is_some() && !authored(request, object, imported) {
        return Err(RefusalReason::MeshCannotMirror.of(&object.id));
    }
    let shapes = authored(request, object, imported).then(|| local_shapes(&mut kernel, request, object)).transpose()?;
    let depth = match &shapes {
        Some(shapes) => {
            let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
            for shape in shapes {
                let (least, most) = shape_bounds(&kernel, shape)?;
                (low, high) = (low.min(least[1]), high.max(most[1]));
            }
            low + high
        }
        None if matches!(semio_s_artifact_cad_cad_inferences::typology_mesh_kind(&object.typology), "cylinder" | "sphere") => 0.0,
        None => object.extent.map_or(1.0, |extent| extent[1]),
    };
    let origin = sub(reflect(object.origin), rotate(turned, [0.0, depth * stretch, 0.0]));
    let placed = CadObject { id, origin, orientation: Some(turned), ..object.clone() };
    let Some(shapes) = shapes else { return Ok(plain(placed)) };
    let mirrored = shapes.iter().map(|shape| kernel.mirror(shape, [0.0, depth * 0.5, 0.0], [0.0, 1.0, 0.0])).collect::<Result<Vec<_>, _>>()?;
    computed(&mut kernel, placed, &mirrored)
}

/// 🪞️ Reflects the selection in the vertical plane through `start` and `end`; with `keepOriginal` the reflection is added.
pub fn mirror(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let ids = targets(request)?;
    let (Ok(start), Ok(end)) = (point(request, "start"), point(request, "end")) else { return Err(RefusalReason::MirrorNeedsLine.into()) };
    let normal = unit([start[1] - end[1], end[0] - start[0], 0.0]).ok_or(RefusalReason::MirrorNeedsLine)?;
    let heading = (end[1] - start[1]).atan2(end[0] - start[0]);
    let reflect = |point: Point| sub(point, scale(normal, 2.0 * dot(sub(point, start), normal)));
    let keep = flag(request.params, "keepOriginal")?;
    let objects = selection(request, &ids)?;
    let imported = Imported::new();
    let mut created = Vec::new();
    let mut copies = Vec::new();
    for object in &objects {
        let id = if keep { (request.next_id)("object") } else { object.id.clone() };
        if keep {
            copies.push(Copied { id: id.clone(), source: object.id.clone(), reflected: true });
        }
        let flipped = host_span(request.scene, &object.id).is_some_and(|(start, end, ..)| dot(sub(end, start), rotate(orientation(object), [0.0, 1.0, 0.0])).abs() > 0.5 * norm(sub(end, start)));
        created.push(keeping_openings(request, object, flipped, reflected(request, object, &imported, heading, &reflect, id)?));
    }
    let consumed = if keep { Vec::new() } else { objects.into_iter().map(|object| object.id).collect() };
    Ok(CommitOutcome::Replace(Replacement { copies, ..Replacement::new(created, consumed) }))
}

/// 📏️ The factors per local axis that scale `object` by `factor` along the world direction `axis`, when it lies along one.
fn local_factors(object: &CadObject, axis: Point, factor: f64) -> Option<Point> {
    let [x, y, z, w] = orientation(object);
    let local = rotate([-x, -y, -z, w], axis);
    let along = (0..3).find(|index| local[*index].abs() >= 1.0 - ALIGNED)?;
    let mut factors = [1.0; 3];
    factors[along] = factor;
    Some(factors)
}

/// 🪨️ `object` stretched by `factor` along a direction none of its own axes follows: the exact stretched topology.
fn sheared(request: &Request<'_, impl Fn(&str) -> String>, object: &CadObject, imported: &Imported, axis: Point, factor: f64, origin: Point) -> Result<CreatedObject, CommitRefusal> {
    let [x, y, z, w] = orientation(object);
    let local = rotate([-x, -y, -z, w], axis);
    let pivot = cross(local, [1.0, 0.0, 0.0]);
    let angle = norm(pivot).atan2(local[0]);
    let pivot = unit(pivot).ok_or(RefusalReason::InvalidAxis)?;
    if object.mesh_url.is_some() && !authored(request, object, imported) {
        return Err(RefusalReason::MeshCannotShear.of(&object.id));
    }
    let mut kernel = Brep::new();
    let stretch = object.scale.unwrap_or([1.0; 3]);
    let mut shapes = Vec::new();
    for shape in local_shapes(&mut kernel, request, object)? {
        let shape = if stretch == [1.0; 3] { shape } else { kernel.scale_axes(&shape, stretch, [0.0; 3])? };
        let shape = kernel.rotate(&shape, pivot, angle)?;
        let shape = kernel.scale_axes(&shape, [factor, 1.0, 1.0], [0.0; 3])?;
        shapes.push(kernel.rotate(&shape, pivot, -angle)?);
    }
    computed(&mut kernel, CadObject { origin, scale: None, ..object.clone() }, &shapes)
}

/// ⚖️ Scales the selection about `origin` by `factor`: along the unit vector `axis` when `directional`, else evenly.
pub fn scale_selection(request: &Request<'_, impl Fn(&str) -> String>, directional: bool) -> Result<CommitOutcome, CommitRefusal> {
    let ids = targets(request)?;
    let center = point(request, "origin")?;
    let factor = request.params.get("factor").and_then(DslValue::as_f64).filter(|factor| factor.is_finite() && *factor > 0.0).ok_or(RefusalReason::PositiveFactor)?;
    let axis = if directional { Some(request.params.get("axis").and_then(parse_vec3).filter(|axis| (norm(*axis) - 1.0).abs() <= 1e-6).and_then(unit).ok_or(RefusalReason::InvalidAxis)?) } else { None };
    let map = |point: Point| {
        let arm = sub(point, center);
        add(center, axis.map_or_else(|| scale(arm, factor), |axis| add(arm, scale(axis, dot(axis, arm) * (factor - 1.0)))))
    };
    let factors_of = |object: &CadObject| axis.map_or(Some([factor; 3]), |axis| local_factors(object, axis, factor));
    let mut shared: Vec<Option<Point>> = ids.iter().filter_map(|id| request.scene.object(id)).map(factors_of).collect();
    shared.dedup();
    let common = match shared.as_slice() {
        [] => Some(axis.map_or([factor; 3], |_| [factor, 1.0, 1.0])),
        [factors] => *factors,
        _ => None,
    };
    if let Some(factors) = common {
        let offsets = offsets(request, &ids, map);
        return Ok(CommitOutcome::Scale { targets: ids, factors, offsets });
    }
    let objects = selection(request, &ids)?;
    let imported = Imported::new();
    let mut created = Vec::new();
    for object in &objects {
        created.push(match (factors_of(object), axis) {
            (Some(factors), _) => {
                let stretch = object.scale.unwrap_or([1.0; 3]);
                plain(CadObject { origin: map(object.origin), scale: Some([stretch[0] * factors[0], stretch[1] * factors[1], stretch[2] * factors[2]]), ..object.clone() })
            }
            (None, Some(axis)) => sheared(request, object, &imported, axis, factor, map(object.origin))?,
            (None, None) => return Err(RefusalReason::InvalidAxis.into()),
        });
    }
    let consumed = objects.into_iter().map(|object| object.id).collect();
    Ok(CommitOutcome::Replace(Replacement::new(created, consumed)))
}
