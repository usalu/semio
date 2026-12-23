//! 🎯️ Point probe: the one point-in-solid of the boolean, one (point, face) test per unit. See [`super`].

use super::*;
use semio_framework_3d_brep_construction::staged::Rung;

/// 🔀 Six fixed irrational-ish ray directions for the retry consensus of [`PointProbe`], half of them towards negative `z`
/// so that no single damaged face can shadow every vote.
const RAY_DIRECTIONS: [[f64; 3]; 6] = [
    [0.573_576_436_351_046, 0.740_535_693_464_567_5, 0.350_889_803_483_932_2],
    [0.350_889_803_483_932_2, -0.573_576_436_351_046, -0.740_535_693_464_567_5],
    [0.267_261_241_941_149_4, 0.534_522_483_882_298_8, 0.801_783_725_737_219],
    [-0.577_350_269_189_625_8, -0.577_350_269_189_625_8, -0.577_350_269_189_625_7],
    [0.308_608_313_448_298, 0.904_511_432_523_735, 0.293_892_626_045_885],
    [-0.843_391_445_261_857, -0.214_298_755_144_806, -0.491_975_172_042_98],
];

/// 🧭️ The test the next unit runs.
#[derive(Clone, Copy)]
enum Stage {
    Closest(usize),
    Ray(usize, usize),
}

/// 🎯️ Where `point` lies against `solid`: within `tol` of a face it is on the boundary, otherwise rays vote by crossing
/// parity and two equal votes decide. Every trim test goes through [`point_in_face_uv_periodic`] with the `(u, v)` of the
/// hit, because `classification::point_in_solid` misses every hit on a sphere bounded by its seam and poles alone.
pub struct PointProbe {
    point: Pnt3,
    tol: f64,
    faces: Vec<FaceId>,
    stage: Stage,
    nearest: f64,
    hits: Vec<f64>,
    votes: (u32, u32),
}

impl PointProbe {
    /// 🎟️ Plans the probe; no test runs yet.
    pub fn new(body: &Body, solid: SolidId, point: Pnt3, tol: f64) -> Self {
        Self { point, tol, faces: body.solid_faces(solid), stage: Stage::Closest(0), nearest: f64::INFINITY, hits: Vec::new(), votes: (0, 0) }
    }

    /// ⏱️ One (point, face) test. `None`: more to do. `Some`: the verdict, after which the probe is spent.
    pub fn advance(&mut self, body: &Body) -> Option<Result<PointClassification, KernelError>> {
        match self.stage {
            Stage::Closest(index) => self.closest(body, index),
            Stage::Ray(ray, index) => self.ray(body, ray, index).map(Ok).or_else(|| self.undecided()),
        }
    }

    /// 🪜️ Releases at most one buffer and returns `true` once a call finds none left.
    pub fn close(&mut self) -> bool {
        !(self.faces.release() || self.hits.release())
    }

    fn closest(&mut self, body: &Body, index: usize) -> Option<Result<PointClassification, KernelError>> {
        let Some(&face) = self.faces.get(index) else { return Some(Err(KernelError::MissingEntity("solid has no faces".into()))) };
        match closest_point_on_face(body, face, self.point) {
            Ok((_, distance)) => self.nearest = self.nearest.min(distance),
            Err(error) => return Some(Err(error)),
        }
        if index + 1 < self.faces.len() {
            self.stage = Stage::Closest(index + 1);
            return None;
        }
        if self.nearest <= self.tol {
            return Some(Ok(PointClassification::OnBoundary));
        }
        self.stage = Stage::Ray(0, 0);
        None
    }

    fn ray(&mut self, body: &Body, ray: usize, index: usize) -> Option<PointClassification> {
        let raw = *RAY_DIRECTIONS.get(ray)?;
        let direction = Vec3::new(raw[0], raw[1], raw[2]);
        let grazing = self.faces.get(index).copied().is_some_and(|face| self.cross(body, face, direction));
        if !grazing && index + 1 < self.faces.len() {
            self.stage = Stage::Ray(ray, index + 1);
            return None;
        }
        if !grazing {
            if self.crossings() % 2 == 1 {
                self.votes.0 += 1;
            } else {
                self.votes.1 += 1;
            }
            if self.votes.0 >= 2 {
                return Some(PointClassification::Inside);
            }
            if self.votes.1 >= 2 {
                return Some(PointClassification::Outside);
            }
        }
        self.hits.clear();
        self.stage = Stage::Ray(ray + 1, 0);
        None
    }

    /// ☄️ Collects the trimmed hits of one ray on one face; `true` when the ray grazes it and proves nothing.
    fn cross(&mut self, body: &Body, face: FaceId, direction: Vec3) -> bool {
        let Some(face_data) = body.faces.get(face) else { return false };
        let Some(surface) = body.surfaces.get(face_data.surface) else { return false };
        let ray = semio_framework_3d_brep_curve::Curve3::Line { origin: self.point, dir: direction };
        let Ok(hits) = intersect_curve_surface(&ray, surface, self.tol) else { return true };
        for hit in hits {
            if hit.t <= 1e-9 {
                continue;
            }
            if surface.normal(hit.u, hit.v).and_then(|normal| normal.normalized()).is_some_and(|normal| normal.dot(direction).abs() < 1e-6) {
                return true;
            }
            if point_in_face_uv_periodic(body, face, Pnt2::new(hit.u, hit.v), self.tol) {
                self.hits.push(hit.t);
            }
        }
        false
    }

    fn crossings(&mut self) -> u32 {
        self.hits.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let merge = self.tol * 10.0;
        let mut crossings = 0u32;
        let mut last: Option<f64> = None;
        for &t in &self.hits {
            if last.is_none_or(|last| (t - last).abs() > merge) {
                crossings += 1;
                last = Some(t);
            }
        }
        crossings
    }

    /// 🤷️ The answer once every direction has run without two equal votes; `None` while directions remain.
    fn undecided(&self) -> Option<Result<PointClassification, KernelError>> {
        let Stage::Ray(ray, _) = self.stage else { return None };
        if ray < RAY_DIRECTIONS.len() {
            return None;
        }
        Some(match self.votes.0.cmp(&self.votes.1) {
            std::cmp::Ordering::Greater => Ok(PointClassification::Inside),
            std::cmp::Ordering::Less => Ok(PointClassification::Outside),
            std::cmp::Ordering::Equal => Err(KernelError::Operation("local point classification: every retry direction was grazing or degenerate".into())),
        })
    }
}

/// ♾️ [`PointProbe`] driven to its verdict.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn local_point_in_solid(body: &Body, solid: SolidId, point: Pnt3, tol: f64) -> Result<PointClassification, KernelError> {
    let mut probe = PointProbe::new(body, solid, point, tol);
    loop {
        if let Some(verdict) = probe.advance(body) {
            return verdict;
        }
    }
}
