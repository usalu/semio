//! 🕳️ Simple, counterbored and countersunk holes at points of a face: every hole is one solid of revolution cut from the body by
//! the boolean fold, one unit per tool and one per boolean unit.

use super::*;
use semio_framework_3d_brep_construction::staged::{release_job, Rung};
use semio_framework_3d_brep_representation::contract::PointClassification;
use semio_framework_diagnostic::notice::Notice;

/// 🔢️ The most holes one operation drills.
const HOLE_LIMIT: usize = 4096;
/// 📐️ The smallest cosine between a drilling direction and the face normal; flatter directions drill along the normal.
const GRAZING: f64 = 0.05;
const AROUND: usize = 8;

/// 📐️ How far a flat hole end lying on a face of the body is pushed past it, relative to the hole radius.
const FLUSH_CLEARANCE: f64 = 0.05;
/// 📐️ The largest product of countersink slope and tilt tangent at which the seat still closes on the face.
const SEAT_TILT_LIMIT: f64 = 0.9;

/// 🛢️ One hole: where it enters, where it goes and its outline as `(radius, depth)` corners.
struct Hole {
    entry: Pnt3,
    axis: NativeVec3,
    inward: NativeVec3,
    profile: Vec<[f64; 2]>,
    radius: f64,
    mouth: f64,
    length: f64,
    far: f64,
    blind: Option<f64>,
}

/// 🔎️ How many holes met no material, opened on the far side or broke out of the side of the body.
#[derive(Default)]
struct Found {
    missed: usize,
    through: usize,
    sideways: usize,
}

/// 🕳️ Inspects and builds the tools one by one and cuts them from the body.
pub(super) struct HoleJob {
    solid: SolidId,
    tolerance: f64,
    planar: bool,
    found: Found,
    holes: Vec<Hole>,
    tools: Vec<SolidId>,
    fold: Option<BooleanFoldJob>,
    ledger: ChildLedger,
    plan: Plan,
    notices: Vec<Notice>,
}

impl StagedOperation for HoleJob {
    fn progress(&self) -> StageProgress {
        self.plan.progress()
    }

    fn close(&mut self) -> bool {
        !(release_job(&mut self.fold) || self.holes.release() || self.tools.release() || self.notices.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        let unit = self.plan.take().ok_or_else(|| KernelError::Operation("hole job already finished".into()))?;
        if unit.phase == 0 {
            let hole = &mut self.holes[unit.index];
            inspect(body, self.solid, (self.planar, self.tolerance), hole, &mut self.found)?;
            let tool = tool(body, hole)?;
            self.tools.push(tool);
            return Ok(StageStep::Working);
        }
        if self.fold.is_none() {
            let mut operands = vec![self.solid];
            operands.extend(&self.tools);
            let tolerance = model_tolerance(body, &operands)?;
            let fold = BooleanFoldJob::compound_cut(body, self.solid, &self.tools, tolerance)?;
            self.ledger = ChildLedger::default();
            self.ledger.admit(&mut self.plan, 1, &fold);
            self.fold = Some(fold);
        }
        let fold = self.fold.as_mut().expect("admitted above");
        let step = fold.advance(body, rec)?;
        self.ledger.follow(&mut self.plan, 1, fold);
        if let StageStep::Done(output) = step {
            self.notices.extend(fold.notices());
            for (count, code, en, de) in [
                (self.found.missed, "hole.missed", "Some holes meet no material.", "Einige Löcher treffen kein Material."),
                (self.found.through, "hole.through", "Some holes are deeper than the material and open on the far side.", "Einige Löcher sind tiefer als das Material und öffnen sich auf der Gegenseite."),
                (self.found.sideways, "hole.leavesBody", "Some holes break out of the side of the body.", "Einige Löcher brechen seitlich aus dem Körper aus."),
            ] {
                counted(&mut self.notices, count, code, en, de);
            }
            self.plan.settle();
            return Ok(StageStep::Done(output));
        }
        Ok(StageStep::Working)
    }

    fn notices(&self) -> Vec<Notice> {
        self.notices.clone()
    }
}

/// 🌀️ The hole outline turned about its axis, built aside so the body under the boolean holds only finished solids.
fn tool(body: &mut Body, hole: &Hole) -> Result<SolidId, KernelError> {
    let mut aside = Body::new();
    let base = aside.labels.next();
    let side = perpendicular(hole.axis);
    let corners: Vec<Pnt3> = hole.profile.iter().map(|&[radius, depth]| hole.entry + side * radius + hole.axis * depth).collect();
    let mut draft = OpRecorder::new();
    let face = make_planar_face_from_points(&mut aside, &corners, &mut draft)?;
    let mut turn = RevolveJob::new(&aside, face, hole.entry, hole.axis, std::f64::consts::TAU)?;
    let solid = semio_framework_3d_brep_construction::staged::drive_solid(&mut turn, &mut aside, &mut draft)?;
    let map = body.absorb(&aside, &[EntityRef::Solid(solid)], base);
    Ok(map.solids[&solid])
}

fn perpendicular(axis: NativeVec3) -> NativeVec3 {
    let seed = if axis.x.abs() < 0.9 { NativeVec3::new(1.0, 0.0, 0.0) } else { NativeVec3::new(0.0, 1.0, 0.0) };
    let cross = axis.cross(seed);
    cross * (1.0 / cross.norm())
}

fn counted(notices: &mut Vec<Notice>, count: usize, code: &'static str, en: &'static str, de: &'static str) {
    if count > 0 {
        notices.push(Notice::new(code, &[("count", count.to_string())], en, de));
    }
}

/// 🔎️ Samples the material around one hole and moves a flat end lying on a face of the body past it, so that the cut leaves no
/// coincident faces.
fn inspect(body: &Body, solid: SolidId, (planar, tolerance): (bool, f64), hole: &mut Hole, found: &mut Found) -> Result<(), KernelError> {
    let &mut Hole { entry, axis, inward, radius, mouth, length, far, blind, .. } = hole;
    let classify = |at: Pnt3| point_in_solid(body, solid, at, tolerance);
    let inside = |at: Pnt3| -> Result<bool, KernelError> { Ok(classify(at)? == PointClassification::Inside) };
    let cosine = axis.dot(inward).min(1.0);
    let tangent = (1.0 - cosine * cosine).sqrt() / cosine;
    let side = perpendicular(axis);
    let other = axis.cross(side);
    let around = |index: usize| {
        let turn = std::f64::consts::TAU * index as f64 / AROUND as f64;
        side * turn.cos() + other * turn.sin()
    };
    let span = length.min(far.max(tolerance));
    let (mut touches, mut leaves) = (false, false);
    let margin = axis * (radius * (tangent + 1e-3));
    for share in [0.01, 0.25, 0.5, 0.75, 0.99] {
        let center = entry + axis * (span * share);
        let core = inside(center)?;
        touches |= core;
        for index in 0..AROUND {
            let rim = inside(center + around(index) * (radius * 0.99))?;
            touches |= rim;
            leaves = leaves || core && !rim && inside(center + margin)? && inside(center - margin)?;
        }
    }
    if planar {
        for index in 0..AROUND {
            let radial = around(index);
            let on_face = radial - axis * (radial.dot(inward) / cosine);
            leaves |= !inside(entry + on_face * (mouth * 0.999) + inward * (mouth * 1e-3))?;
        }
    }
    if !touches {
        found.missed += 1;
        return Ok(());
    }
    found.sideways += usize::from(leaves);
    let Some(depth) = blind else { return Ok(()) };
    let end = entry + axis * depth;
    found.through += usize::from(!inside(end)?);
    let corners = hole.profile.len();
    let flat = hole.profile[corners - 2] == [radius, depth] && hole.profile[corners - 1] == [0.0, depth];
    if flat && classify(end)? == PointClassification::OnBoundary {
        let step = radius * FLUSH_CLEARANCE;
        let mut open = classify(end + axis * step)? == PointClassification::Outside;
        for index in 0..AROUND {
            open = open && classify(end + axis * step + around(index) * radius)? == PointClassification::Outside;
        }
        if open {
            hole.profile[corners - 2][1] += step;
            hole.profile[corners - 1][1] += step;
        }
    }
    Ok(())
}

/// ↔️ The distance between two segments given by start and end.
fn segment_distance((p, q): (Pnt3, Pnt3), (r, s): (Pnt3, Pnt3)) -> f64 {
    let (u, v, w) = (q - p, s - r, p - r);
    let (a, b, c, d, e) = (u.dot(u), u.dot(v), v.dot(v), u.dot(w), v.dot(w));
    let determinant = a * c - b * b;
    let mut first = if determinant > 1e-12 * a * c { ((b * e - c * d) / determinant).clamp(0.0, 1.0) } else { 0.0 };
    let second = ((b * first + e) / c).clamp(0.0, 1.0);
    first = ((b * second - d) / a).clamp(0.0, 1.0);
    (p + u * first).distance(r + v * second)
}

fn refused(en: &str, de: &str) -> BrepError {
    BrepError::InvalidInput(format!("{en} / {de}"))
}

/// 📐️ The sizes of one request after the checks that do not depend on the body.
struct Sizes {
    radius: f64,
    depth: f64,
    tip: f64,
    head: HoleHead,
}

fn sizes(diameter: f64, depth: f64, tip_angle: f64, head: HoleHead, notices: &mut Vec<Notice>) -> Result<Sizes, BrepError> {
    if !(diameter.is_finite() && diameter > 0.0) {
        return Err(refused("the hole diameter must be positive", "der Lochdurchmesser muss positiv sein"));
    }
    if !(depth.is_finite() && depth >= 0.0) {
        return Err(refused("the hole depth must be zero (through) or positive", "die Lochtiefe muss null (durchgehend) oder positiv sein"));
    }
    if !(tip_angle.is_finite() && tip_angle >= 0.0) {
        return Err(refused("the tip angle must not be negative", "der Spitzenwinkel darf nicht negativ sein"));
    }
    let head = match head {
        HoleHead::Counterbore { diameter: head_diameter, depth: head_depth } => {
            if !(head_diameter.is_finite() && head_depth.is_finite() && head_depth >= 0.0) {
                return Err(refused("the counterbore needs a finite diameter and a depth that is not negative", "die Senkung braucht einen endlichen Durchmesser und eine nicht negative Tiefe"));
            }
            if head_diameter <= diameter || head_depth == 0.0 {
                notices.push(Notice::new("hole.headIgnored", &[], "The head is not wider than the hole or has no depth, so a simple hole was drilled.", "Der Kopf ist nicht breiter als das Loch oder hat keine Tiefe, daher wurde ein einfaches Loch gebohrt."));
                HoleHead::Plain
            } else {
                head
            }
        }
        HoleHead::Countersink { diameter: head_diameter, angle } => {
            if !(head_diameter.is_finite() && angle > 0.0 && angle < std::f64::consts::PI) {
                return Err(refused("the countersink needs a finite diameter and an angle between 0 and 180 degrees", "die Kegelsenkung braucht einen endlichen Durchmesser und einen Winkel zwischen 0 und 180 Grad"));
            }
            if head_diameter <= diameter {
                notices.push(Notice::new("hole.headIgnored", &[], "The head is not wider than the hole or has no depth, so a simple hole was drilled.", "Der Kopf ist nicht breiter als das Loch oder hat keine Tiefe, daher wurde ein einfaches Loch gebohrt."));
                HoleHead::Plain
            } else {
                head
            }
        }
        HoleHead::Plain => head,
    };
    Ok(Sizes { radius: diameter / 2.0, depth, tip: tip_angle, head })
}

/// 🧾️ The outline of a hole `end` deep that starts `lead` above its entry; `blind` adds the drill tip. A seat reaching the end
/// closes the hole there; the flag tells that a blind hole cut it short.
fn outline(sizes: &Sizes, lead: f64, end: f64, blind: bool, tolerance: f64) -> (Vec<[f64; 2]>, bool) {
    let radius = sizes.radius;
    let tip = if blind && sizes.tip > 0.0 && sizes.tip < std::f64::consts::PI { radius / (sizes.tip / 2.0).tan() } else { 0.0 };
    let (mut corners, seat) = match sizes.head {
        HoleHead::Plain => (vec![[0.0, -lead], [radius, -lead]], None),
        HoleHead::Counterbore { diameter, depth } => {
            let wide = diameter / 2.0;
            let mut corners = vec![[0.0, -lead], [wide, -lead]];
            if depth < end - tolerance {
                corners.extend([[wide, depth], [radius, depth]]);
            } else {
                corners.push([wide, end]);
            }
            (corners, Some(depth))
        }
        HoleHead::Countersink { diameter, angle } => {
            let (wide, slope) = (diameter / 2.0, (angle / 2.0).tan());
            let sink = (wide - radius) / slope;
            let mut corners = vec![[0.0, -lead], [wide + lead * slope, -lead]];
            if sink < end - tolerance {
                corners.push([radius, sink]);
            } else {
                corners.push([(wide - end * slope).max(radius), end]);
            }
            (corners, Some(sink))
        }
    };
    if let Some(seat) = seat.filter(|&seat| seat >= end - tolerance) {
        let shallow = blind && seat > end + tolerance;
        if !shallow && tip > 0.0 {
            if matches!(sizes.head, HoleHead::Counterbore { .. }) {
                corners.push([radius, end]);
            }
            corners.push([0.0, end + tip]);
        } else {
            corners.push([0.0, end]);
        }
        return (corners, shallow);
    }
    corners.extend([[radius, end], [0.0, end + tip]]);
    (corners, false)
}

/// 🎯️ What a hole job needs to know about its request.
pub(super) struct HoleRequest<'a> {
    pub points: &'a [EVec3],
    pub direction: EVec3,
    pub diameter: f64,
    pub depth: f64,
    pub tip_angle: f64,
    pub head: HoleHead,
}

/// 🗺️ Places every hole on the face and reports what had to be adjusted; `body` holds the working copy of `solid`.
pub(super) fn plan_holes(body: &Body, solid: SolidId, surface: &Surface, flipped: bool, request: HoleRequest<'_>) -> Result<HoleJob, BrepError> {
    if request.points.is_empty() || request.points.len() > HOLE_LIMIT {
        return Err(refused("holes need between 1 and 4096 points", "Löcher brauchen zwischen 1 und 4096 Punkte"));
    }
    require_finite_vector("hole direction", request.direction)?;
    let mut notices = Vec::new();
    let sizes = sizes(request.diameter, request.depth, request.tip_angle, request.head, &mut notices)?;
    let tolerance = kernel(model_tolerance(body, &[solid]))?;
    let bounds = kernel(solid_bounding_box(body, solid))?;
    let reach = bounds.min.distance(bounds.max);
    let planar = matches!(surface, Surface::Plane { .. });
    let head_radius = match sizes.head {
        HoleHead::Plain => sizes.radius,
        HoleHead::Counterbore { diameter, .. } | HoleHead::Countersink { diameter, .. } => diameter / 2.0,
    };
    let wanted = vec3(request.direction).normalized();
    let slope = match sizes.head {
        HoleHead::Countersink { angle, .. } => (angle / 2.0).tan(),
        _ => 0.0,
    };
    let (mut moved, mut flips, mut grazing, mut repeated, mut shallow) = (0, 0, 0, 0, 0);
    let mut holes: Vec<Hole> = Vec::new();
    for &point in request.points {
        require_finite_vector("hole point", point)?;
        let point = pnt(point);
        let nearest = surface_closest_uv_fn(surface, surface.domain(), point, 1e-9);
        let normal = surface.normal(nearest.u, nearest.v).ok_or_else(|| refused("the face has no normal at a hole point", "die Fläche hat an einem Lochpunkt keine Normale"))?;
        let inward = if flipped { normal } else { -normal };
        let entry = nearest.point;
        moved += usize::from(entry.distance(point) > tolerance);
        let mut axis = wanted.unwrap_or(inward);
        if axis.dot(inward) < 0.0 {
            axis = -axis;
            flips += 1;
        }
        let tilt = |axis: NativeVec3| {
            let cosine = axis.dot(inward).min(1.0);
            (1.0 - cosine * cosine).sqrt() / cosine
        };
        if axis.dot(inward) < GRAZING || slope * tilt(axis) > SEAT_TILT_LIMIT {
            axis = inward;
            grazing += 1;
        }
        if holes.iter().any(|hole| hole.entry.distance(entry) <= tolerance && (hole.axis - axis).norm() <= 1e-9) {
            repeated += 1;
            continue;
        }
        let tangent = tilt(axis);
        let lead = head_radius * (tangent + if planar { 0.1 } else { 1.0 }) / (1.0 - slope * tangent).max(1.0 - SEAT_TILT_LIMIT);
        let far = [bounds.min.x, bounds.max.x]
            .into_iter()
            .flat_map(|x| [bounds.min.y, bounds.max.y].into_iter().flat_map(move |y| [bounds.min.z, bounds.max.z].map(move |z| Pnt3::new(x, y, z))))
            .map(|corner| (corner - entry).dot(axis))
            .fold(0.0, f64::max);
        let blind = (sizes.depth > 0.0).then_some(sizes.depth);
        let end = blind.unwrap_or(far + head_radius + 0.05 * reach);
        let (profile, cut_short) = outline(&sizes, lead, end, blind.is_some(), tolerance);
        shallow += usize::from(cut_short);
        let length = profile.iter().map(|corner| corner[1]).fold(0.0, f64::max);
        holes.push(Hole { entry, axis, inward, profile, radius: sizes.radius, mouth: head_radius, length, far, blind });
    }
    let overlapping = holes.iter().enumerate().any(|(index, first)| {
        holes[index + 1..].iter().any(|second| segment_distance((first.entry, first.entry + first.axis * first.length), (second.entry, second.entry + second.axis * second.length)) < first.mouth + second.mouth - tolerance)
    });
    for (count, code, en, de) in [
        (moved, "hole.pointMoved", "Hole points off the face were moved onto it.", "Lochpunkte neben der Fläche wurden auf sie verschoben."),
        (flips, "hole.directionFlipped", "The direction pointed away from the body, so it was reversed.", "Die Richtung zeigte vom Körper weg und wurde umgekehrt."),
        (grazing, "hole.directionReplaced", "The direction ran too close to the face, so the holes follow the face normal.", "Die Richtung verlief zu flach zur Fläche, daher folgen die Löcher der Flächennormalen."),
        (repeated, "hole.repeated", "Repeated points give one hole.", "Wiederholte Punkte ergeben ein Loch."),
        (shallow, "hole.headDeeperThanHole", "The head is deeper than the hole, so it ends at the hole depth.", "Der Kopf ist tiefer als das Loch und endet daher in der Lochtiefe."),
    ] {
        counted(&mut notices, count, code, en, de);
    }
    if overlapping {
        notices.push(Notice::new("hole.overlapping", &[], "Some holes overlap and merge.", "Einige Löcher überlappen und verschmelzen."));
    }
    let plan = Plan::new(&[("hole-tool", holes.len()), ("hole-cut", 1)]);
    Ok(HoleJob { solid, tolerance, planar, found: Found::default(), holes, tools: Vec::new(), fold: None, ledger: ChildLedger::default(), plan, notices })
}
