//! 🏗️ `construct.parts` and `construct.hosted`: the committed boxes are exactly the previewed ones, and a hosted
//! element cuts its openings out of the host's own solid, which keeps its identity and frame and persists the exact
//! topology. One element is one body: an opening that would separate the host into several is refused, and so is one
//! reaching into a mitred end.
//! @see [`super::commit_session`]

use super::{CommitRefusal, RefusalReason};
use super::parts::PartBox;
use super::results::{local_results, shape_bounds, topology_of, CreatedObject, Replacement};
use super::hosts::host_span;
use super::scene::{add, cross, dot, norm, openings_attribute, operand_kind, rotate, sub, unit, CommitScene, OperandKind, Opening, Point};
use super::{target_id, CommitOutcome, Request};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::{CadObject, CadObjectName, CadPrimitiveSlot};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use std::collections::{HashMap, HashSet};

const CLEARANCE: f64 = 0.01;
const FLUSH: f64 = 1e-6;
const CORNER: f64 = 1e-6;

type Corner = [i64; 3];

fn root(parents: &HashMap<Corner, Corner>, mut corner: Corner) -> Corner {
    while let Some(parent) = parents.get(&corner) {
        corner = *parent;
    }
    corner
}

/// 🧩️ How many separate bodies `topology` holds: its faces joined wherever they share a corner point, cavity
/// shells aside.
pub fn bodies(topology: &SemioBrepSnapshot) -> usize {
    let cavities: HashSet<&str> = topology.solids.iter().flat_map(|solid| &solid.shells).filter(|shell| shell.is_void).map(|shell| shell.shell.as_str()).collect();
    let hollow: HashSet<&str> = topology.shells.iter().filter(|shell| cavities.contains(shell.id.as_str())).flat_map(|shell| &shell.faces).map(|face| face.face.as_str()).collect();
    let corners: HashMap<&str, Corner> = topology.vertices.iter().map(|vertex| (vertex.id.as_str(), [vertex.point.x, vertex.point.y, vertex.point.z].map(|value| (value / CORNER).round() as i64))).collect();
    let edges: HashMap<&str, [&str; 2]> = topology.edges.iter().map(|edge| (edge.id.as_str(), [edge.start_vertex.as_str(), edge.end_vertex.as_str()])).collect();
    let loops: HashMap<&str, _> = topology.loops.iter().map(|ring| (ring.id.as_str(), &ring.edges)).collect();
    let mut parents = HashMap::new();
    let mut seeds = Vec::new();
    for face in topology.faces.iter().filter(|face| !hollow.contains(face.id.as_str())) {
        let mut touched = std::iter::once(&face.outer_loop)
            .chain(&face.inner_loops)
            .filter_map(|id| loops.get(id.as_str()))
            .flat_map(|uses| uses.iter())
            .filter_map(|used| edges.get(used.edge.as_str()))
            .flatten()
            .filter_map(|id| corners.get(id).copied());
        let Some(first) = touched.next() else { continue };
        seeds.push(first);
        for next in touched {
            let (joined, other) = (root(&parents, first), root(&parents, next));
            if joined != other {
                parents.insert(other, joined);
            }
        }
    }
    seeds.into_iter().map(|seed| root(&parents, seed)).collect::<HashSet<_>>().len()
}

/// 📏️ The parts of a commit, their third extents replaced by the common `height` where one is named.
fn raised(params: &HashMap<String, DslValue>) -> Result<Vec<PartBox>, CommitRefusal> {
    let mut parts = boxes(params.get("parts"))?;
    if let Some(height) = params.get("height").filter(|height| !height.is_null()) {
        let height = height.as_f64().filter(|height| height.is_finite() && *height > 1e-6).ok_or(RefusalReason::InvalidBox)?;
        parts.iter_mut().for_each(|part| part.extent[2] = height);
    }
    Ok(parts)
}

fn boxes(value: Option<&DslValue>) -> Result<Vec<PartBox>, CommitRefusal> {
    value
        .and_then(DslValue::as_array)
        .unwrap_or_default()
        .iter()
        .map(|row| PartBox::read(row).ok_or_else(|| RefusalReason::InvalidBox.into()))
        .collect()
}

fn yaw_quaternion(yaw: f64) -> [f64; 4] {
    let (sin, cos) = (yaw * 0.5).sin_cos();
    [0.0, 0.0, sin, cos]
}

/// ⛰️ The exact vertical prism of a sloped or mitred part in a frame whose minimum corner is the origin, and that
/// corner's place in the part's own frame: the plan trapezoid, whose far face `mitre` moves at both ends and `rise`
/// lifts, extruded by the height. Plan area times height is its volume.
fn prism(kernel: &mut Brep, part: &PartBox) -> Result<(GeometryHandle, Point, Point), CommitRefusal> {
    let [width, depth, height] = part.extent;
    let [start, end] = part.mitre;
    let low = [start.min(0.0), 0.0, part.rise.min(0.0)];
    let size = [width.max(width + end) - low[0], depth, height + part.rise.abs()];
    let base = [[0.0, 0.0, 0.0], [width, 0.0, 0.0], [width + end, depth, part.rise], [start, depth, part.rise]].map(|corner| sub(corner, low));
    let face = kernel.planar_face_from_points(&base)?;
    Ok((kernel.extrude(&face, [0.0, 0.0, 1.0], height)?, low, size))
}

/// ⭕️ The exact cylinder of a round part, in the same frame and with the same returns as [`prism`].
fn round(kernel: &mut Brep, part: &PartBox) -> Result<(GeometryHandle, Point, Point), CommitRefusal> {
    let [width, _, height] = part.extent;
    let cylinder = kernel.cylinder_prim(width * 0.5, height)?;
    Ok((kernel.translate(&cylinder, [width * 0.5, width * 0.5, 0.0])?, [0.0; 3], part.extent))
}

/// 📐️ Whether a part is anything but a plain box.
fn shaped(part: &PartBox) -> bool {
    part.rise != 0.0 || part.mitre != [0.0; 2]
}

/// ✂️ The local `x` ranges of the mitred ends of a host: upright faces oblique to its axes that span its whole depth
/// and reach one of its ends.
pub fn mitred_ends(topology: &SemioBrepSnapshot, low: Point, high: Point) -> Vec<(f64, f64)> {
    let points: HashMap<&str, Point> = topology.vertices.iter().map(|vertex| (vertex.id.as_str(), [vertex.point.x, vertex.point.y, vertex.point.z])).collect();
    let edges: HashMap<&str, [&str; 2]> = topology.edges.iter().map(|edge| (edge.id.as_str(), [edge.start_vertex.as_str(), edge.end_vertex.as_str()])).collect();
    let loops: HashMap<&str, _> = topology.loops.iter().map(|ring| (ring.id.as_str(), &ring.edges)).collect();
    topology
        .faces
        .iter()
        .filter_map(|face| {
            let corners: Vec<Point> = loops.get(face.outer_loop.as_str())?.iter().filter_map(|used| edges.get(used.edge.as_str())).flatten().filter_map(|id| points.get(id).copied()).collect();
            let first = *corners.first()?;
            let farthest = corners.iter().map(|corner| sub(*corner, first)).max_by(|a, b| norm(*a).total_cmp(&norm(*b)))?;
            let normal = unit(corners.iter().map(|corner| cross(farthest, sub(*corner, first))).max_by(|a, b| norm(*a).total_cmp(&norm(*b)))?)?;
            let flat = corners.iter().all(|corner| dot(sub(*corner, first), normal).abs() <= FLUSH);
            let oblique = normal[2].abs() <= FLUSH && normal[0].abs() > FLUSH && normal[1].abs() > FLUSH;
            let range = |axis: usize| corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(from, to), corner| (from.min(corner[axis]), to.max(corner[axis])));
            let ((from, to), (near, far)) = (range(0), range(1));
            let spans = near <= low[1] + FLUSH && far >= high[1] - FLUSH;
            let ends = from <= low[0] + FLUSH || to >= high[0] - FLUSH;
            (flat && oblique && spans && ends).then_some((from, to))
        })
        .collect()
}

fn part_objects(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>, parts: &[PartBox]) -> Result<Vec<CreatedObject>, CommitRefusal> {
    let typology = request.params.get("typology").and_then(DslValue::as_str).unwrap_or(request.typology);
    let attributes: Vec<(String, DslValue)> = request.params.get("attributes").and_then(DslValue::as_object).map(<[_]>::to_vec).unwrap_or_default();
    parts
        .iter()
        .enumerate()
        .map(|(index, part)| {
            let typology = part.typology.as_deref().unwrap_or(typology);
            let orientation = yaw_quaternion(part.yaw);
            let [width, depth, height] = part.extent;
            let kind = semio_s_artifact_cad_cad_inferences::typology_mesh_kind(typology);
            let label = match &part.label {
                Some(label) => CadObjectName::literal(label.clone()),
                None if parts.len() == 1 => request.name.clone(),
                None => request.name.with_part(u32::try_from(index + 1).unwrap_or(u32::MAX)),
            };
            if part.round || shaped(part) || kind == "cylinder" {
                if kind == "sphere" && !part.round {
                    return Err(if part.rise != 0.0 { RefusalReason::SlopeUnsupported } else { RefusalReason::MitreUnsupported }.of(typology));
                }
                let mut exact = Brep::new();
                let (solid, low, size) = if part.round { round(&mut exact, part)? } else { prism(&mut exact, part)? };
                return Ok(CreatedObject {
                    object: CadObject {
                        id: (request.next_id)("object"),
                        label,
                        typology: typology.into(),
                        visible: true,
                        locked: false,
                        origin: add(part.origin, rotate(orientation, low)),
                        orientation: Some(orientation),
                        scale: None,
                        mesh_url: None,
                        extent: Some(size),
                        solid_handle: None,
                        primitives: Vec::new(),
                        styling: Default::default(),
                    },
                    geometry: Some(topology_of(&mut exact, &[solid])),
                    attributes: attributes.clone(),
                });
            }
            let (origin, solid) = match kind {
                "sphere" => (add(part.origin, rotate(orientation, [width * 0.5, depth * 0.5, height * 0.5])), kernel.sphere_prim(width.max(depth).max(height) * 0.5)),
                _ => (part.origin, kernel.box_prim(width, depth, height)),
            };
            let solid = solid.map_err(CommitRefusal::from)?;
            Ok(CreatedObject {
                object: CadObject {
                    id: (request.next_id)("object"),
                    label,
                    typology: typology.into(),
                    visible: true,
                    locked: false,
                    origin,
                    orientation: Some(orientation),
                    scale: None,
                    mesh_url: None,
                    extent: Some(part.extent),
                    solid_handle: Some(solid.0.clone()),
                    primitives: vec![CadPrimitiveSlot { slot: "solid".into(), primitive_id: solid.0, kind: "solid".into() }],
                    styling: Default::default(),
                },
                geometry: None,
                attributes: attributes.clone(),
            })
        })
        .collect()
}

/// 📦️ The previewed boxes as objects.
pub fn parts(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let parts = raised(&request.params)?;
    if parts.is_empty() {
        return Err(RefusalReason::NothingToBuild.into());
    }
    Ok(CommitOutcome::Replace(Replacement::new(part_objects(kernel, request, &parts)?, Vec::new())))
}

/// 📒️ The openings the host records after `added` were cut; refused when one overlaps an opening already recorded or another of `added`.
fn recorded_openings(scene: &CommitScene, host_id: &str, added: &[PartBox]) -> Result<Option<Vec<Opening>>, CommitRefusal> {
    let Some((start, end, _, height)) = host_span(scene, host_id) else { return Ok(None) };
    let length = (end[0] - start[0]).hypot(end[1] - start[1]);
    if !(length > FLUSH && height > FLUSH) {
        return Ok(None);
    }
    let along = [(end[0] - start[0]) / length, (end[1] - start[1]) / length];
    let mut recorded = scene.openings.get(host_id).cloned().unwrap_or_default();
    for opening in added {
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];
        for corner in opening.corners() {
            let at = [(corner[0] - start[0]) * along[0] + (corner[1] - start[1]) * along[1], corner[2] - start[2]];
            low = [low[0].min(at[0]), low[1].min(at[1])];
            high = [high[0].max(at[0]), high[1].max(at[1])];
        }
        let next = Opening { from: (low[0] / length).clamp(0.0, 1.0), to: (high[0] / length).clamp(0.0, 1.0), sill: (low[1] / height).clamp(0.0, 1.0), head: (high[1] / height).clamp(0.0, 1.0) };
        let meets = |other: &Opening| (next.to.min(other.to) - next.from.max(other.from)) * length > 1e-6 && (next.head.min(other.head) - next.sill.max(other.sill)) * height > 1e-6;
        if recorded.iter().any(meets) {
            return Err(RefusalReason::OpeningOverlaps.of(host_id));
        }
        recorded.push(next);
    }
    Ok(Some(recorded))
}

/// 🧭️ A world solid of `object` in the object's own frame: moved back by its origin and turned back.
pub fn own_frame(kernel: &mut Brep, object: &CadObject, world: &GeometryHandle) -> Result<GeometryHandle, CommitRefusal> {
    let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let inverse = [-orientation[0], -orientation[1], -orientation[2], orientation[3]];
    let body = kernel.translate(world, sub([0.0; 3], object.origin)).map_err(CommitRefusal::from)?;
    let sine = norm([inverse[0], inverse[1], inverse[2]]);
    if sine <= f64::EPSILON {
        return Ok(body);
    }
    kernel.rotate(&body, [inverse[0] / sine, inverse[1] / sine, inverse[2] / sine], 2.0 * sine.atan2(inverse[3])).map_err(CommitRefusal::from)
}

/// 🪪️ Lets a reshaped body stand for `object`: its id, orientation, styling and visibility, at `origin` with the given extent.
pub fn own_place(object: &CadObject, origin: Point, extent: Option<Point>, created: &mut CreatedObject) {
    created.object.id.clone_from(&object.id);
    created.object.origin = origin;
    created.object.orientation = object.orientation;
    created.object.extent = extent.or(created.object.extent);
    created.object.visible = object.visible;
    created.object.locked = object.locked;
    created.object.styling.clone_from(&object.styling);
}

/// 🕳️ The host with `openings` cut out of it, followed by the hosted `parts`, as one replacement.
pub fn hosted(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let host_id = request.params.get("hostId").and_then(target_id).ok_or(RefusalReason::PickHost)?;
    let host = request.scene.object(&host_id).ok_or_else(|| RefusalReason::NotInDocument.of(&host_id))?;
    if operand_kind(host) != OperandKind::Solid {
        return Err(RefusalReason::NotSolid.of(&host_id));
    }
    let openings = boxes(request.params.get("openings"))?;
    let parts = boxes(request.params.get("parts"))?;
    if openings.is_empty() {
        if parts.is_empty() {
            return Err(RefusalReason::NothingToBuild.into());
        }
        return Ok(CommitOutcome::Replace(Replacement::new(part_objects(kernel, request, &parts)?, Vec::new())));
    }
    let recorded = recorded_openings(request.scene, &host_id, &openings)?;
    let mut cutter = Brep::new();
    let mut handles = request.scene.solids(&mut cutter, &host_id).into_iter();
    let first = handles.next().ok_or_else(|| RefusalReason::NoKernelSolid.of(&host_id))?;
    let world = handles.try_fold(first, |fused, next| cutter.fuse(&fused, &next)).map_err(CommitRefusal::from)?;
    let orientation = host.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let inverse = [-orientation[0], -orientation[1], -orientation[2], orientation[3]];
    let mut body = own_frame(&mut cutter, host, &world)?;
    let (low, high) = shape_bounds(&cutter, &body)?;
    let heading = rotate(orientation, [1.0, 0.0, 0.0]);
    let host_yaw = heading[1].atan2(heading[0]);
    let mitres = mitred_ends(&topology_of(&mut cutter, std::slice::from_ref(&body)), low, high);
    for opening in &openings {
        let (from, to) = opening.corners().iter().map(|corner| rotate(inverse, sub(*corner, host.origin))[0]).fold((f64::INFINITY, f64::NEG_INFINITY), |(from, to), x| (from.min(x), to.max(x)));
        if mitres.iter().any(|(near, far)| from < far - FLUSH && to > near + FLUSH) {
            return Err(RefusalReason::OpeningReachesMitre.of(&host_id));
        }
        let turn = opening.yaw - host_yaw;
        let at = rotate(inverse, sub(opening.origin, host.origin));
        let quarter = (turn / std::f64::consts::FRAC_PI_2).round() * std::f64::consts::FRAC_PI_2;
        let tool = if !shaped(opening) && (turn - quarter).abs() < 1e-6 {
            let (sin, cos) = turn.sin_cos();
            let corner = |x: f64, y: f64| [at[0] + x * cos - y * sin, at[1] + x * sin + y * cos];
            let [width, depth, height] = opening.extent;
            let corners = [corner(0.0, 0.0), corner(width, 0.0), corner(0.0, depth), corner(width, depth)];
            let mut from: Point = [f64::INFINITY, f64::INFINITY, at[2]];
            let mut to: Point = [f64::NEG_INFINITY, f64::NEG_INFINITY, at[2] + height];
            for [x, y] in corners {
                from = [from[0].min(x), from[1].min(y), from[2]];
                to = [to[0].max(x), to[1].max(y), to[2]];
            }
            if (0..3).any(|axis| from[axis] >= high[axis] - FLUSH || to[axis] <= low[axis] + FLUSH) {
                return Err(RefusalReason::OpeningMissesHost.into());
            }
            for axis in 0..3 {
                if from[axis] <= low[axis] + FLUSH {
                    from[axis] = low[axis] - CLEARANCE;
                }
                if to[axis] >= high[axis] - FLUSH {
                    to[axis] = high[axis] + CLEARANCE;
                }
            }
            let tool = cutter.box_prim(to[0] - from[0], to[1] - from[1], to[2] - from[2]).map_err(CommitRefusal::from)?;
            cutter.translate(&tool, from).map_err(CommitRefusal::from)?
        } else {
            let (tool, lowest, _) = prism(&mut cutter, opening)?;
            let tool = cutter.rotate(&tool, [0.0, 0.0, 1.0], turn).map_err(CommitRefusal::from)?;
            cutter.translate(&tool, add(at, rotate(yaw_quaternion(turn), lowest))).map_err(CommitRefusal::from)?
        };
        body = cutter.cut(&body, &tool).map_err(CommitRefusal::from)?;
    }
    let mut created = local_results(&mut cutter, &[body], &host.typology, &host.label, request.next_id)?;
    if created.iter().filter_map(|cut| cut.geometry.as_ref()).any(|topology| bodies(topology) > 1) {
        return Err(RefusalReason::OpeningSplitsHost.of(&host_id));
    }
    let scale = host.scale.unwrap_or([1.0; 3]);
    let extent = host.extent.map(|extent| [extent[0] * scale[0].abs(), extent[1] * scale[1].abs(), extent[2] * scale[2].abs()]);
    created.iter_mut().for_each(|cut| own_place(host, host.origin, extent, cut));
    if let Some(recorded) = recorded {
        created.iter_mut().for_each(|cut| cut.attributes.push(openings_attribute(&recorded)));
    }
    created.extend(part_objects(kernel, request, &parts)?);
    Ok(CommitOutcome::Replace(Replacement::new(created, vec![host_id])))
}
