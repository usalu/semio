//! 〰️ Curve edits of the commit runner: split and trim by a cutting plane, join, explode, and the two-curve corner
//! rounding (fillet) and bevel (chamfer). Every curve is a polyline wire ([`super::scene::Wire`]); a result wire is
//! persisted as one bar per segment, exactly as a drawn polyline is.
//! @see [`super::commit_session`]

use super::scene::{add, cross, dot, scale, sub, unit, CommitScene, Point, Wire};
use super::{distance, polyline_objects, CommitOutcome, CreatedObject, Replacement};
use semio_framework_3d_brep_engine::Brep;
use semio_s_artifact_cad_cad_model::geometry::CadObjectName;

/// 〰️ What every curve an edit leaves is: a polyline, whichever edit made it.
pub const WIRE_TYPOLOGY: &str = "spatial.shape.curve.polyline";
const EPSILON: f64 = 1e-9;
const ARC_STEP: f64 = std::f64::consts::PI / 18.0;

/// 🏷️ The `index`-th distinct wire name of a commit: same interaction, ordinal advanced per wire.
fn wire_name(name: &CadObjectName, index: usize) -> CadObjectName {
    match name {
        CadObjectName::Interaction { interaction_id, ordinal, .. } => CadObjectName::Interaction { interaction_id: interaction_id.clone(), ordinal: ordinal + u32::try_from(index).unwrap_or(u32::MAX), part: None },
        other => other.clone(),
    }
}

/// 〰️ `wires` as bar objects, one wire name each, typed [`WIRE_TYPOLOGY`] (the edit's own typology names the edit, not a curve).
pub fn wire_objects(kernel: &mut Brep, _edit_typology: &str, name: &CadObjectName, wires: &[Vec<Point>], next_id: &impl Fn(&str) -> String) -> Vec<CreatedObject> {
    let mut created = Vec::new();
    for (index, points) in wires.iter().enumerate() {
        let closed = points.len() > 3 && distance(points[0], points[points.len() - 1]) <= 1e-6;
        let open: &[Point] = if closed { &points[..points.len() - 1] } else { points };
        for object in polyline_objects(kernel, WIRE_TYPOLOGY, &wire_name(name, index), open, closed, next_id) {
            created.push(CreatedObject { object, geometry: None });
        }
    }
    created
}

fn replaced(consumed: &[Wire], created: Vec<CreatedObject>) -> Result<CommitOutcome, String> {
    if created.is_empty() {
        return Err("the edit left no curve".into());
    }
    Ok(CommitOutcome::Replace(Replacement::new(created, consumed.iter().flat_map(|wire| wire.ids.iter().cloned()).collect())))
}

fn side(value: f64) -> i8 {
    if value > 1e-7 {
        1
    } else if value < -1e-7 {
        -1
    } else {
        0
    }
}

/// ✂️ The pieces of the polyline `points` cut where it crosses the plane `(origin, normal)`, in order; one piece when it never crosses.
pub fn split_polyline(points: &[Point], origin: Point, normal: Point) -> Vec<Vec<Point>> {
    let signed: Vec<f64> = points.iter().map(|point| dot(sub(*point, origin), normal)).collect();
    let mut pieces = Vec::new();
    let mut current = vec![points[0]];
    for index in 1..points.len() {
        let (a, b) = (points[index - 1], points[index]);
        let (sa, sb) = (side(signed[index - 1]), side(signed[index]));
        if sa * sb == -1 {
            let t = signed[index - 1] / (signed[index - 1] - signed[index]);
            let crossing = add(a, scale(sub(b, a), t));
            current.push(crossing);
            pieces.push(std::mem::take(&mut current));
            current = vec![crossing, b];
            continue;
        }
        current.push(b);
        if sb == 0 && index + 1 < points.len() {
            let before = signed[..index].iter().rev().map(|value| side(*value)).find(|s| *s != 0).unwrap_or(0);
            let after = signed[index + 1..].iter().map(|value| side(*value)).find(|s| *s != 0).unwrap_or(0);
            if before * after == -1 {
                pieces.push(std::mem::take(&mut current));
                current = vec![b];
            }
        }
    }
    pieces.push(current);
    pieces
}

/// ✂️ `points` cut by every plane in turn.
pub fn split_by_planes(points: &[Point], planes: &[(Point, Point)]) -> Vec<Vec<Point>> {
    planes.iter().fold(vec![points.to_vec()], |pieces, (origin, normal)| pieces.into_iter().flat_map(|piece| split_polyline(&piece, *origin, *normal)).collect())
}

/// ✂️ Splits every selected wire at the cutting planes; the wire is consumed, its pieces are created.
pub fn split_wires(kernel: &mut Brep, scene: &CommitScene, targets: &[String], planes: &[(Point, Point)], typology: &str, name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Result<Option<(Vec<Wire>, Vec<CreatedObject>)>, String> {
    let wires = scene.wires(targets);
    if wires.is_empty() {
        return Ok(None);
    }
    let mut consumed = Vec::new();
    let mut pieces: Vec<Vec<Point>> = Vec::new();
    for wire in wires {
        let cut = split_by_planes(&wire.points, planes);
        if cut.len() < 2 {
            return Err("the cutters do not cross the curve".into());
        }
        pieces.extend(cut);
        consumed.push(wire);
    }
    Ok(Some((consumed, wire_objects(kernel, typology, name, &pieces, next_id))))
}

/// ✂️ Trims: the wire pieces cut by the planes without the piece holding the wire's start.
pub fn trim_wires(kernel: &mut Brep, scene: &CommitScene, targets: &[String], planes: &[(Point, Point)], typology: &str, name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Result<Option<CommitOutcome>, String> {
    let wires = scene.wires(targets);
    if wires.is_empty() {
        return Ok(None);
    }
    let mut kept: Vec<Vec<Point>> = Vec::new();
    for wire in &wires {
        let cut = split_by_planes(&wire.points, planes);
        if cut.len() < 2 {
            return Err("the cutters do not cross the curve".into());
        }
        kept.extend(cut.into_iter().skip(1));
    }
    replaced(&wires, wire_objects(kernel, typology, name, &kept, next_id)).map(Some)
}

/// 🔗️ Joins the selected curves end to end into as few wires as their end points allow.
pub fn join_wires(kernel: &mut Brep, scene: &CommitScene, targets: &[String], typology: &str, name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Result<CommitOutcome, String> {
    let wires = scene.wires(targets);
    if wires.len() < 2 {
        return Err("join needs at least two curves".into());
    }
    let mut chains: Vec<Vec<Point>> = wires.iter().map(|wire| wire.points.clone()).collect();
    loop {
        let mut merged = false;
        'search: for i in 0..chains.len() {
            for j in i + 1..chains.len() {
                if let Some(chain) = chain_polylines(&chains[i], &chains[j]) {
                    chains[i] = chain;
                    chains.remove(j);
                    merged = true;
                    break 'search;
                }
            }
        }
        if !merged {
            break;
        }
    }
    if chains.len() == wires.len() {
        return Err("the curves share no end point".into());
    }
    replaced(&wires, wire_objects(kernel, typology, name, &chains, next_id))
}

fn chain_polylines(a: &[Point], b: &[Point]) -> Option<Vec<Point>> {
    let near = |p: Point, q: Point| distance(p, q) <= 1e-6;
    let (a_first, a_last, b_first, b_last) = (a[0], a[a.len() - 1], b[0], b[b.len() - 1]);
    let reversed = |points: &[Point]| points.iter().rev().copied().collect::<Vec<_>>();
    let (head, tail) = if near(a_last, b_first) {
        (a.to_vec(), b.to_vec())
    } else if near(a_last, b_last) {
        (a.to_vec(), reversed(b))
    } else if near(a_first, b_last) {
        (b.to_vec(), a.to_vec())
    } else if near(a_first, b_first) {
        (reversed(b), a.to_vec())
    } else {
        return None;
    };
    Some(head.into_iter().chain(tail.into_iter().skip(1)).collect())
}

/// 💥️ Explodes every selected wire into one wire per segment.
pub fn explode_wires(kernel: &mut Brep, scene: &CommitScene, targets: &[String], typology: &str, name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Result<Option<CommitOutcome>, String> {
    let wires = scene.wires(targets);
    if wires.is_empty() {
        return Ok(None);
    }
    let segments: Vec<Vec<Point>> = wires.iter().flat_map(|wire| wire.points.windows(2).map(|pair| pair.to_vec())).collect();
    replaced(&wires, wire_objects(kernel, typology, name, &segments, next_id)).map(Some)
}

/// 📐️ Two curves meeting at a corner: their bodies without the corner leg, the corner and the unit directions from it.
struct Corner {
    first: Vec<Point>,
    second: Vec<Point>,
    corner: Point,
    toward_first: Point,
    toward_second: Point,
    leg_first: f64,
    leg_second: f64,
    angle: f64,
}

/// 📐️ Where the end of `first` meets the start of `second` once both are extended along their end segments.
fn corner_of(first: &Wire, second: &Wire) -> Result<Corner, String> {
    let orient = |wire: &Wire, reversed: bool| if reversed { wire.points.iter().rev().copied().collect::<Vec<_>>() } else { wire.points.clone() };
    let (a, b) = [(false, false), (false, true), (true, false), (true, true)]
        .into_iter()
        .map(|(ra, rb)| (orient(first, ra), orient(second, rb)))
        .min_by(|(a1, b1), (a2, b2)| distance(a1[a1.len() - 1], b1[0]).total_cmp(&distance(a2[a2.len() - 1], b2[0])))
        .ok_or("no curve pair")?;
    let (pa0, pa1) = (a[a.len() - 2], a[a.len() - 1]);
    let (pb0, pb1) = (b[0], b[1]);
    let da = unit(sub(pa1, pa0)).ok_or("the first curve ends in a zero-length segment")?;
    let db = unit(sub(pb1, pb0)).ok_or("the second curve starts with a zero-length segment")?;
    let w0 = sub(pa0, pb0);
    let (bb, d, e) = (dot(da, db), dot(da, w0), dot(db, w0));
    let denominator = 1.0 - bb * bb;
    if denominator.abs() < 1e-12 {
        return Err("the curves are parallel".into());
    }
    let s = (bb * e - d) / denominator;
    let t = (e - bb * d) / denominator;
    let on_first = add(pa0, scale(da, s));
    let on_second = add(pb0, scale(db, t));
    if distance(on_first, on_second) > 1e-6 {
        return Err("the curves are not coplanar".into());
    }
    if s < -1e-9 || t > distance(pb0, pb1) + 1e-9 {
        return Err("the curves do not reach the corner from their near ends".into());
    }
    let corner = on_first;
    let toward_first = unit(sub(pa0, corner)).ok_or("the corner lies on the first curve's start")?;
    let toward_second = unit(sub(pb1, corner)).ok_or("the corner lies on the second curve's end")?;
    let angle = dot(toward_first, toward_second).clamp(-1.0, 1.0).acos();
    if angle < 1e-6 || (std::f64::consts::PI - angle) < 1e-6 {
        return Err("the curves are collinear".into());
    }
    Ok(Corner { first: a[..a.len() - 1].to_vec(), second: b[1..].to_vec(), corner, toward_first, toward_second, leg_first: distance(pa0, corner), leg_second: distance(pb1, corner), angle })
}

fn dedupe(points: Vec<Point>) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::with_capacity(points.len());
    for point in points {
        if out.last().is_none_or(|last| distance(*last, point) > 1e-9) {
            out.push(point);
        }
    }
    out
}

/// 🔘️ The corner of two curves rounded by a tangent arc (`round`) or bevelled by a straight segment, as one joined wire.
/// The tangent length is `radius / tan(angle / 2)` for a round (`radius` context value) and `distance` for a bevel;
/// each defaults to half of the shorter corner leg.
pub fn corner_wire(kernel: &mut Brep, scene: &CommitScene, targets: (&[String], &[String]), round: Option<f64>, bevel: Option<f64>, typology: &str, name: &CadObjectName, next_id: &impl Fn(&str) -> String, rounded: bool) -> Result<CommitOutcome, String> {
    let first = scene.wires(targets.0).into_iter().next().ok_or("the first curve is not in the document")?;
    let second = scene.wires(targets.1).into_iter().next().ok_or("the second curve is not in the document")?;
    if first.ids == second.ids {
        return Err("the corner needs two different curves".into());
    }
    let corner = corner_of(&first, &second)?;
    let half = (corner.angle * 0.5).tan();
    let tangent = if rounded { round.map_or(corner.leg_first.min(corner.leg_second) * 0.5, |radius| radius / half) } else { bevel.unwrap_or(corner.leg_first.min(corner.leg_second) * 0.5) };
    if tangent <= EPSILON || tangent > corner.leg_first + 1e-9 || tangent > corner.leg_second + 1e-9 {
        return Err("the corner size exceeds the curves".into());
    }
    let tangent_first = add(corner.corner, scale(corner.toward_first, tangent));
    let tangent_second = add(corner.corner, scale(corner.toward_second, tangent));
    let bridge = if rounded {
        let radius = tangent * half;
        let center = add(corner.corner, scale(unit(add(corner.toward_first, corner.toward_second)).ok_or("degenerate corner")?, radius / (corner.angle * 0.5).sin()));
        let (start, end) = (sub(tangent_first, center), sub(tangent_second, center));
        let axis = unit(cross(start, end)).ok_or("degenerate arc")?;
        let sweep = std::f64::consts::PI - corner.angle;
        let steps = (sweep / ARC_STEP - 1e-9).ceil().max(2.0) as usize;
        (0..=steps)
            .map(|step| {
                let angle = sweep * step as f64 / steps as f64;
                let (sin, cos) = angle.sin_cos();
                add(center, add(add(scale(start, cos), scale(cross(axis, start), sin)), scale(axis, dot(axis, start) * (1.0 - cos))))
            })
            .collect::<Vec<_>>()
    } else {
        vec![tangent_first, tangent_second]
    };
    let joined = dedupe(corner.first.into_iter().chain(bridge).chain(corner.second).collect());
    replaced(&[first, second], wire_objects(kernel, typology, name, &[joined], next_id))
}
