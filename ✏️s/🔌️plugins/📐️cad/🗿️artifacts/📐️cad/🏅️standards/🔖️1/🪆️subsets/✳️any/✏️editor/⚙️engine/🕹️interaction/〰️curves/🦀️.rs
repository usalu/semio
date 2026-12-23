//! 〰️ Curve constructions and edits of the commit runner: B-splines, split and trim by a cutting plane, join, explode,
//! and the two-curve corner rounding (fillet) and bevel (chamfer). Every operand and result is an exact run of lines,
//! arcs and B-splines ([`super::wires`]); every result curve is one object.
//! @see [`super::commit_session`]

use super::{CommitRefusal, RefusalReason};
use super::scene::{add, cross, distance_between, dot, scale, sub, unit, CommitScene, Point};
use super::wires::{chain, curve_object, line_run, run_closed, run_reversed, typology_of_run, Run, CONTROL_TYPOLOGY, INTERPOLATE_TYPOLOGY, JOINT};
use super::{parse_vec3, CommitOutcome, CreatedObject, Replacement, Request};
use semio_framework_3d_brep_engine::{Brep, CurvePiece};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::CadObjectName;

const EPSILON: f64 = 1e-9;
const CUT_SAMPLES: usize = 64;

/// 🎛️ The drawn B-spline: over the control `points` with `degree`, or (`through`) the smooth curve passing all of them.
pub fn spline(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>, through: bool) -> Result<CommitOutcome, CommitRefusal> {
    let rows = request.params.get("points").and_then(DslValue::as_array).unwrap_or_default();
    let points = rows.iter().map(parse_vec3).collect::<Option<Vec<Point>>>().ok_or(RefusalReason::NothingToCommit)?;
    let closed = super::transforms::flag(request.params, "closed")?;
    let degree = if through {
        1
    } else {
        request.params.get("degree").and_then(DslValue::as_f64).filter(|degree| degree.fract() == 0.0 && (1.0..=5.0).contains(degree)).ok_or(RefusalReason::DegreeRange)? as usize
    };
    let needed = (degree + 1).max(if closed { 3 } else { 2 });
    if points.len() < needed {
        return Err(RefusalReason::CurveNeedsPoints.of(needed));
    }
    let repeated = points.windows(2).any(|pair| distance_between(pair[0], pair[1]) <= EPSILON) || (closed && distance_between(points[0], points[points.len() - 1]) <= EPSILON);
    if through && repeated {
        return Err(RefusalReason::RepeatedPoint.into());
    }
    let (curve, _) = if through { kernel.smooth_curve_sync(&points, closed)? } else { kernel.control_point_curve_sync(&points, degree, closed)? };
    let typology = if through { INTERPOLATE_TYPOLOGY } else { CONTROL_TYPOLOGY };
    let piece = kernel.spline_piece_sync(&curve)?;
    Ok(CommitOutcome::Curves(vec![curve_object(typology, request.name.clone(), &[piece], request.next_id)?]))
}

/// 🏷️ The `index`-th distinct curve name of a commit: same interaction, ordinal advanced per curve.
fn curve_name(name: &CadObjectName, index: usize) -> CadObjectName {
    match name {
        CadObjectName::Interaction { interaction_id, ordinal, .. } => CadObjectName::Interaction { interaction_id: interaction_id.clone(), ordinal: ordinal + u32::try_from(index).unwrap_or(u32::MAX), part: None },
        other => other.clone(),
    }
}

/// 〰️ Each run as one curve object typed by its geometry.
fn curve_objects(runs: &[Run], name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Result<Vec<CreatedObject>, CommitRefusal> {
    runs.iter().enumerate().map(|(index, run)| curve_object(typology_of_run(run), curve_name(name, index), run, next_id)).collect()
}

fn replaced(consumed: Vec<String>, created: Vec<CreatedObject>) -> Result<CommitOutcome, CommitRefusal> {
    if created.is_empty() {
        return Err(RefusalReason::NoCurveLeft.into());
    }
    Ok(CommitOutcome::Replace(Replacement::new(created, consumed)))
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

/// ✂️ The run cut at the global parameters `cuts` (piece index plus fraction, ascending).
fn cut(run: &[CurvePiece], cuts: &[f64]) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut current = Run::new();
    let mut cuts = cuts.iter().copied().peekable();
    for (index, piece) in run.iter().enumerate() {
        let (mut rest, mut from) = (piece.clone(), 0.0);
        while let Some(u) = cuts.peek().map(|at| at - index as f64).filter(|u| *u < 1.0 - EPSILON) {
            cuts.next();
            if u <= EPSILON {
                if !current.is_empty() {
                    runs.push(std::mem::take(&mut current));
                }
                continue;
            }
            let (head, tail) = rest.split((u - from) / (1.0 - from));
            current.push(head);
            runs.push(std::mem::take(&mut current));
            (rest, from) = (tail, u);
        }
        current.push(rest);
        if cuts.peek().is_some_and(|at| at - index as f64 <= 1.0 + EPSILON) {
            cuts.next();
            runs.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        runs.push(current);
    }
    runs
}

/// ✂️ The pieces of a run cut where it crosses the plane `(origin, normal)`, in order; one when it never crosses. A closed
/// run whose start is no crossing joins its last piece to its first.
pub fn split_run(run: &[CurvePiece], origin: Point, normal: Point) -> Vec<Run> {
    let height = |at: f64| {
        let index = (at.floor() as usize).min(run.len() - 1);
        dot(sub(run[index].point(at - index as f64), origin), normal)
    };
    let mut cuts: Vec<f64> = Vec::new();
    let (mut first, mut last): (Option<i8>, Option<(f64, i8)>) = (None, None);
    for step in 0..=run.len() * CUT_SAMPLES {
        let at = step as f64 / CUT_SAMPLES as f64;
        let here = side(height(at));
        if here == 0 {
            continue;
        }
        first.get_or_insert(here);
        if let Some((before, sign)) = last.filter(|(_, sign)| *sign != here) {
            let (mut low, mut high) = (before, at);
            for _ in 0..60 {
                let middle = 0.5 * (low + high);
                if height(middle) * f64::from(sign) > 1e-10 {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            cuts.push(if (high - high.round()).abs() < 1e-7 { high.round() } else { high });
        }
        last = Some((at, here));
    }
    let mut runs = cut(run, &cuts);
    if run_closed(run) && runs.len() > 1 && first == last.map(|(_, sign)| sign) {
        if let Some(mut tail) = runs.pop() {
            tail.append(&mut runs[0]);
            runs[0] = tail;
        }
    }
    runs
}

/// ✂️ `run` cut by every plane in turn.
pub fn split_by_planes(run: &[CurvePiece], planes: &[(Point, Point)]) -> Vec<Run> {
    planes.iter().fold(vec![run.to_vec()], |runs, (origin, normal)| runs.into_iter().flat_map(|run| split_run(&run, *origin, *normal)).collect())
}

/// ✂️ Splits every selected curve at the cutting planes; the curve is consumed, its pieces are created.
pub fn split_wires(scene: &CommitScene, targets: &[String], planes: &[(Point, Point)], name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Result<Option<(Vec<String>, Vec<CreatedObject>)>, CommitRefusal> {
    let curves = scene.runs(targets);
    if curves.is_empty() {
        return Ok(None);
    }
    let (mut consumed, mut pieces) = (Vec::new(), Vec::new());
    for (id, run) in curves {
        let cut = split_by_planes(&run, planes);
        if cut.len() < 2 {
            return Err(RefusalReason::CuttersMiss.into());
        }
        pieces.extend(cut);
        consumed.push(id);
    }
    Ok(Some((consumed, curve_objects(&pieces, name, next_id)?)))
}

/// ✂️ Trims: the curve pieces cut by the planes without the piece holding the curve's start.
pub fn trim_wires(scene: &CommitScene, targets: &[String], planes: &[(Point, Point)], name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Result<Option<(Vec<String>, Vec<CreatedObject>)>, CommitRefusal> {
    let curves = scene.runs(targets);
    if curves.is_empty() {
        return Ok(None);
    }
    let (mut consumed, mut kept) = (Vec::new(), Vec::new());
    for (id, run) in curves {
        let cut = split_by_planes(&run, planes);
        if cut.len() < 2 {
            return Err(RefusalReason::CuttersMiss.into());
        }
        kept.extend(cut.into_iter().skip(1));
        consumed.push(id);
    }
    Ok(Some((consumed, curve_objects(&kept, name, next_id)?)))
}

/// 🔗️ Joins the selected curves end to end into as few curves as their end points allow.
pub fn join_wires(scene: &CommitScene, targets: &[String], name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Result<CommitOutcome, CommitRefusal> {
    let curves = scene.runs(targets);
    if curves.len() < 2 {
        return Err(RefusalReason::JoinNeedsTwo.into());
    }
    let count = curves.len();
    let (consumed, runs): (Vec<String>, Vec<Run>) = curves.into_iter().unzip();
    let chains = chain(runs);
    if chains.len() == count {
        return Err(RefusalReason::NoSharedEnd.into());
    }
    replaced(consumed, curve_objects(&chains, name, next_id)?)
}

/// 💥️ Explodes every selected curve into one curve per segment.
pub fn explode_wires(scene: &CommitScene, targets: &[String], name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Result<Option<CommitOutcome>, CommitRefusal> {
    let curves = scene.runs(targets);
    if curves.is_empty() {
        return Ok(None);
    }
    let (consumed, runs): (Vec<String>, Vec<Run>) = curves.into_iter().unzip();
    let segments: Vec<Run> = runs.into_iter().flatten().map(|piece| vec![piece]).collect();
    replaced(consumed, curve_objects(&segments, name, next_id)?).map(Some)
}

/// 📐️ Two curves meeting at a corner: their pieces without the straight corner legs, the corner and the unit directions from it.
struct Corner {
    first: Run,
    second: Run,
    far_first: Point,
    far_second: Point,
    corner: Point,
    toward_first: Point,
    toward_second: Point,
    leg_first: f64,
    leg_second: f64,
    angle: f64,
}

/// 📐️ Where the end of `first` meets the start of `second` once both are extended along their straight end segments.
fn corner_of(first: &[CurvePiece], second: &[CurvePiece]) -> Result<Corner, CommitRefusal> {
    let orient = |run: &[CurvePiece], reversed: bool| if reversed { run_reversed(run) } else { run.to_vec() };
    let (mut a, mut b) = [(false, false), (false, true), (true, false), (true, true)]
        .into_iter()
        .map(|(ra, rb)| (orient(first, ra), orient(second, rb)))
        .min_by(|(a1, b1), (a2, b2)| distance_between(a1[a1.len() - 1].end(), b1[0].start()).total_cmp(&distance_between(a2[a2.len() - 1].end(), b2[0].start())))
        .ok_or(RefusalReason::NoCurvePair)?;
    let (Some(CurvePiece::Line { from: pa0, to: pa1 }), CurvePiece::Line { from: pb0, to: pb1 }) = (a.pop(), b.remove(0)) else { return Err(RefusalReason::CornerNeedsStraightEnds.into()) };
    let da = unit(sub(pa1, pa0)).ok_or(RefusalReason::ZeroLengthSegment)?;
    let db = unit(sub(pb1, pb0)).ok_or(RefusalReason::ZeroLengthSegment)?;
    let w0 = sub(pa0, pb0);
    let (bb, d, e) = (dot(da, db), dot(da, w0), dot(db, w0));
    let denominator = 1.0 - bb * bb;
    if denominator.abs() < 1e-12 {
        return Err(RefusalReason::CurvesParallel.into());
    }
    let s = (bb * e - d) / denominator;
    let t = (e - bb * d) / denominator;
    let on_first = add(pa0, scale(da, s));
    let on_second = add(pb0, scale(db, t));
    if distance_between(on_first, on_second) > JOINT {
        return Err(RefusalReason::CurvesNotCoplanar.into());
    }
    if s < -EPSILON || t > distance_between(pb0, pb1) + EPSILON {
        return Err(RefusalReason::CornerUnreached.into());
    }
    let corner = on_first;
    let toward_first = unit(sub(pa0, corner)).ok_or(RefusalReason::CornerOnEnd)?;
    let toward_second = unit(sub(pb1, corner)).ok_or(RefusalReason::CornerOnEnd)?;
    let angle = dot(toward_first, toward_second).clamp(-1.0, 1.0).acos();
    if angle < 1e-6 || (std::f64::consts::PI - angle) < 1e-6 {
        return Err(RefusalReason::CurvesCollinear.into());
    }
    Ok(Corner { first: a, second: b, far_first: pa0, far_second: pb1, corner, toward_first, toward_second, leg_first: distance_between(pa0, corner), leg_second: distance_between(pb1, corner), angle })
}

/// 🔘️ The corner of two curves rounded by a tangent arc (`rounded`) or bevelled by a straight segment, as one joined curve.
/// The tangent length is `radius / tan(angle / 2)` for a round (`round`) and `bevel` for a bevel; a missing size is refused
/// as `corner-size`. A size beyond the shorter leg is refused with the largest one that fits, cut to millimetres.
pub fn corner_wire(scene: &CommitScene, targets: (&[String], &[String]), round: Option<f64>, bevel: Option<f64>, name: &CadObjectName, next_id: &impl Fn(&str) -> String, rounded: bool) -> Result<CommitOutcome, CommitRefusal> {
    let first = scene.runs(targets.0).into_iter().next().ok_or_else(|| RefusalReason::NotInDocument.of(targets.0.join(", ")))?;
    let second = scene.runs(targets.1).into_iter().next().ok_or_else(|| RefusalReason::NotInDocument.of(targets.1.join(", ")))?;
    if first.0 == second.0 {
        return Err(RefusalReason::TwoDifferentCurves.into());
    }
    let corner = corner_of(&first.1, &second.1)?;
    let half = (corner.angle * 0.5).tan();
    let size = if rounded { round } else { bevel }.filter(|size| size.is_finite() && *size > 0.0).ok_or(RefusalReason::CornerSize)?;
    let tangent = if rounded { size / half } else { size };
    if tangent <= EPSILON {
        return Err(RefusalReason::CornerSize.into());
    }
    let reach = corner.leg_first.min(corner.leg_second);
    if tangent > reach + EPSILON {
        let largest = if rounded { reach * half } else { reach };
        return Err(RefusalReason::CornerTooLarge.of(format!("{:.3}", (largest * 1000.0 + 1e-6).floor() / 1000.0)));
    }
    let tangent_first = add(corner.corner, scale(corner.toward_first, tangent));
    let tangent_second = add(corner.corner, scale(corner.toward_second, tangent));
    let bridge = if rounded {
        let radius = tangent * half;
        let center = add(corner.corner, scale(unit(add(corner.toward_first, corner.toward_second)).ok_or(RefusalReason::DegenerateCorner)?, radius / (corner.angle * 0.5).sin()));
        let normal = unit(cross(sub(tangent_first, center), sub(tangent_second, center))).ok_or(RefusalReason::DegenerateCorner)?;
        CurvePiece::Arc { center, normal, from: tangent_first, sweep: std::f64::consts::PI - corner.angle }
    } else {
        CurvePiece::Line { from: tangent_first, to: tangent_second }
    };
    let joined: Run = corner.first.into_iter().chain(line_run(&[corner.far_first, tangent_first], false)).chain([bridge]).chain(line_run(&[tangent_second, corner.far_second], false)).chain(corner.second).collect();
    replaced(vec![first.0, second.0], curve_objects(&[joined], name, next_id)?)
}
