//! ✂️ Curve editing: offset, trim, extend, fillet, chamfer, join, break and reverse on lines, arcs, circles and lightweight polylines.

use super::create::{polyline_body, xyz, z_axis};
use super::geometry::{angle, carrier_intersections, distance, intersections, nearest, turn, Piece, Point, EPSILON};
use super::modify::{duplicate, facing, plane, world};
use super::*;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::*;
use std::f64::consts::{PI, TAU};

//#region 🔖️Curves
/// 〰️ The plane shape of an editable entity, in world coordinates.
#[derive(Clone, Debug)]
pub(crate) enum Curve {
    Line(Piece),
    Arc { center: Point, radius: f64, start: f64, sweep: f64 },
    Circle { center: Point, radius: f64 },
    Path { pieces: Vec<Piece>, closed: bool },
}

impl Curve {
    pub fn read(body: &DwgEntityBody) -> Result<Self, DwgEditFault> {
        Ok(match body {
            DwgEntityBody::Line(line) => Self::Line(Piece::line(plane(&line.start), plane(&line.end))),
            DwgEntityBody::Circle(circle) => Self::Circle { center: world(&circle.extrusion, &circle.center)?, radius: circle.radius },
            DwgEntityBody::Arc(arc) => {
                let sweep = geometry::sweep(arc.start_angle, arc.end_angle);
                let center = world(&arc.extrusion, &arc.center)?;
                let start = if facing(&arc.extrusion)? < 0.0 { PI - arc.end_angle } else { arc.start_angle };
                Self::Arc { center, radius: arc.radius, start: turn(start), sweep }
            }
            DwgEntityBody::LwPolyline(polyline) => {
                let sign = facing(&polyline.extrusion)?;
                let count = polyline.vertices.len();
                let point = |index: usize| {
                    let [x, y] = plane(&polyline.vertices[index % count].point);
                    [x * sign, y]
                };
                let segments = if polyline.closed { count } else { count.saturating_sub(1) };
                let variable = polyline.vertices.iter().any(|vertex| vertex.start_width.unwrap_or_default() > 0.0 || vertex.end_width.unwrap_or_default() > 0.0);
                let constant = polyline.constant_width.unwrap_or_default();
                let width = |index: usize| if variable { [polyline.vertices[index].start_width.unwrap_or_default(), polyline.vertices[index].end_width.unwrap_or_default()] } else { [constant; 2] };
                let pieces: Vec<Piece> = (0..segments).map(|index| Piece { a: point(index), b: point(index + 1), bulge: polyline.vertices[index].bulge * sign, width: width(index) }).filter(|piece| distance(piece.a, piece.b) > EPSILON).collect();
                if pieces.is_empty() {
                    return Err(DwgEditFault::Degenerate);
                }
                Self::Path { pieces, closed: polyline.closed }
            }
            _ => return Err(DwgEditFault::Unsupported),
        })
    }

    /// 🧩️ The curve as line and arc pieces of at most half a turn each.
    pub fn pieces(&self) -> Vec<Piece> {
        let split = |center: Point, radius: f64, start: f64, sweep: f64| {
            let count = if sweep.abs() > PI { 2 } else { 1 };
            (0..count).map(|index| Piece::arc(center, radius, start + sweep * f64::from(index) / f64::from(count), sweep / f64::from(count))).collect()
        };
        match self {
            Self::Line(piece) => vec![*piece],
            Self::Arc { center, radius, start, sweep } => split(*center, *radius, *start, *sweep),
            Self::Circle { center, radius } => split(*center, *radius, 0.0, TAU),
            Self::Path { pieces, .. } => pieces.clone(),
        }
    }

    pub fn closed(&self) -> bool {
        matches!(self, Self::Circle { .. } | Self::Path { closed: true, .. })
    }

    /// 🔁️ The part of this curve running along `pieces`, as a curve of the same family.
    fn part(&self, pieces: Vec<Piece>) -> Result<Self, DwgEditFault> {
        let first = *pieces.first().ok_or(DwgEditFault::Degenerate)?;
        let last = *pieces.last().ok_or(DwgEditFault::Degenerate)?;
        Ok(match self {
            Self::Line(_) => Self::Line(Piece::line(first.a, last.b)),
            Self::Arc { center, radius, .. } | Self::Circle { center, radius } => {
                let start = angle(geometry::sub(first.a, *center));
                let sweep: f64 = pieces.iter().filter_map(|piece| piece.circle()).map(|(_, _, _, sweep)| sweep).sum();
                Self::Arc { center: *center, radius: *radius, start: turn(start), sweep }
            }
            Self::Path { .. } => Self::Path { pieces, closed: false },
        })
    }
}

fn vertices_of(pieces: &[Piece], closed: bool) -> Vec<DwgEditVertex> {
    let mut vertices: Vec<DwgEditVertex> = pieces.iter().map(|piece| DwgEditVertex { point: piece.a, bulge: piece.bulge }).collect();
    if let Some(last) = pieces.last().filter(|_| !closed) {
        vertices.push(DwgEditVertex { point: last.b, bulge: 0.0 });
    }
    vertices
}

/// ✍️ Writes a curve back into an entity object, changing its kind when the shape changed family.
pub(crate) fn write(object: &mut DwgLogicalObject, curve: &Curve) -> Result<(), DwgEditFault> {
    let body = entity_body_mut(object).ok_or(DwgEditFault::NotAnEntity)?;
    let common = body.common().clone();
    let z = |values: &[f64]| values.get(2).copied().unwrap_or_default();
    let (type_code, class_name) = match curve {
        Curve::Line(piece) => {
            let height = match body {
                DwgEntityBody::Line(line) => (z(&line.start), z(&line.end)),
                _ => (0.0, 0.0),
            };
            let (start, end) = (vec![piece.a[0], piece.a[1], height.0], vec![piece.b[0], piece.b[1], height.1]);
            match body {
                DwgEntityBody::Line(line) => (line.start, line.end) = (start, end),
                _ => *body = DwgEntityBody::Line(DwgLineEntity { common, start, end, extrusion: z_axis(), ..Default::default() }),
            }
            (19, "LINE")
        }
        Curve::Circle { center, radius } => {
            *body = DwgEntityBody::Circle(DwgCircleEntity { common, center: xyz(*center), radius: *radius, extrusion: z_axis(), ..Default::default() });
            (18, "CIRCLE")
        }
        Curve::Arc { center, radius, start, sweep } => {
            let start = if *sweep < 0.0 { start + sweep } else { *start };
            match body {
                DwgEntityBody::Arc(arc) if facing(&arc.extrusion)? < 0.0 => {
                    arc.center = vec![-center[0], center[1], z(&arc.center)];
                    arc.radius = *radius;
                    arc.start_angle = turn(PI - (start + sweep.abs()));
                    arc.end_angle = turn(PI - start);
                }
                DwgEntityBody::Arc(arc) => {
                    arc.center = vec![center[0], center[1], z(&arc.center)];
                    arc.radius = *radius;
                    arc.start_angle = turn(start);
                    arc.end_angle = turn(start + sweep.abs());
                }
                _ => *body = DwgEntityBody::Arc(DwgArcEntity { common, center: xyz(*center), radius: *radius, extrusion: z_axis(), start_angle: turn(start), end_angle: turn(start + sweep.abs()), ..Default::default() }),
            }
            (17, "ARC")
        }
        Curve::Path { pieces, closed } => {
            let vertices = vertices_of(pieces, *closed);
            let constant = pieces.first().map(|piece| piece.width[0]).filter(|width| pieces.iter().all(|piece| piece.width == [*width; 2]));
            match body {
                DwgEntityBody::LwPolyline(polyline) => {
                    let sign = facing(&polyline.extrusion)?;
                    polyline.closed = *closed;
                    polyline.vertices = vertices.iter().map(|vertex| DwgLwPolylineVertex { point: vec![vertex.point[0] * sign, vertex.point[1]], bulge: vertex.bulge * sign, ..Default::default() }).collect();
                }
                _ => *body = polyline_body(common, &vertices, *closed),
            }
            if let DwgEntityBody::LwPolyline(polyline) = body {
                polyline.constant_width = constant.filter(|width| *width > 0.0);
                if constant.is_none() {
                    for (vertex, piece) in polyline.vertices.iter_mut().zip(pieces) {
                        (vertex.start_width, vertex.end_width) = (Some(piece.width[0]), Some(piece.width[1]));
                    }
                }
            }
            (77, "LWPOLYLINE")
        }
    };
    object.type_code = type_code;
    object.class_name = class_name.into();
    Ok(())
}

/// 📍️ The parameter `piece index + local` of the point of the curve nearest to `point`.
fn locate(pieces: &[Piece], point: Point) -> f64 {
    pieces
        .iter()
        .enumerate()
        .map(|(index, piece)| {
            let (t, gap) = nearest(piece, point);
            (index as f64 + t, gap)
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0.0, |found| found.0)
}

/// 🔪️ The pieces between two parameters; `to` may run past the end of a closed curve.
fn slice(pieces: &[Piece], from: f64, to: f64) -> Vec<Piece> {
    let count = pieces.len();
    let mut out = Vec::new();
    let mut at = from;
    while at < to - 1e-9 {
        let index = (at + 1e-9).floor();
        let end = (index + 1.0).min(to);
        let piece = pieces[index as usize % count].part((at - index).max(0.0), end - index);
        if distance(piece.a, piece.b) > EPSILON {
            out.push(piece);
        }
        at = end;
    }
    out
}

fn cuts(pieces: &[Piece], cutters: &[Piece]) -> Vec<f64> {
    let mut found = Vec::new();
    for (index, piece) in pieces.iter().enumerate() {
        for cutter in cutters {
            found.extend(intersections(piece, cutter).into_iter().map(|point| index as f64 + piece.parameter(point).clamp(0.0, 1.0)));
        }
    }
    found.sort_by(f64::total_cmp);
    found.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
    found
}

/// 🧱️ The pieces of the named entities, or of every other curve of the space when none are named.
fn boundaries(draft: &Draft, target: u64, named: &[u64]) -> Result<Vec<Piece>, DwgEditFault> {
    let mut pieces = Vec::new();
    if named.is_empty() {
        for member in draft.members(draft.owner_of(target)?)? {
            if member == target {
                continue;
            }
            if let Some(Ok(curve)) = draft.get(member).and_then(entity_body).map(Curve::read) {
                pieces.extend(curve.pieces());
            }
        }
    } else {
        for handle in named.iter().filter(|handle| **handle != target) {
            pieces.extend(Curve::read(draft.entity(*handle)?)?.pieces());
        }
    }
    Ok(pieces)
}

/// ✂️ Replaces the target by the remaining parts: the first keeps its handle, further ones are copies.
fn replace(draft: &mut Draft, target: u64, parts: Vec<Curve>) -> Result<(), DwgEditFault> {
    if parts.is_empty() {
        return draft.erase(target);
    }
    let owner = draft.owner_of(target)?;
    let mut handles = vec![target];
    for _ in 1..parts.len() {
        handles.push(duplicate(draft, target, owner)?);
    }
    for (handle, part) in handles.iter().zip(&parts) {
        draft.change(*handle, |object| write(object, part))?;
    }
    draft.selection = handles;
    Ok(())
}
//#endregion 🔖️Curves

//#region 🔖️Trim
/// ✂️ Removes the span of `target` around `pick` that lies between its cutting edges.
pub fn trim_entity(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, target: u64, cutters: &[u64], pick: Point) -> DwgEditResult {
    finite(&pick)?;
    let mut draft = Draft::new(drawing, header);
    let curve = Curve::read(draft.editable(target)?)?;
    let pieces = curve.pieces();
    let count = pieces.len() as f64;
    let mut found = cuts(&pieces, &boundaries(&draft, target, cutters)?);
    let at = locate(&pieces, pick);
    let parts = if curve.closed() {
        found.iter_mut().for_each(|cut| *cut %= count);
        found.sort_by(f64::total_cmp);
        found.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
        if found.len() < 2 {
            return Err(DwgEditFault::NoIntersection);
        }
        let upper = found.iter().copied().find(|cut| *cut > at).unwrap_or(found[0] + count);
        let lower = found.iter().copied().rev().find(|cut| *cut <= at).unwrap_or(found[found.len() - 1] - count);
        vec![curve.part(slice(&pieces, upper.rem_euclid(count), upper.rem_euclid(count) + count - (upper - lower)))?]
    } else {
        found.retain(|cut| *cut > 1e-7 && *cut < count - 1e-7);
        let lower = found.iter().copied().rev().find(|cut| *cut <= at);
        let upper = found.iter().copied().find(|cut| *cut > at);
        if lower.is_none() && upper.is_none() {
            return Err(DwgEditFault::NoIntersection);
        }
        [lower.map(|cut| (0.0, cut)), upper.map(|cut| (cut, count))].into_iter().flatten().map(|(from, to)| curve.part(slice(&pieces, from, to))).collect::<Result<_, _>>()?
    };
    replace(&mut draft, target, parts)?;
    draft.finish()
}

/// 💔️ Removes the span between the points nearest `first` and `second`; equal points split the curve.
pub fn break_entity(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handle: u64, first: Point, second: Point) -> DwgEditResult {
    finite_points(&[first, second])?;
    let mut draft = Draft::new(drawing, header);
    let curve = Curve::read(draft.editable(handle)?)?;
    let pieces = curve.pieces();
    let count = pieces.len() as f64;
    let (mut from, mut to) = (locate(&pieces, first), locate(&pieces, second));
    let parts = if curve.closed() {
        if (from - to).abs() < 1e-7 {
            return Err(DwgEditFault::Degenerate);
        }
        if to < from {
            to += count;
        }
        vec![curve.part(slice(&pieces, to.rem_euclid(count), to.rem_euclid(count) + count - (to - from)))?]
    } else {
        if to < from {
            (from, to) = (to, from);
        }
        if to <= 1e-7 || from >= count - 1e-7 {
            return Err(DwgEditFault::Degenerate);
        }
        [(0.0, from), (to, count)].into_iter().filter(|(from, to)| to - from > 1e-7).map(|(from, to)| curve.part(slice(&pieces, from, to))).collect::<Result<_, _>>()?
    };
    replace(&mut draft, handle, parts)?;
    draft.finish()
}

/// ↔️ Lengthens the end of `target` nearest `pick` to the first boundary it reaches.
pub fn extend_entity(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, target: u64, bounds: &[u64], pick: Point) -> DwgEditResult {
    finite(&pick)?;
    let mut draft = Draft::new(drawing, header);
    let curve = Curve::read(draft.editable(target)?)?;
    if curve.closed() {
        return Err(DwgEditFault::Unsupported);
    }
    let mut pieces = curve.pieces();
    let edges = boundaries(&draft, target, bounds)?;
    let at_start = locate(&pieces, pick) < pieces.len() as f64 / 2.0;
    let reverse = |pieces: &mut Vec<Piece>| {
        pieces.reverse();
        pieces.iter_mut().for_each(|piece| *piece = piece.reversed());
    };
    if at_start {
        reverse(&mut pieces);
    }
    let last = *pieces.last().ok_or(DwgEditFault::Degenerate)?;
    let covered: f64 = match curve {
        Curve::Arc { sweep, .. } => sweep.abs(),
        _ => last.circle().map_or(0.0, |(_, _, _, sweep)| sweep.abs()),
    };
    let reach = |point: Point| match last.circle() {
        Some((center, _, start, sweep)) => {
            let around = turn((angle(geometry::sub(point, center)) - start) * sweep.signum());
            (around > sweep.abs() + 1e-7 && around < TAU - (covered - sweep.abs()) - 1e-7).then_some(around / sweep.abs())
        }
        None => Some(last.parameter(point)).filter(|t| *t > 1.0 + 1e-7),
    };
    let mut best: Option<f64> = None;
    for edge in &edges {
        for point in carrier_intersections(&last, edge) {
            if !(-1e-7..=1.0 + 1e-7).contains(&edge.parameter(point)) {
                continue;
            }
            if let Some(t) = reach(point) {
                best = Some(best.map_or(t, |current| current.min(t)));
            }
        }
    }
    let reached = best.ok_or(DwgEditFault::NoIntersection)?;
    let extended = match last.circle() {
        Some((center, radius, start, sweep)) => Piece::arc(center, radius, start, sweep * reached),
        None => Piece::line(last.a, last.point(reached)),
    };
    *pieces.last_mut().ok_or(DwgEditFault::Degenerate)? = Piece { width: last.width, ..extended };
    if at_start {
        reverse(&mut pieces);
    }
    let part = curve.part(pieces)?;
    draft.change(target, |object| write(object, &part))?;
    draft.selection = vec![target];
    draft.finish()
}
//#endregion 🔖️Trim

//#region 🔖️Offset
/// 🪜️ A parallel copy at `distance` on the side of `side`.
pub fn offset_entity(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handle: u64, by: f64, side: Point) -> DwgEditResult {
    finite(&side)?;
    let by = positive(by)?;
    let mut draft = Draft::new(drawing, header);
    let curve = Curve::read(draft.editable(handle)?)?;
    let shifted = match &curve {
        Curve::Circle { center, radius } => Curve::Circle { center: *center, radius: positive(if distance(side, *center) > *radius { radius + by } else { radius - by })? },
        Curve::Arc { center, radius, start, sweep } => Curve::Arc { center: *center, radius: positive(if distance(side, *center) > *radius { radius + by } else { radius - by })?, start: *start, sweep: *sweep },
        Curve::Line(piece) => {
            let sense = side_of(std::slice::from_ref(piece), side)?;
            Curve::Line(shift(piece, sense * by)?)
        }
        Curve::Path { pieces, closed } => {
            let sense = side_of(pieces, side)?;
            let mut moved = pieces.iter().map(|piece| shift(piece, sense * by)).collect::<Result<Vec<_>, _>>()?;
            let count = moved.len();
            let joints = if *closed { count } else { count.saturating_sub(1) };
            for index in 0..joints {
                join_corner(&mut moved, index, (index + 1) % count)?;
            }
            Curve::Path { pieces: moved, closed: *closed }
        }
    };
    let owner = draft.owner_of(handle)?;
    let fresh = duplicate(&mut draft, handle, owner)?;
    draft.change(fresh, |object| write(object, &shifted))?;
    draft.selection = vec![fresh];
    draft.finish()
}

/// 🧭️ `+1` when `point` lies left of the nearest piece, `-1` when right of it.
fn side_of(pieces: &[Piece], point: Point) -> Result<f64, DwgEditFault> {
    let at = locate(pieces, point);
    let index = (at.floor() as usize).min(pieces.len().saturating_sub(1));
    let piece = pieces.get(index).ok_or(DwgEditFault::Degenerate)?;
    let t = at - index as f64;
    let tangent = piece.tangent(t).ok_or(DwgEditFault::Degenerate)?;
    let cross = geometry::cross(tangent, geometry::sub(point, piece.point(t)));
    (cross.abs() > EPSILON).then(|| cross.signum()).ok_or(DwgEditFault::Degenerate)
}

/// ➡️ The piece moved `by` to its left.
fn shift(piece: &Piece, by: f64) -> Result<Piece, DwgEditFault> {
    match piece.circle() {
        Some((center, radius, start, sweep)) => Ok(Piece { width: piece.width, ..Piece::arc(center, positive(radius - by * sweep.signum())?, start, sweep) }),
        None => {
            let normal = geometry::scale(geometry::left(piece.tangent(0.0).ok_or(DwgEditFault::Degenerate)?), by);
            Ok(Piece { width: piece.width, ..Piece::line(geometry::add(piece.a, normal), geometry::add(piece.b, normal)) })
        }
    }
}

fn join_corner(pieces: &mut [Piece], first: usize, second: usize) -> Result<(), DwgEditFault> {
    let (a, b) = (pieces[first], pieces[second]);
    let middle = geometry::scale(geometry::add(a.b, b.a), 0.5);
    let joint = carrier_intersections(&a, &b).into_iter().min_by(|x, y| distance(*x, middle).total_cmp(&distance(*y, middle))).unwrap_or(middle);
    pieces[first] = retarget(&a, a.a, joint)?;
    let b = pieces[second];
    pieces[second] = retarget(&b, joint, b.b)?;
    Ok(())
}

/// 🎯️ The piece on the same carrier from `from` to `to`, refused when it would run backwards.
fn retarget(piece: &Piece, from: Point, to: Point) -> Result<Piece, DwgEditFault> {
    match piece.circle() {
        Some((center, radius, _, sweep)) => {
            let start = angle(geometry::sub(from, center));
            let around = turn((angle(geometry::sub(to, center)) - start) * sweep.signum());
            Ok(Piece { width: piece.width, ..Piece::arc(center, radius, start, around * sweep.signum()) })
        }
        None => {
            let forward = geometry::dot(geometry::sub(to, from), geometry::sub(piece.b, piece.a)) > 0.0;
            forward.then(|| Piece { width: piece.width, ..Piece::line(from, to) }).ok_or(DwgEditFault::Degenerate)
        }
    }
}
//#endregion 🔖️Offset

//#region 🔖️Corners
/// 📐️ The corner two straight runs make: the meeting point, the unit directions along the kept sides and their far ends.
struct Corner {
    meet: Point,
    along: [Point; 2],
    far: [Point; 2],
}

enum Rounding {
    Fillet(f64),
    Chamfer(f64, f64),
}

fn kept(piece: &Piece, meet: Point, pick: Point) -> Result<(Point, Point), DwgEditFault> {
    let toward = geometry::sub(piece.point(nearest(piece, pick).0), meet);
    let direction = geometry::unit(toward).or_else(|| geometry::unit(geometry::sub(geometry::add(piece.a, piece.b), geometry::scale(meet, 2.0)))).ok_or(DwgEditFault::Degenerate)?;
    let reach = |point: Point| geometry::dot(geometry::sub(point, meet), direction);
    let far = if reach(piece.a) >= reach(piece.b) { piece.a } else { piece.b };
    (reach(far) > EPSILON).then_some((direction, far)).ok_or(DwgEditFault::Degenerate)
}

/// 🔧️ The two tangent or set-back points and the bulge of the joining arc.
fn round(corner: &Corner, rounding: &Rounding) -> Result<([Point; 2], f64), DwgEditFault> {
    let [first, second] = corner.along;
    let between = geometry::cross(first, second).atan2(geometry::dot(first, second));
    let (distances, bulge) = match rounding {
        Rounding::Fillet(radius) => {
            let reach = radius / (between.abs() / 2.0).tan();
            let sweep = (PI - between.abs()) * -between.signum();
            ([reach, reach], (sweep / 4.0).tan())
        }
        Rounding::Chamfer(a, b) => ([*a, *b], 0.0),
    };
    for side in 0..2 {
        if distances[side] > distance(corner.far[side], corner.meet) - EPSILON {
            return Err(DwgEditFault::OutOfRange);
        }
    }
    let points = [0, 1].map(|side| geometry::add(corner.meet, geometry::scale(corner.along[side], distances[side])));
    Ok((points, bulge))
}

fn corner_operation(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, first: u64, first_pick: Point, second: u64, second_pick: Point, rounding: Rounding) -> DwgEditResult {
    finite_points(&[first_pick, second_pick])?;
    let mut draft = Draft::new(drawing, header);
    let one = Curve::read(draft.editable(first)?)?;
    let other = Curve::read(draft.editable(second)?)?;
    let sharp = matches!(rounding, Rounding::Fillet(radius) if radius == 0.0) || matches!(rounding, Rounding::Chamfer(a, b) if a == 0.0 && b == 0.0);
    match (&one, &other) {
        (Curve::Line(a), Curve::Line(b)) if first != second => {
            let meet = carrier_intersections(a, b).first().copied().ok_or(DwgEditFault::NoIntersection)?;
            let ((u, far_u), (v, far_v)) = (kept(a, meet, first_pick)?, kept(b, meet, second_pick)?);
            let (points, bulge) = round(&Corner { meet, along: [u, v], far: [far_u, far_v] }, &rounding)?;
            let points = if sharp { [meet, meet] } else { points };
            for (handle, piece, point, far) in [(first, a, points[0], far_u), (second, b, points[1], far_v)] {
                let trimmed = if far == piece.a { Piece::line(far, point) } else { Piece::line(point, far) };
                draft.change(handle, |object| write(object, &Curve::Line(trimmed)))?;
            }
            draft.selection = vec![first, second];
            if !sharp {
                let joint = Piece { a: points[0], b: points[1], bulge, width: [0.0; 2] };
                let curve = match joint.circle() {
                    Some((center, radius, start, sweep)) => Curve::Arc { center, radius, start: turn(start), sweep },
                    None => Curve::Line(joint),
                };
                let mut common = draft.entity(first)?.common().clone();
                if draft.entity(second)?.common().layer_handle != common.layer_handle {
                    common.layer_handle = draft.current_common()?.layer_handle;
                }
                let owner = draft.owner_of(first)?;
                let mut object = entity_object(19, "LINE", DwgEntityBody::Line(DwgLineEntity { common, start: xyz(joint.a), end: xyz(joint.b), extrusion: z_axis(), ..Default::default() }));
                write(&mut object, &curve)?;
                let handle = draft.adopt(owner, object);
                draft.selection.push(handle);
            }
        }
        (Curve::Path { pieces, closed }, _) if first == second => {
            let count = pieces.len();
            let pick = |point: Point| (locate(pieces, point).floor() as usize).min(count - 1);
            let (mut a, mut b) = (pick(first_pick), pick(second_pick));
            if (b + 1) % count == a && (*closed || b + 1 == a) {
                (a, b) = (b, a);
            }
            if !((a + 1) % count == b && (*closed || a + 1 == b)) || pieces[a].is_arc() || pieces[b].is_arc() {
                return Err(DwgEditFault::Unsupported);
            }
            let meet = pieces[a].b;
            let u = geometry::unit(geometry::sub(pieces[a].a, meet)).ok_or(DwgEditFault::Degenerate)?;
            let v = geometry::unit(geometry::sub(pieces[b].b, meet)).ok_or(DwgEditFault::Degenerate)?;
            if geometry::cross(u, v).abs() <= EPSILON {
                return Err(DwgEditFault::NoIntersection);
            }
            let (points, bulge) = round(&Corner { meet, along: [u, v], far: [pieces[a].a, pieces[b].b] }, &rounding)?;
            if !sharp {
                let mut rounded = pieces.clone();
                rounded[a] = pieces[a].part(0.0, pieces[a].parameter(points[0]));
                rounded[b] = pieces[b].part(pieces[b].parameter(points[1]), 1.0);
                let width = [rounded[a].width[1], rounded[b].width[0]];
                rounded.insert(a + 1, Piece { a: points[0], b: points[1], bulge, width });
                let part = Curve::Path { pieces: rounded, closed: *closed };
                draft.change(first, |object| write(object, &part))?;
            }
            draft.selection = vec![first];
        }
        _ => return Err(DwgEditFault::Unsupported),
    }
    draft.finish()
}

pub fn fillet_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, first: u64, first_pick: Point, second: u64, second_pick: Point, radius: f64) -> DwgEditResult {
    finite(&[radius])?;
    if radius < 0.0 {
        return Err(DwgEditFault::OutOfRange);
    }
    corner_operation(drawing, header, first, first_pick, second, second_pick, Rounding::Fillet(radius))
}

pub fn chamfer_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, first: u64, first_pick: Point, second: u64, second_pick: Point, first_distance: f64, second_distance: f64) -> DwgEditResult {
    finite(&[first_distance, second_distance])?;
    if first_distance < 0.0 || second_distance < 0.0 {
        return Err(DwgEditFault::OutOfRange);
    }
    corner_operation(drawing, header, first, first_pick, second, second_pick, Rounding::Chamfer(first_distance, second_distance))
}
//#endregion 🔖️Corners

//#region 🔖️Join
const JOIN_TOLERANCE: f64 = 1e-6;

/// 🧵️ Merges collinear lines into one line, arcs of one circle into one arc and touching curves into one polyline.
pub fn join_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64]) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let selected = draft.selected(handles)?;
    if selected.len() < 2 {
        return Err(DwgEditFault::EmptySelection);
    }
    let owner = draft.owner_of(selected[0])?;
    let mut curves = Vec::new();
    for handle in &selected {
        if draft.owner_of(*handle)? != owner {
            return Err(DwgEditFault::Unsupported);
        }
        let curve = Curve::read(draft.entity(*handle)?)?;
        if curve.closed() {
            return Err(DwgEditFault::Unsupported);
        }
        curves.push(curve);
    }
    let joined = merge_lines(&curves).or_else(|| merge_arcs(&curves)).map_or_else(|| chain(&curves), Ok)?;
    draft.change(selected[0], |object| write(object, &joined))?;
    for handle in &selected[1..] {
        draft.erase(*handle)?;
    }
    draft.selection = vec![selected[0]];
    draft.finish()
}

fn merge_lines(curves: &[Curve]) -> Option<Curve> {
    let Some(Curve::Line(base)) = curves.first() else { return None };
    let direction = base.tangent(0.0)?;
    let mut reach = (0.0_f64, distance(base.a, base.b));
    for curve in curves {
        let Curve::Line(piece) = curve else { return None };
        for point in [piece.a, piece.b] {
            let offset = geometry::sub(point, base.a);
            if geometry::cross(direction, offset).abs() > JOIN_TOLERANCE {
                return None;
            }
            let along = geometry::dot(direction, offset);
            reach = (reach.0.min(along), reach.1.max(along));
        }
    }
    Some(Curve::Line(Piece::line(geometry::add(base.a, geometry::scale(direction, reach.0)), geometry::add(base.a, geometry::scale(direction, reach.1)))))
}

fn merge_arcs(curves: &[Curve]) -> Option<Curve> {
    let Some(&Curve::Arc { center, radius, start, sweep }) = curves.first() else { return None };
    let mut spans = Vec::new();
    for curve in curves {
        let &Curve::Arc { center: other, radius: size, start: from, sweep: span } = curve else { return None };
        if distance(center, other) > JOIN_TOLERANCE || (radius - size).abs() > JOIN_TOLERANCE {
            return None;
        }
        spans.push((turn(from - start), span));
    }
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut end = sweep;
    for (from, span) in &spans {
        if *from <= end + 1e-7 {
            end = end.max(from + span);
        }
    }
    let mut head = 0.0;
    for (from, span) in spans.iter().rev() {
        let before = from - TAU;
        if before + span >= head - 1e-7 {
            head = f64::min(head, before);
        }
    }
    if end - head >= TAU - 1e-7 {
        return Some(Curve::Circle { center, radius });
    }
    let covered = |from: f64, span: f64| from + span <= end + 1e-7 || from - TAU >= head - 1e-7;
    let total = if spans.iter().all(|(from, span)| covered(*from, *span)) { end - head } else { spans.iter().map(|(from, span)| from + span).fold(sweep, f64::max) };
    Some(Curve::Arc { center, radius, start: turn(start + head), sweep: total })
}

fn chain(curves: &[Curve]) -> Result<Curve, DwgEditFault> {
    let mut pending: Vec<Vec<Piece>> = curves.iter().map(Curve::pieces).collect();
    let mut run = pending.remove(0);
    let near = |a: Point, b: Point| distance(a, b) <= JOIN_TOLERANCE;
    let reversed = |pieces: &[Piece]| pieces.iter().rev().map(Piece::reversed).collect::<Vec<_>>();
    while !pending.is_empty() {
        let (head, tail) = (run[0].a, run[run.len() - 1].b);
        let found = pending.iter().position(|other| {
            let (a, b) = (other[0].a, other[other.len() - 1].b);
            near(a, tail) || near(b, tail) || near(a, head) || near(b, head)
        });
        let other = pending.remove(found.ok_or(DwgEditFault::NoIntersection)?);
        let (a, b) = (other[0].a, other[other.len() - 1].b);
        if near(a, tail) {
            run.extend(other);
        } else if near(b, tail) {
            run.extend(reversed(&other));
        } else if near(b, head) {
            run.splice(0..0, other);
        } else {
            run.splice(0..0, reversed(&other));
        }
    }
    let closed = run.len() > 1 && near(run[0].a, run[run.len() - 1].b);
    Ok(Curve::Path { pieces: run, closed })
}
//#endregion 🔖️Join

//#region 🔖️Reverse
/// 🔄️ Reverses the direction of lines, polylines, splines and leaders.
pub fn reverse_entities(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64]) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let selected = draft.selected(handles)?;
    for handle in &selected {
        draft.change_entity(*handle, |body| {
            match body {
                DwgEntityBody::Line(line) => std::mem::swap(&mut line.start, &mut line.end),
                DwgEntityBody::LwPolyline(polyline) => {
                    let segments = polyline.vertices.clone();
                    let count = segments.len();
                    polyline.vertices = (0..count)
                        .map(|index| {
                            let mut vertex = segments[count - 1 - index].clone();
                            let segment = if index + 1 < count { Some(&segments[count - 2 - index]) } else { polyline.closed.then(|| &segments[count - 1]) };
                            vertex.bulge = segment.map_or(0.0, |segment| -segment.bulge);
                            vertex.start_width = segment.and_then(|segment| segment.end_width);
                            vertex.end_width = segment.and_then(|segment| segment.start_width);
                            vertex
                        })
                        .collect();
                }
                DwgEntityBody::Spline(spline) => {
                    spline.control_points = spline.control_points.chunks(3).rev().flatten().copied().collect();
                    spline.weights.reverse();
                    let span = spline.knots.first().copied().unwrap_or_default() + spline.knots.last().copied().unwrap_or_default();
                    spline.knots = spline.knots.iter().rev().map(|knot| span - knot).collect();
                }
                DwgEntityBody::Leader(leader) => leader.points = leader.points.chunks(3).rev().flatten().copied().collect(),
                _ => return Err(DwgEditFault::Unsupported),
            }
            Ok(())
        })?;
    }
    draft.selection = selected;
    draft.finish()
}
//#endregion 🔖️Reverse
