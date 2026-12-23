//! 🌀️ Surface and solid construction from curves of the commit runner: lofts, one- and two-rail sweeps, network
//! patches, curve and wire extrusion, and surface offsets — computed by the framework brep kernel from the polylines
//! the document persists, and persisted as exact topology.
//! @see [`super::commit_session`]

use super::{CommitRefusal, RefusalReason};
use super::quantities::outline_normal;
use super::results::{derived_results, Replacement};
use super::scene::{add, cross, distance_between, dot, norm, scale, sub, unit, Point};
use super::transforms::flag;
use super::wires::{chain, record_edges, run_closed, run_reversed, sampled, Run, JOINT};
use super::{context_ids, parse_vec3, target_id, CommitOutcome, Request};
use semio_framework_value::DslValue;
use semio_framework_3d_brep_engine::{Brep, BrepKernel, CurvePiece, GeometryHandle};

/// ✂️ A closed curve of one piece as two halves, so that every construction sees a ring of edges.
fn halved(run: &[CurvePiece]) -> Run {
    match run {
        [piece] if run_closed(run) => {
            let (head, tail) = piece.split(0.5);
            vec![head, tail]
        }
        _ => run.to_vec(),
    }
}

/// 🟦️ The planar face a closed curve bounds in whatever plane it lies, from its exact edges.
fn face_handle(kernel: &mut Brep, run: &[CurvePiece]) -> Result<GeometryHandle, CommitRefusal> {
    if !run_closed(run) {
        return Err(RefusalReason::FaceNeedsClosedCurve.into());
    }
    let wire = kernel.curve_wire_sync(&halved(run))?;
    kernel.face_from_wire_sync(&wire).map_err(CommitRefusal::from)
}

fn created(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>, shape: GeometryHandle, consumed: Vec<String>) -> Result<CommitOutcome, CommitRefusal> {
    let results = derived_results(kernel, &[shape], request.typology, request.name, request.next_id)?;
    Ok(CommitOutcome::Replace(Replacement::new(results, consumed)))
}

/// 🧾️ The one curve of the wire record parameter `key`.
fn record(request: &Request<'_, impl Fn(&str) -> String>, key: &str) -> Result<Run, CommitRefusal> {
    request.scene.record_run(request.params.get(key).ok_or(RefusalReason::SelectCurve)?)
}

fn records<'a>(request: &'a Request<'_, impl Fn(&str) -> String>, key: &str) -> Result<&'a [DslValue], CommitRefusal> {
    request.params.get(key).and_then(DslValue::as_array).ok_or_else(|| RefusalReason::NotAWireRecord.into())
}

/// 🎢️ Lofts a solid through the `sections` in order — `ruled` or smooth, `closed` back into the first; the curves stay.
pub fn loft(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let runs = records(request, "sections")?.iter().map(|section| request.scene.record_run(section)).collect::<Result<Vec<_>, _>>()?;
    let (closed, smooth) = (flag(request.params, "closed")?, !flag(request.params, "ruled")?);
    if runs.len() < 2 {
        return Err(RefusalReason::LoftNeedsTwoCurves.into());
    }
    if closed && runs.len() < 3 {
        return Err(RefusalReason::ClosedLoftNeedsThree.into());
    }
    if runs.iter().any(|run| !run_closed(run)) {
        return Err(RefusalReason::LoftNeedsClosedCurves.into());
    }
    if runs.iter().any(|run| run.len() != runs[0].len()) {
        return Err(RefusalReason::LoftSectionsDiffer.into());
    }
    let profiles = runs.iter().map(|run| face_handle(kernel, run)).collect::<Result<Vec<_>, _>>()?;
    let shape = if closed { kernel.loft_ring_sync(&profiles, smooth) } else { kernel.loft(&profiles, smooth) }.map_err(CommitRefusal::from)?;
    created(kernel, request, shape, Vec::new())
}

/// 📍️ Whether `point` lies on the cross section: inside its box and, for a planar closed one, in its plane.
fn touches(section: &[CurvePiece], point: Point) -> bool {
    let points = sampled(section);
    let inside = (0..3).all(|axis| {
        let (low, high) = points.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), at| (low.min(at[axis]), high.max(at[axis])));
        point[axis] >= low - JOINT && point[axis] <= high + JOINT
    });
    let normal = run_closed(section).then(|| unit(points.windows(2).fold([0.0; 3], |sum, pair| add(sum, cross(sub(pair[0], points[0]), sub(pair[1], points[0])))))).flatten();
    inside && normal.is_none_or(|normal| dot(sub(point, points[0]), normal).abs() <= JOINT)
}

/// ⭕️ Centre, unit axis and radius of a rail that is one full circle.
fn full_circle(rail: &[CurvePiece]) -> Option<(Point, Point, f64)> {
    match rail {
        [piece @ CurvePiece::Arc { center, normal, sweep, .. }] if (sweep - std::f64::consts::TAU).abs() <= JOINT => Some((*center, unit(*normal)?, piece.radius()?)),
        _ => None,
    }
}

/// 🍩️ Whether the section can revolve about the circle's axis: straight or circular edges in one plane through the axis,
/// on one side of it, no arc's circle cut by it, and touching the rail.
fn meridian(section: &[CurvePiece], (center, axis, radius): (Point, Point, f64)) -> Result<(), CommitRefusal> {
    let points = sampled(section);
    let outward = |point: Point| {
        let arm = sub(point, center);
        sub(arm, scale(axis, dot(arm, axis)))
    };
    let middle = scale(points.iter().fold([0.0; 3], |sum, point| add(sum, outward(*point))), 1.0 / points.len() as f64);
    let toward = unit(middle).ok_or(RefusalReason::SweepCircleRail)?;
    let aside = cross(axis, toward);
    let flat = points.iter().all(|point| dot(sub(*point, center), aside).abs() <= JOINT && dot(outward(*point), toward) >= -JOINT);
    let exact = section.iter().all(|piece| match piece {
        CurvePiece::Line { .. } => true,
        CurvePiece::Arc { center: hub, normal, .. } => {
            let reach = dot(outward(*hub), toward);
            unit(*normal).is_some_and(|normal| norm(cross(normal, aside)) <= JOINT) && (reach.abs() <= JOINT || piece.radius().is_some_and(|size| reach > size + JOINT))
        }
        CurvePiece::Spline { .. } => false,
    });
    if !flat || !exact {
        return Err(RefusalReason::SweepCircleRail.into());
    }
    if !touches(section, add(center, scale(toward, radius))) {
        return Err(RefusalReason::SectionOffRail.into());
    }
    Ok(())
}

/// 🚧️ The section the kernel can sweep exactly along an open rail: along one straight rail an arc the rail is not square to
/// becomes the B-spline of the same circle, along one circular rail the section lies in the rail's meridian plane, and
/// along every other path no arcs are swept.
fn sweepable(section: Run, rail: &[CurvePiece], guided: bool) -> Result<Run, CommitRefusal> {
    let arcs = section.iter().any(|piece| matches!(piece, CurvePiece::Arc { .. }));
    match rail {
        [CurvePiece::Line { from, to }] if !guided => {
            let along = unit(sub(*to, *from)).unwrap_or([0.0; 3]);
            section
                .into_iter()
                .map(|piece| match &piece {
                    CurvePiece::Arc { normal, .. } => match unit(*normal) {
                        Some(normal) if norm(cross(normal, along)) <= JOINT => Ok(piece),
                        Some(normal) if dot(normal, along).abs() > JOINT => piece.as_spline().ok_or_else(|| RefusalReason::SweepCurvedSection.into()),
                        _ => Err(RefusalReason::SweepCurvedSection.into()),
                    },
                    _ => Ok(piece),
                })
                .collect()
        }
        [piece @ CurvePiece::Arc { center, normal, .. }] if !guided => {
            meridian(&section, (*center, unit(*normal).ok_or(RefusalReason::SweepCircleRail)?, piece.radius().ok_or(RefusalReason::SweepCircleRail)?))?;
            Ok(section)
        }
        _ if arcs => Err(RefusalReason::SweepCurvedSection.into()),
        _ => Ok(section),
    }
}

/// 🛤️ The single closed cross section and the rail turned so that it starts at the section; a full circle without a
/// guide takes the section anywhere along it.
fn section_and_rail(request: &Request<'_, impl Fn(&str) -> String>, rail: &str, guided: bool) -> Result<(Run, Run), CommitRefusal> {
    let rail = record(request, rail)?;
    let [section] = records(request, "sections")? else { return Err(RefusalReason::SweepOneSection.into()) };
    let section = request.scene.record_run(section)?;
    if !run_closed(&section) {
        return Err(RefusalReason::FaceNeedsClosedCurve.into());
    }
    if run_closed(&rail) {
        let circle = full_circle(&rail).filter(|_| !guided).ok_or(RefusalReason::SweepClosedRail)?;
        meridian(&section, circle)?;
        return Ok((section, rail));
    }
    let rail = if touches(&section, rail[0].start()) {
        rail
    } else if touches(&section, rail[rail.len() - 1].end()) {
        run_reversed(&rail)
    } else {
        return Err(RefusalReason::SectionOffRail.into());
    };
    Ok((sweepable(section, &rail, guided)?, rail))
}

/// 🌀️ Sweeps the cross section along the rail.
pub fn sweep1(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let (section, rail) = section_and_rail(request, "rail", false)?;
    let path = kernel.curve_wire_sync(&rail)?;
    let profile = face_handle(kernel, &section)?;
    let shape = kernel.sweep(&profile, &path).map_err(CommitRefusal::from)?;
    created(kernel, request, shape, Vec::new())
}

/// 🌪️ Sweeps the cross section along the first rail, steered by the second rail, which runs the same way.
pub fn sweep2(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let (section, rail) = section_and_rail(request, "railA", true)?;
    let mut guide = record(request, "railB")?;
    if distance_between(guide[guide.len() - 1].end(), rail[0].start()) < distance_between(guide[0].start(), rail[0].start()) {
        guide = run_reversed(&guide);
    }
    let (path, guide) = (kernel.curve_wire_sync(&rail)?, kernel.curve_wire_sync(&guide)?);
    let profile = face_handle(kernel, &section)?;
    let shape = kernel.pipe(&profile, &path, Some(&guide)).map_err(CommitRefusal::from)?;
    created(kernel, request, shape, Vec::new())
}

/// 🔃️ The boundary curves as one closed ring, each turned to continue from the one before.
fn ring(mut boundaries: Vec<Run>) -> Result<Vec<Run>, CommitRefusal> {
    let mut ring = vec![boundaries.remove(0)];
    while !boundaries.is_empty() {
        let end = ring[ring.len() - 1][ring[ring.len() - 1].len() - 1].end();
        let next = boundaries.iter().position(|run| distance_between(run[0].start(), end) <= JOINT || distance_between(run[run.len() - 1].end(), end) <= JOINT).ok_or(RefusalReason::CurvesNotClosed)?;
        let run = boundaries.remove(next);
        ring.push(if distance_between(run[0].start(), end) <= JOINT { run } else { run_reversed(&run) });
    }
    let joined: Run = ring.iter().flatten().cloned().collect();
    if !run_closed(&joined) || chain(vec![joined]).len() != 1 {
        return Err(RefusalReason::CurvesNotClosed.into());
    }
    Ok(ring)
}

/// 📐️ The four sides of a ring of four or more curves: with more than four, the four sharpest joints are the corners and
/// the curves between two corners are one side.
fn sides(ring: Vec<Run>) -> Result<[Vec<Point>; 4], CommitRefusal> {
    let lines: Vec<Vec<Point>> = ring.iter().map(|run| sampled(run)).collect();
    let count = lines.len();
    let turn = |at: usize| {
        let (before, after) = (&lines[(at + count - 1) % count], &lines[at]);
        match (unit(sub(before[before.len() - 1], before[before.len() - 2])), unit(sub(after[1], after[0]))) {
            (Some(into), Some(out)) => dot(into, out).clamp(-1.0, 1.0).acos(),
            _ => 0.0,
        }
    };
    let mut joints: Vec<(usize, f64)> = (0..count).map(|at| (at, turn(at))).collect();
    joints.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    if count > 4 && joints[3].1 - joints[4].1 < 1e-6 {
        return Err(RefusalReason::NetworkCornersAmbiguous.into());
    }
    let mut corners: Vec<usize> = joints.iter().take(4).map(|joint| joint.0).collect();
    corners.sort_unstable();
    Ok(std::array::from_fn(|side| {
        let (from, to) = (corners[side], corners[(side + 1) % 4]);
        let mut points: Vec<Point> = Vec::new();
        for step in 0..(to + count - from) % count {
            let skip = usize::from(!points.is_empty());
            points.extend(lines[(from + step) % count].iter().skip(skip).copied());
        }
        points
    }))
}

/// 🕸️ A Coons patch over a closed ring of four or more boundary curves, one record per picked curve.
pub fn network(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let mut ids: Vec<String> = Vec::new();
    for curve in records(request, "curves")? {
        ids.extend(record_edges(curve)?);
    }
    let boundaries: Vec<Run> = request.scene.runs(&ids).into_iter().map(|(_, run)| run).collect();
    if boundaries.len() < 4 {
        return Err(RefusalReason::NetworkNeedsFourCurves.of(boundaries.len()));
    }
    let [bottom, right, top, left] = sides(ring(boundaries)?)?;
    let reversed = |points: Vec<Point>| points.into_iter().rev().collect::<Vec<_>>();
    let shape = coons_shell(kernel, &[bottom, right, reversed(top), reversed(left)])?;
    created(kernel, request, shape, Vec::new())
}

/// 🧱️ Extrudes a closed curve by `distance` along the unit vector `direction` into a solid; `bothSides` extrudes that far
/// each way from the curve.
pub fn extrude_wire_to_solid(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let wire_id = request.params.get("wireId").and_then(target_id).ok_or(RefusalReason::SelectClosedCurve)?;
    let run = request.scene.curve_run(&wire_id).ok_or(RefusalReason::SelectClosedCurve)?;
    let signed = request.params.get("distance").and_then(|value| value.as_f64()).filter(|distance| distance.is_finite() && *distance != 0.0).ok_or(RefusalReason::ZeroDistance)?;
    let committed = request.params.get("direction").and_then(parse_vec3).filter(|direction| (norm(*direction) - 1.0).abs() <= 1e-6).and_then(unit).ok_or(RefusalReason::InvalidDirection)?;
    let (direction, mut distance) = (scale(committed, signed.signum()), signed.abs());
    if outline_normal(request.scene, &wire_id).is_some_and(|normal| dot(normal, direction).abs() <= 1e-9) {
        return Err(RefusalReason::ExtrudeUpright.into());
    }
    let mut face = face_handle(kernel, &run)?;
    if flag(request.params, "bothSides")? {
        face = kernel.translate(&face, scale(direction, -distance)).map_err(CommitRefusal::from)?;
        distance *= 2.0;
    }
    let shape = kernel.extrude(&face, direction, distance).map_err(CommitRefusal::from)?;
    created(kernel, request, shape, Vec::new())
}

/// 🚀️ Extrudes each selected curve by the signed `distance` along `direction` into an exact surface; the curves stay.
pub fn extrude_curves(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let curves = request.scene.runs(&context_ids(request.context, "curves"));
    if curves.is_empty() {
        return Err(RefusalReason::SelectCurve.into());
    }
    let distance = request.context.get("distance").and_then(|value| value.as_f64()).filter(|distance| distance.is_finite() && *distance != 0.0).ok_or(RefusalReason::ZeroDistance)?;
    let direction = match request.context.get("direction") {
        Some(direction) => parse_vec3(direction).and_then(unit).ok_or(RefusalReason::InvalidDirection)?,
        None => [0.0, 0.0, 1.0],
    };
    let mut sheets = Vec::new();
    for (index, (id, run)) in curves.iter().enumerate() {
        let mut kernel = Brep::new();
        let offset = scale(direction, distance);
        let against = outline_normal(request.scene, id).is_some_and(|normal| dot(normal, offset) < 0.0);
        let mut wire = kernel.curve_wire_sync(run)?;
        if against {
            wire = kernel.translate(&wire, offset).map_err(CommitRefusal::from)?;
        }
        let shape = kernel.extrude_wire_sheet_sync(&wire, if against { scale(offset, -1.0) } else { offset })?;
        let name = request.name.with_part(u32::try_from(index + 1).unwrap_or(u32::MAX));
        sheets.extend(derived_results(&mut kernel, &[shape], request.typology, if curves.len() == 1 { request.name } else { &name }, request.next_id)?);
    }
    Ok(CommitOutcome::Replace(Replacement::new(sheets, Vec::new())))
}

/// 🧭️ Offsets each picked plane or face by `distance` along its normal, with `bothSides` also against it; they stay.
pub fn offset_surfaces(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let ids = request.params.get("faceIds").and_then(|value| value.as_array()).map(|ids| ids.iter().filter_map(|id| id.as_str().map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default();
    let distance = request.params.get("distance").and_then(|value| value.as_f64()).filter(|distance| distance.is_finite() && *distance != 0.0).ok_or(RefusalReason::OffsetDistance)?;
    let distances = if flag(request.params, "bothSides")? { vec![distance, -distance] } else { vec![distance] };
    if ids.is_empty() {
        return Err(RefusalReason::SelectSurface.into());
    }
    let mut sheets = Vec::new();
    for (index, (id, distance)) in ids.iter().flat_map(|id| distances.iter().map(move |distance| (id, *distance))).enumerate() {
        let mut kernel = Brep::new();
        let face = request.scene.face_operand(&mut kernel, id)?;
        let shape = kernel.offset_face(&face, distance).map_err(CommitRefusal::from)?;
        let name = request.name.with_part(u32::try_from(index + 1).unwrap_or(u32::MAX));
        sheets.extend(derived_results(&mut kernel, &[shape], request.typology, if ids.len() * distances.len() == 1 { request.name } else { &name }, request.next_id)?);
    }
    Ok(CommitOutcome::Replace(Replacement::new(sheets, Vec::new())))
}

/// 📏️ The point at fraction `t` of a polyline's length.
fn along(points: &[Point], t: f64) -> Point {
    let lengths: Vec<f64> = points.windows(2).map(|pair| super::distance(pair[0], pair[1])).collect();
    let mut remaining = t.clamp(0.0, 1.0) * lengths.iter().sum::<f64>();
    for (pair, length) in points.windows(2).zip(lengths) {
        if remaining <= length || length <= 0.0 {
            let k = if length > 0.0 { remaining / length } else { 0.0 };
            return add(pair[0], scale(sub(pair[1], pair[0]), k));
        }
        remaining -= length;
    }
    points[points.len() - 1]
}

/// 🕸️ The bilinearly blended Coons patch over `[bottom, right, top, left]` boundaries (bottom and top run along u, left and
/// right along v), as a shell of planar triangles sewn over an 8×8 grid — exact on planar patches, the kernel's face
/// constructors being planar.
fn coons_shell(kernel: &mut Brep, boundaries: &[Vec<Point>]) -> Result<GeometryHandle, CommitRefusal> {
    const GRID: usize = 8;
    let (bottom, right, top, left) = (&boundaries[0], &boundaries[1], &boundaries[2], &boundaries[3]);
    let corner = |u: f64, v: f64| add(add(scale(bottom[0], (1.0 - u) * (1.0 - v)), scale(bottom[bottom.len() - 1], u * (1.0 - v))), add(scale(top[0], (1.0 - u) * v), scale(top[top.len() - 1], u * v)));
    let patch = |u: f64, v: f64| {
        let ruled = add(scale(along(bottom, u), 1.0 - v), scale(along(top, u), v));
        let sides = add(scale(along(left, v), 1.0 - u), scale(along(right, v), u));
        sub(add(ruled, sides), corner(u, v))
    };
    let grid: Vec<Vec<Point>> = (0..=GRID).map(|j| (0..=GRID).map(|i| patch(i as f64 / GRID as f64, j as f64 / GRID as f64)).collect()).collect();
    let mut faces = Vec::new();
    for j in 0..GRID {
        for i in 0..GRID {
            let (a, b, c, d) = (grid[j][i], grid[j][i + 1], grid[j + 1][i + 1], grid[j + 1][i]);
            for triangle in [[a, b, c], [a, c, d]] {
                faces.push(kernel.planar_face_from_points(&triangle).map_err(CommitRefusal::from)?);
            }
        }
    }
    kernel.sew_faces(&faces, 1e-6).map_err(CommitRefusal::from)
}
