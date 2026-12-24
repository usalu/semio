//! 🧭️ Blend analysis: what a set of picked edges allows before anything is built. It finds the largest size, the way every
//! edge turns, and the outline of the blend as lines that move in proportion to the size. See [`super`].

use super::*;

// #region 🔖️Reason
/// 🚨️ Why a set of solid edges cannot be filleted or chamfered; each code is stable and carries no prose for a user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendReason {
    NoEdges,
    EdgeGone,
    /// 🚨️ The edge is neither straight nor a full circle.
    EdgeCurved,
    /// 🚨️ A face beside the edge, or the face closing its end, has no exact blend.
    FaceCurved,
    /// 🚨️ The two faces of the edge are level with each other, or folded onto each other.
    FacesFlat,
    /// 🚨️ Inward and outward edges are blended at one corner.
    CornerMixed,
    /// 🚨️ The two blends of a corner reach its third edge at different places.
    CornerUnequal,
    /// 🚨️ No exact corner patch closes the blends of this corner.
    CornerSkewed,
    /// 🚨️ The corner has more than three edges.
    CornerCrowded,
    /// 🚨️ The edge lies on the rim of an opening, which is not blended.
    HoleRim,
}

impl BlendReason {
    const ALL: [Self; 10] = [Self::NoEdges, Self::EdgeGone, Self::EdgeCurved, Self::FaceCurved, Self::FacesFlat, Self::CornerMixed, Self::CornerUnequal, Self::CornerSkewed, Self::CornerCrowded, Self::HoleRim];

    pub const fn code(self) -> &'static str {
        match self {
            Self::NoEdges => "no-edges",
            Self::EdgeGone => "edge-gone",
            Self::EdgeCurved => "edge-curved",
            Self::FaceCurved => "face-curved",
            Self::FacesFlat => "faces-flat",
            Self::CornerMixed => "corner-mixed",
            Self::CornerUnequal => "corner-unequal",
            Self::CornerSkewed => "corner-skewed",
            Self::CornerCrowded => "corner-crowded",
            Self::HoleRim => "edge-hole-rim",
        }
    }

    /// 🚨️ The reason a kernel error carries, if it is one of these.
    fn of(error: &KernelError) -> Option<Self> {
        let KernelError::Operation(message) = error else { return None };
        Self::ALL.into_iter().find(|reason| message.strip_prefix("blend refused: ") == Some(reason.code()))
    }
}

impl From<BlendReason> for KernelError {
    fn from(reason: BlendReason) -> Self {
        KernelError::Operation(format!("blend refused: {}", reason.code()))
    }
}

/// 🚫️ One refused analysis: its reason and the edge it is about, where one is to blame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlendBlock {
    pub reason: BlendReason,
    pub edge: Option<EdgeId>,
}
// #endregion 🔖️Reason

// #region 🔖️Neighbourhood
/// 🧭️ The faces beside every edge of a solid and the edges and faces around every vertex, read once.
pub(super) struct Neighbourhood {
    beside: BTreeMap<EdgeId, Vec<FaceId>>,
    stars: BTreeMap<VertexId, (BTreeSet<EdgeId>, BTreeSet<FaceId>)>,
}

impl Neighbourhood {
    pub(super) fn of(body: &Body, solid: SolidId) -> Self {
        let mut hood = Self { beside: BTreeMap::new(), stars: BTreeMap::new() };
        for face in body.solid_faces(solid) {
            for coedge in body.face_coedges(face) {
                let Some(edge) = body.coedges.get(coedge).map(|coedge| coedge.edge) else { continue };
                let beside = hood.beside.entry(edge).or_default();
                if !beside.contains(&face) {
                    beside.push(face);
                }
                let Some(ends) = body.edges.get(edge).map(|edge| [edge.v0, edge.v1]) else { continue };
                for vertex in ends {
                    let star = hood.stars.entry(vertex).or_default();
                    star.0.insert(edge);
                    star.1.insert(face);
                }
            }
        }
        hood
    }
    pub(super) fn edges(&self) -> impl Iterator<Item = EdgeId> + '_ {
        self.beside.keys().copied()
    }
    pub(super) fn contains(&self, edge: EdgeId) -> bool {
        self.beside.contains_key(&edge)
    }
    /// 🧭️ The distinct faces that use `edge`: one for a seam a single face uses twice, two for an ordinary edge.
    pub(super) fn faces_of(&self, edge: EdgeId) -> &[FaceId] {
        self.beside.get(&edge).map_or(&[], Vec::as_slice)
    }
    pub(super) fn star(&self, vertex: VertexId) -> &(BTreeSet<EdgeId>, BTreeSet<FaceId>) {
        &self.stars[&vertex]
    }
}
// #endregion 🔖️Neighbourhood

// #region 🔖️Analysis
/// 📏️ The shortest edge a blend may leave behind.
const SHORTEST: f64 = 1e-4;
/// 📏️ The share of the shortest picked edge the probing blend is built at; every point of a blend moves in proportion to its size.
const PROBE: f64 = 1e-3;
/// 〰️ How many chords stand for a curved edge.
const CHORDS: usize = 64;
/// 〰️ How many chords draw the end of a blend.
const END_CHORDS: usize = 8;

/// 🎨️ What a blend puts in place of an edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendShape {
    /// 🎨️ A rolling ball, sized by its radius.
    Fillet,
    /// 🎨️ A flat cut, sized by its distance from the edge along both faces.
    Chamfer,
}

/// 🧭️ One point of a blend: `at + rate · size`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlendPoint {
    pub at: Pnt3,
    pub rate: Vec3,
}

/// 🧭️ One picked edge: whether the solid turns outward there, its length, and the middle of its two tangency lines, along
/// which a drag reads the size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlendEdge {
    pub edge: EdgeId,
    pub convex: bool,
    pub length: f64,
    pub grips: [BlendPoint; 2],
}

/// 🧭️ What the picked edges allow: the largest size, each edge, and the new edges of the result as lines of moving points.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendAnalysis {
    pub largest: f64,
    pub edges: Vec<BlendEdge>,
    pub lines: Vec<Vec<BlendPoint>>,
}

/// 🧭️ Analyses a blend of `edges` of `solid` without building it, or names why these edges cannot be blended.
pub fn analyse_blend(body: &Body, solid: SolidId, edges: &[EdgeId], shape: BlendShape) -> Result<BlendAnalysis, BlendBlock> {
    let spec = match shape {
        BlendShape::Fillet => BlendSpec::Fillet(1.0),
        BlendShape::Chamfer => BlendSpec::Chamfer(1.0, 1.0),
    };
    let hood = Neighbourhood::of(body, solid);
    if edges.is_empty() {
        return Err(BlendBlock { reason: BlendReason::NoEdges, edge: None });
    }
    if let Some(&edge) = edges.iter().find(|edge| !hood.contains(**edge)) {
        return Err(BlendBlock { reason: BlendReason::EdgeGone, edge: Some(edge) });
    }
    let faces: BTreeSet<FaceId> = body.solid_faces(solid).into_iter().collect();
    let rims: BTreeSet<EdgeId> = faces.iter().filter_map(|&face| body.faces.get(face)).flat_map(|face| &face.inners).flat_map(|&ring| body.loop_coedges(ring)).filter_map(|coedge| body.coedges.get(coedge).map(|coedge| coedge.edge)).collect();
    if let Some(&edge) = edges.iter().find(|edge| rims.contains(edge)) {
        return Err(BlendBlock { reason: BlendReason::HoleRim, edge: Some(edge) });
    }
    Probe::new(body, &hood, &faces, edges, spec)?.analysis()
}

/// 📏️ The length of a straight edge or a circular one; no other edge has an exact blend.
fn span(body: &Body, edge: EdgeId) -> Option<f64> {
    let ent = body.edges.get(edge)?;
    match body.curves3.get(ent.curve)? {
        Curve3::Line { dir, .. } => Some((ent.range.1 - ent.range.0).abs() * dir.norm()),
        Curve3::Circle { radius, .. } => Some((ent.range.1 - ent.range.0).abs() * radius),
        _ => None,
    }
}

/// 🚫️ The block a failed build stands for: its own reason, or a corner or face without an exact blend.
fn block(error: &KernelError, edge: Option<EdgeId>) -> BlendBlock {
    BlendBlock { reason: BlendReason::of(error).unwrap_or(BlendReason::CornerSkewed), edge }
}

/// 🔬️ The blend built small on the untouched solid: patches and corners, whose points give the rate of every moving point.
struct Probe<'a> {
    body: &'a Body,
    hood: &'a Neighbourhood,
    size: f64,
    spec: BlendSpec,
    patches: BTreeMap<EdgeId, Patch>,
    corners: BTreeMap<VertexId, Corner>,
}

/// 🏃️ An edge between two moving points. `rail` marks a tangency line, with the face it runs on.
struct Moving {
    edge: EdgeId,
    vertices: [VertexId; 2],
    ends: [BlendPoint; 2],
    rail: Option<FaceId>,
}

impl<'a> Probe<'a> {
    fn new(body: &'a Body, hood: &'a Neighbourhood, faces: &BTreeSet<FaceId>, edges: &[EdgeId], spec: BlendSpec) -> Result<Self, BlendBlock> {
        let selected: BTreeSet<EdgeId> = edges.iter().copied().collect();
        let mut shortest = f64::INFINITY;
        for &edge in &selected {
            shortest = shortest.min(span(body, edge).ok_or(BlendBlock { reason: BlendReason::EdgeCurved, edge: Some(edge) })?);
        }
        let size = PROBE * shortest;
        let spec = spec.resized(size);
        let mut incident: BTreeMap<VertexId, Vec<EdgeId>> = BTreeMap::new();
        let mut patches = BTreeMap::new();
        for &edge in &selected {
            let patch = build_patch(body, edge, faces, spec).map_err(|error| block(&error, Some(edge)))?;
            for vertex in patch.end_vertex.into_iter().take(if patch.closed { 1 } else { 2 }) {
                incident.entry(vertex).or_default().push(edge);
            }
            patches.insert(edge, patch);
        }
        let mut corners = BTreeMap::new();
        for (vertex, here) in &incident {
            let corner = build_corner(body, *vertex, here, &patches, faces, spec).map_err(|error| block(&error, here.first().copied()))?;
            corners.insert(*vertex, corner);
        }
        for (edge, patch) in &mut patches {
            trim_patch(body, *edge, patch, &corners).map_err(|error| block(&error, Some(*edge)))?;
        }
        Ok(Self { body, hood, size, spec, patches, corners })
    }

    fn position(&self, vertex: VertexId) -> Pnt3 {
        self.body.vertices.get(vertex).map_or(Pnt3::default(), |vertex| vertex.position)
    }

    fn moving(&self, at: Pnt3, point: Pnt3) -> BlendPoint {
        BlendPoint { at, rate: (point - at) * (1.0 / self.size) }
    }

    /// 🏃️ Where `vertex` goes on `face`; a vertex no blend reaches stays.
    fn corner_point(&self, vertex: VertexId, faces: &[FaceId]) -> BlendPoint {
        let at = self.position(vertex);
        let point = self.corners.get(&vertex).and_then(|corner| faces.iter().find_map(|face| corner.points.get(face)));
        self.moving(at, point.copied().unwrap_or(at))
    }

    /// 🏃️ Every straight edge a blend moves: the shortened or lengthened third edges and both tangency lines of each patch.
    fn moving_edges(&self) -> Vec<Moving> {
        let mut out = Vec::new();
        for edge in self.hood.edges() {
            let Some(ent) = self.body.edges.get(edge) else { continue };
            if ent.v0 == ent.v1 || !matches!(self.body.curves3.get(ent.curve), Some(Curve3::Line { .. })) {
                continue;
            }
            let vertices = [ent.v0, ent.v1];
            let faces = self.hood.faces_of(edge);
            if self.patches.contains_key(&edge) {
                out.extend(faces.iter().map(|face| Moving { edge, vertices, ends: vertices.map(|vertex| self.corner_point(vertex, &[*face])), rail: Some(*face) }));
            } else {
                out.push(Moving { edge, vertices, ends: vertices.map(|vertex| self.corner_point(vertex, faces)), rail: None });
            }
        }
        out
    }

    fn largest(&self) -> f64 {
        let moving = self.moving_edges();
        let mut largest = f64::INFINITY;
        for edge in &moving {
            let span = edge.ends[1].at - edge.ends[0].at;
            let length = span.norm();
            let shrink = -(edge.ends[1].rate - edge.ends[0].rate).dot(span) / length;
            if shrink > 1e-12 {
                largest = largest.min((length - SHORTEST) / shrink);
            }
        }
        for patch in self.patches.values() {
            largest = largest.min(self.clearance(patch));
        }
        largest.min(self.collision(&moving))
    }

    /// 📏️ The size at which the blend of `patch` reaches the first edge it does not move, or closes its own circle. A closed
    /// blend also shares the face between itself and another blend in proportion to how far each one reaches.
    fn clearance(&self, patch: &Patch) -> f64 {
        let section = Section::of(self, patch);
        let mut largest = section.closing;
        for edge in self.hood.edges() {
            let Some(ent) = self.body.edges.get(edge) else { continue };
            let other = self.patches.get(&edge);
            let ends = [ent.v0, ent.v1];
            let own = if patch.closed { ends.contains(&patch.end_vertex[0]) } else { other.is_some() || ends.iter().any(|vertex| self.corners.contains_key(vertex)) };
            if own {
                continue;
            }
            let share = other.map_or(1.0, |other| {
                let Some((mine, theirs)) = patch.faces.iter().enumerate().find_map(|(mine, face)| other.faces.iter().position(|held| held == face).map(|theirs| (mine, theirs))) else { return 1.0 };
                section.reach[mine] / (section.reach[mine] + Section::of(self, other).reach[theirs])
            });
            let Some(curve) = self.body.curves3.get(ent.curve) else { continue };
            let straight = matches!(curve, Curve3::Line { .. }) && !patch.closed;
            let chords = if straight { 1 } else { CHORDS };
            let at = |index: usize| curve.eval(ent.range.0 + (ent.range.1 - ent.range.0) * index as f64 / chords as f64);
            for index in 0..chords {
                if let Some(size) = section.reached(at(index), at(index + 1)) {
                    largest = largest.min(size * share - SHORTEST);
                }
            }
        }
        largest
    }

    /// 📏️ The size at which a tangency line meets another moving edge of its face that is not its neighbour.
    fn collision(&self, moving: &[Moving]) -> f64 {
        let mut by_face: BTreeMap<FaceId, Vec<&Moving>> = BTreeMap::new();
        for edge in moving {
            match edge.rail {
                Some(face) => by_face.entry(face).or_default().push(edge),
                None => self.hood.faces_of(edge.edge).iter().for_each(|face| by_face.entry(*face).or_default().push(edge)),
            }
        }
        let mut largest = f64::INFINITY;
        for (face, edges) in by_face {
            if edges.iter().all(|edge| edge.rail.is_none()) {
                continue;
            }
            let Some(Surface::Plane { frame }) = self.body.faces.get(face).and_then(|face| self.body.surfaces.get(face.surface)) else { continue };
            let flat = |point: &BlendPoint| {
                let (at, rate) = (frame.to_local(point.at), frame.to_local_vector(point.rate));
                (Vec2::new(at.x, at.y), Vec2::new(rate.x, rate.y))
            };
            for (index, one) in edges.iter().enumerate() {
                for other in &edges[index + 1..] {
                    if (one.rail.is_none() && other.rail.is_none()) || one.vertices.iter().any(|vertex| other.vertices.contains(vertex)) {
                        continue;
                    }
                    for (points, line) in [(one, other), (other, one)] {
                        for point in &points.ends {
                            if let Some(size) = first_contact(flat(point), flat(&line.ends[0]), flat(&line.ends[1])) {
                                largest = largest.min(size - SHORTEST);
                            }
                        }
                    }
                }
            }
        }
        largest
    }

    fn analysis(&self) -> Result<BlendAnalysis, BlendBlock> {
        let largest = self.largest();
        let mut edges = Vec::with_capacity(self.patches.len());
        let mut lines = Vec::new();
        for (edge, patch) in &self.patches {
            let section = Section::of(self, patch);
            let gone = BlendBlock { reason: BlendReason::EdgeGone, edge: Some(*edge) };
            let ent = self.body.edges.get(*edge).ok_or(gone)?;
            let curve = self.body.curves3.get(ent.curve).ok_or(gone)?;
            let middle = curve.eval(0.5 * (ent.range.0 + ent.range.1));
            let grips = [0, 1].map(|side| BlendPoint { at: middle, rate: section.directions_at(middle)[side] * section.reach[side] });
            edges.push(BlendEdge { edge: *edge, convex: patch.convex, length: span(self.body, *edge).ok_or(gone)?, grips });
            if patch.closed {
                for side in 0..2 {
                    lines.push((0..=CHORDS).map(|index| {
                        let at = curve.eval(ent.range.0 + (ent.range.1 - ent.range.0) * index as f64 / CHORDS as f64);
                        BlendPoint { at, rate: section.directions_at(at)[side] * section.reach[side] }
                    }).collect());
                }
                continue;
            }
            let vertices = patch.end_vertex;
            for face in patch.faces {
                lines.push(vertices.iter().map(|vertex| self.corner_point(*vertex, &[face])).collect());
            }
            for slot in 0..2 {
                let chords = if matches!(self.spec, BlendSpec::Chamfer(..)) { 1 } else { END_CHORDS };
                let at = self.position(vertices[slot]);
                for (end, (from, to), _) in patch.end_pieces(slot) {
                    lines.push((0..=chords).map(|index| self.moving(at, end.eval(from + (to - from) * index as f64 / chords as f64))).collect());
                }
            }
        }
        Ok(BlendAnalysis { largest, edges, lines })
    }
}

/// 📐️ The cross section of one patch: the edge point, the two directions into its faces, how far a blend of size one
/// reaches along each, and the half spaces that bound the blend along the edge.
struct Section {
    at: Pnt3,
    directions: [Vec3; 2],
    reach: [f64; 2],
    bounds: Vec<(Pnt3, Vec3)>,
    round: bool,
    circle: Option<Circle>,
    closing: f64,
}

/// ⭕️ The circle a closed edge runs on, with the cylinder's direction and which way the plane side runs from the wall.
struct Circle {
    center: Pnt3,
    axis: Vec3,
    lateral: usize,
    inward: f64,
}

impl Section {
    fn of(probe: &Probe<'_>, patch: &Patch) -> Self {
        let round = probe.spec.fillet_radius().is_some();
        let seam = probe.position(patch.end_vertex[0]);
        let sides = [0, 1].map(|side| patch.tangency(side));
        let circle = match (&sides[0], &sides[1]) {
            (Curve3::Circle { frame, radius }, Curve3::Circle { frame: other, radius: far }) => {
                let axis = frame.z;
                let rim = {
                    let offset = seam - frame.origin;
                    (offset - axis * offset.dot(axis)).norm()
                };
                let lateral = usize::from((radius - rim).abs() > (far - rim).abs());
                let plane_radius = if lateral == 0 { *far } else { *radius };
                let center = if lateral == 0 { other.origin } else { frame.origin };
                Some(Circle { center, axis, lateral, inward: if plane_radius < rim { 1.0 } else { -1.0 } })
            }
            _ => None,
        };
        let steps = [0, 1].map(|side| match (&circle, &sides[side]) {
            (None, Curve3::Line { origin, dir }) => {
                let offset = *origin - seam;
                offset - *dir * (offset.dot(*dir) / dir.norm_sq())
            }
            _ => sides[side].eval(0.0) - seam,
        });
        let lengths = steps.map(|step| step.norm());
        let directions = [0, 1].map(|side| steps[side] * (1.0 / lengths[side].max(f64::MIN_POSITIVE)));
        let bounds = if circle.is_some() {
            Vec::new()
        } else {
            let axis = match &sides[0] {
                Curve3::Line { dir, .. } => *dir,
                _ => Vec3::ZERO,
            };
            [0, 1]
                .map(|slot| {
                    let (here, there) = (probe.position(patch.end_vertex[slot]), probe.position(patch.end_vertex[1 - slot]));
                    let corner = &probe.corners[&patch.end_vertex[slot]];
                    let normal = corner.cap.and_then(|cap| face_plane(probe.body, cap).ok()).map_or(axis, |(_, normal)| normal);
                    (here, if (there - here).dot(normal) < 0.0 { -normal } else { normal })
                })
                .to_vec()
        };
        let closing = circle.as_ref().filter(|circle| circle.inward > 0.0).map_or(f64::INFINITY, |circle| {
            let offset = seam - circle.center;
            let side = 1 - circle.lateral;
            ((offset - circle.axis * offset.dot(circle.axis)).norm() - SHORTEST) / (lengths[side] / probe.size)
        });
        Self { at: seam, directions, reach: lengths.map(|length| length / probe.size), bounds, round, circle, closing }
    }

    /// 📐️ The two directions into the faces at a point of the edge; along a circle they turn with it.
    fn directions_at(&self, point: Pnt3) -> [Vec3; 2] {
        let Some(circle) = &self.circle else { return self.directions };
        let offset = point - circle.center;
        let radial = (offset - circle.axis * offset.dot(circle.axis)).normalized().unwrap_or(Vec3::ZERO);
        let mut out = self.directions;
        out[1 - circle.lateral] = radial * -circle.inward;
        out
    }

    /// 📐️ How far `point` lies along each of the two directions.
    fn shares(&self, point: Pnt3) -> [f64; 2] {
        if let Some(circle) = &self.circle {
            let (offset, start) = (point - circle.center, self.at - circle.center);
            let across = |v: Vec3| (v - circle.axis * v.dot(circle.axis)).norm();
            let mut out = [0.0; 2];
            out[circle.lateral] = (point - self.at).dot(self.directions[circle.lateral]);
            out[1 - circle.lateral] = (across(start) - across(offset)) * circle.inward;
            return out;
        }
        let offset = point - self.at;
        let cosine = self.directions[0].dot(self.directions[1]);
        let (a, b) = (offset.dot(self.directions[0]), offset.dot(self.directions[1]));
        let scale = 1.0 / (1.0 - cosine * cosine);
        [(a - cosine * b) * scale, (b - cosine * a) * scale]
    }

    /// 📏️ The size at which the blend reaches a point between the two faces: linear for a flat cut, and for a ball the
    /// larger of the two sizes whose circle passes through the point.
    fn size_at(&self, shares: [f64; 2]) -> f64 {
        if !self.round {
            return shares[0] / self.reach[0] + shares[1] / self.reach[1];
        }
        let cosine = if self.circle.is_some() { 0.0 } else { self.directions[0].dot(self.directions[1]) };
        let along = |a: [f64; 2], b: [f64; 2]| a[0] * b[0] + a[1] * b[1] + cosine * (a[0] * b[1] + a[1] * b[0]);
        let center = [1.0 / (1.0 - cosine * cosine).sqrt(); 2];
        let (square, mixed, bend) = (along(shares, shares), along(shares, center), along(center, center) - 1.0);
        (mixed + (mixed * mixed - bend * square).max(0.0).sqrt()) / bend
    }

    /// 📏️ The smallest size at which the blend reaches the segment, if it lies beside the edge at all.
    fn reached(&self, from: Pnt3, to: Pnt3) -> Option<f64> {
        let (a, b) = (self.shares(from), self.shares(to));
        let (mut low, mut high) = (0.0f64, 1.0f64);
        let mut clip = |start: f64, end: f64| {
            let (start, end) = (start + DIR_EPS, end + DIR_EPS);
            if start < 0.0 && end < 0.0 {
                low = 2.0;
            } else if start < 0.0 {
                low = low.max(start / (start - end));
            } else if end < 0.0 {
                high = high.min(start / (start - end));
            }
        };
        clip(a[0], b[0]);
        clip(a[1], b[1]);
        for (at, normal) in &self.bounds {
            clip((from - *at).dot(*normal), (to - *at).dot(*normal));
        }
        (low <= high).then(|| [low, high].map(|at| self.size_at([a[0] + (b[0] - a[0]) * at, a[1] + (b[1] - a[1]) * at])).into_iter().fold(f64::INFINITY, f64::min))
    }
}

/// 💥️ The first size above zero at which a moving point lies on a segment between two moving points, in the plane.
fn first_contact(point: (Vec2, Vec2), from: (Vec2, Vec2), to: (Vec2, Vec2)) -> Option<f64> {
    let (span, span_rate) = (to.0 - from.0, to.1 - from.1);
    let (offset, offset_rate) = (point.0 - from.0, point.1 - from.1);
    let (square, linear, constant) = (span_rate.cross(offset_rate), span.cross(offset_rate) + span_rate.cross(offset), span.cross(offset));
    let roots = if square.abs() < 1e-12 {
        if linear.abs() < 1e-12 { return None }
        [-constant / linear; 2]
    } else {
        let under = linear * linear - 4.0 * square * constant;
        if under < 0.0 { return None }
        [(-linear - under.sqrt()) / (2.0 * square), (-linear + under.sqrt()) / (2.0 * square)]
    };
    let on_segment = |size: f64| {
        let (span, offset) = (span + span_rate * size, offset + offset_rate * size);
        let share = if span.norm_sq() > 0.0 { span.dot(offset) / span.norm_sq() } else { 0.0 };
        (-DIR_EPS..=1.0 + DIR_EPS).contains(&share)
    };
    roots.into_iter().filter(|size| *size > DIR_EPS && on_segment(*size)).fold(None, |best: Option<f64>, size| Some(best.map_or(size, |best| best.min(size))))
}
// #endregion 🔖️Analysis
