//! 🫙️ The stepped sampling proof that one solid lies inside another. See [`super`].

use super::*;
use semio_framework_3d_brep_construction::staged::Rung;

// #region 🔖️Containment
/// 🧭️ What the next unit of a [`Containment`] does.
enum Proof {
    Vertices(usize),
    Samples(usize),
    Points { next: usize, probe: Option<PointProbe> },
}

/// 🫙️ Whether every sample of `inner`'s boundary ([`face_vertex_positions`], then [`face_probe_points`]) classifies inside
/// `outer`: a sampling containment proof, not a box heuristic. `strict` rejects samples on the boundary too, so `inner` can
/// only be a genuine cavity of `outer`.
pub struct Containment {
    inner: SolidId,
    outer: SolidId,
    tol: f64,
    strict: bool,
    faces: Vec<FaceId>,
    seen_vertices: HashSet<VertexId>,
    seen_edges: HashSet<EdgeId>,
    points: Vec<Pnt3>,
    proof: Proof,
}

impl Containment {
    /// 🎟️ Plans the proof; nothing is sampled yet.
    pub fn new(body: &Body, inner: SolidId, outer: SolidId, tol: f64, strict: bool) -> Self {
        Self { inner, outer, tol, strict, faces: body.solid_faces(inner), seen_vertices: HashSet::new(), seen_edges: HashSet::new(), points: Vec::new(), proof: Proof::Vertices(0) }
    }

    /// ⏱️ One face of `inner` sampled, or one [`PointProbe`] unit.
    pub fn advance(&mut self, body: &Body) -> Option<Result<bool, KernelError>> {
        match &mut self.proof {
            Proof::Vertices(index) => match self.faces.get(*index) {
                Some(&face) => {
                    face_vertex_positions(body, face, &mut self.seen_vertices, &mut self.points);
                    *index += 1;
                    None
                }
                None => {
                    self.proof = Proof::Samples(0);
                    None
                }
            },
            Proof::Samples(index) => match self.faces.get(*index) {
                Some(&face) => {
                    face_probe_points(body, face, self.tol, &mut self.seen_edges, &mut self.points);
                    *index += 1;
                    None
                }
                None => {
                    self.proof = Proof::Points { next: 0, probe: None };
                    None
                }
            },
            Proof::Points { next, probe } => {
                let Some(&point) = self.points.get(*next) else { return Some(Ok(false)) };
                let (outer, tol) = (self.outer, self.tol);
                let current = probe.get_or_insert_with(|| PointProbe::new(body, outer, point, tol));
                let held = match current.advance(body)? {
                    Ok(PointClassification::Inside) => true,
                    Ok(PointClassification::OnBoundary) => !self.strict,
                    Ok(PointClassification::Outside) => false,
                    Err(error) => return Some(Err(error)),
                };
                *probe = None;
                *next += 1;
                (!held || *next >= self.points.len()).then_some(Ok(held))
            }
        }
    }

    /// 🪜️ Releases at most one buffer and returns `true` once a call finds none left.
    pub fn close(&mut self) -> bool {
        if let Proof::Points { probe: Some(probe), .. } = &mut self.proof {
            if !probe.close() {
                return false;
            }
        }
        !(self.faces.release() || self.seen_vertices.release() || self.seen_edges.release() || self.points.release())
    }
}

/// ♾️ [`Containment`] driven to its verdict: every sample inside `outer` or on it.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn solid_wholly_inside(body: &Body, inner: SolidId, outer: SolidId, tol: f64) -> Result<bool, KernelError> {
    let mut containment = Containment::new(body, inner, outer, tol, false);
    loop {
        if let Some(verdict) = containment.advance(body) {
            return verdict;
        }
    }
}
// #endregion 🔖️Containment
