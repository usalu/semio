//! 🩹️ Blend patches: the blend spec, the end trim, the patch record and the cylinder, chamfer plane, cone and cap patch builders. See [`super`].

use super::*;

// #region 🔖️Patch
/// 🎨️ What one blend call builds along every selected edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum BlendSpec {
    /// 🎨️ Rolling ball of one radius.
    Fillet(f64),
    /// 🎨️ Rolling ball whose radius runs linearly from the edge's start to its end.
    VariableFillet(f64, f64),
    /// 🎨️ Cutting plane at the first distance along `faces[0]` and the second along `faces[1]`.
    Chamfer(f64, f64),
    /// 🎨️ Rolling ball along a cap arc whose radius passes from the edge's start to its end.
    Ramp(f64, f64),
}

impl BlendSpec {
    /// 🎨️ The two amounts of the spec, a fillet's radius twice.
    pub(super) fn amounts(&self) -> [f64; 2] {
        match *self {
            BlendSpec::Fillet(r) => [r, r],
            BlendSpec::VariableFillet(a, b) | BlendSpec::Chamfer(a, b) | BlendSpec::Ramp(a, b) => [a, b],
        }
    }

    /// 🎨️ The same blend with every amount multiplied by `factor`.
    pub(super) fn scaled(&self, factor: f64) -> Self {
        match *self {
            BlendSpec::Fillet(r) => BlendSpec::Fillet(r * factor),
            BlendSpec::VariableFillet(a, b) => BlendSpec::VariableFillet(a * factor, b * factor),
            BlendSpec::Chamfer(a, b) => BlendSpec::Chamfer(a * factor, b * factor),
            BlendSpec::Ramp(a, b) => BlendSpec::Ramp(a * factor, b * factor),
        }
    }

    /// 📐️ The same shape at another size; a varying or ramped radius answers as a constant one.
    pub(super) fn resized(&self, size: f64) -> Self {
        match *self {
            BlendSpec::Chamfer(first, second) => BlendSpec::Chamfer(size, size * second / first),
            _ => BlendSpec::Fillet(size),
        }
    }

    pub(super) fn fillet_radius(&self) -> Option<f64> {
        match self {
            BlendSpec::Fillet(r) => Some(*r),
            _ => None,
        }
    }
}

/// 🎨️ How one end of a patch is trimmed: at an iso-line of the run direction (every constant-radius
/// case — the cap plane there is perpendicular to the patch's own axis, so the trim IS a cross
/// section), or, for a variable-radius cone whose axis tilts away from the edge, at the exact conic
/// its cap plane cuts out of it.
#[derive(Clone, Debug)]
pub(super) enum EndTrim {
    Iso(f64),
    Conic(Curve3),
    Chain(Vec<Piece>),
}

/// 🎨️ One blend patch: its analytic support plus the parametric addresses of its four boundaries.
/// `cross` is the parameter held fixed along each face's TANGENCY curve (so that curve is
/// `isocurve(cross_dir, cross[i])`, parametrized by the run parameter); the patch's two END curves
/// run the other way, from `cross[0]` to `cross[1]`. Every analytic kind built here fits that
/// shape, which is what lets one assembly routine serve fillets and chamfers, cylinders, cones,
/// tori and planes alike.
pub(super) struct Patch {
    pub(super) edge: EdgeId,
    pub(super) faces: [FaceId; 2],
    pub(super) surface: Surface,
    cross_dir: IsoDirection,
    pub(super) cross: [f64; 2],
    /// 🎨️ `true` for a band closed in the run direction (a blended circular cap edge), whose two
    /// "ends" are one seam curve traversed twice.
    pub(super) closed: bool,
    /// 🎨️ The original edge's endpoint vertices in run order; both are the seam vertex for a
    /// closed band.
    pub(super) end_vertex: [VertexId; 2],
    /// 🎨️ The run range each face's tangency curve keeps, after trimming. Identical for both faces
    /// except on a variable-radius cone.
    pub(super) run: [(f64, f64); 2],
    pub(super) ends: [EndTrim; 2],
    /// 📐️ How far the support keeps from its true surface; zero for an analytic one.
    pub(super) tolerance: f64,
    /// 🎨️ `true` where the solid turns outward at the edge, so that the blend removes material.
    pub(super) convex: bool,
    /// 🎨️ Whether the support's own `du × dv` points into the solid.
    pub(super) flipped: bool,
}

impl Patch {
    pub(super) fn run_dir(&self) -> IsoDirection {
        match self.cross_dir {
            IsoDirection::U => IsoDirection::V,
            IsoDirection::V => IsoDirection::U,
        }
    }
    /// 🎨️ `1.0` on an outward edge, `-1.0` on an inward one.
    pub(super) fn sense(&self) -> f64 {
        if self.convex { 1.0 } else { -1.0 }
    }
    /// 🎨️ The tangency curve on `faces[i]`, parametrized by the run parameter.
    pub(super) fn tangency(&self, i: usize) -> Curve3 {
        self.surface.isocurve(self.cross_dir, self.cross[i])
    }
    /// 🎨️ The stretches of the end at `slot`, running from `faces[0]`'s tangency point to `faces[1]`'s.
    pub(super) fn end_pieces(&self, slot: usize) -> Vec<Piece> {
        match &self.ends[slot] {
            EndTrim::Iso(w) => vec![(self.surface.isocurve(self.run_dir(), *w), (self.cross[0], self.cross[1]), false)],
            EndTrim::Conic(curve) => vec![(curve.clone(), (0.0, 1.0), false)],
            EndTrim::Chain(pieces) => pieces.clone(),
        }
    }
    /// 🎨️ Whether the ring `[tangency 0, end@hi, tangency 1, end@lo]` walks the patch's `(u, v)`
    /// rectangle counter-clockwise — i.e. with `du × dv` toward the viewer, whichever side of the solid
    /// that is. Swapping the roles of `u` and `v` reverses a rectangle's
    /// orientation, so the answer flips with `cross_dir`.
    pub(super) fn ring_is_ccw(&self) -> bool {
        match self.cross_dir {
            IsoDirection::U => self.cross[1] < self.cross[0],
            IsoDirection::V => self.cross[1] > self.cross[0],
        }
    }
}

/// 🎨️ The distinct solid faces that use `edge` — one for a seam a single face uses twice, two for an
/// ordinary manifold edge.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn edge_faces(body: &Body, solid_faces: &BTreeSet<FaceId>, edge: EdgeId) -> Vec<FaceId> {
    let mut faces = Vec::new();
    for cid in body.edge_coedges(edge) {
        if let Some(c) = body.coedges.get(cid) {
            if let Some(lp) = body.loops.get(c.loop_id) {
                if solid_faces.contains(&lp.face) && !faces.contains(&lp.face) {
                    faces.push(lp.face);
                }
            }
        }
    }
    faces
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn edge_two_faces(body: &Body, solid_faces: &BTreeSet<FaceId>, edge: EdgeId) -> Result<(FaceId, FaceId), KernelError> {
    let faces = edge_faces(body, solid_faces, edge);
    if faces.len() != 2 {
        return Err(KernelError::Operation("blend edge must be shared by exactly two distinct faces".into()));
    }
    Ok((faces[0], faces[1]))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn coedge_on_face(body: &Body, edge: EdgeId, face: FaceId) -> Option<CoedgeId> {
    body.edge_coedges(edge).into_iter().find(|&cid| body.coedges.get(cid).and_then(|c| body.loops.get(c.loop_id)).map(|lp| lp.face) == Some(face))
}

/// 🎨️ The direction `edge` is traversed in seen from outside the solid with `face` on its left: a `flipped`
/// face stores its loop the other way round.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn traversal_direction(body: &Body, edge: EdgeId, face: FaceId) -> Result<Vec3, KernelError> {
    let cid = coedge_on_face(body, edge, face).ok_or_else(|| KernelError::Operation("blend edge has no coedge on its own face".into()))?;
    let forward = body.coedges.get(cid).unwrap().forward;
    let ent = body.edges.get(edge).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
    let curve = body.curves3.get(ent.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?;
    let sense = if ent.range.1 >= ent.range.0 { 1.0 } else { -1.0 };
    let tangent = curve.d1(0.5 * (ent.range.0 + ent.range.1)) * sense;
    let flipped = body.faces.get(face).is_some_and(|face| face.flipped);
    unit(if forward != flipped { tangent } else { -tangent }, "edge traversal direction")
}

/// 🎨️ Builds the analytic patch for one selected edge, choosing the support from the pair of
/// adjacent surfaces and refusing — never approximating — anything else.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn build_patch(body: &Body, edge: EdgeId, solid_faces: &BTreeSet<FaceId>, spec: BlendSpec) -> Result<Patch, KernelError> {
    let (f0, f1) = edge_two_faces(body, solid_faces, edge)?;
    let ent = body.edges.get(edge).ok_or_else(|| KernelError::MissingEntity("edge".into()))?.clone();
    let curve = body.curves3.get(ent.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?.clone();
    let mid = curve.eval(0.5 * (ent.range.0 + ent.range.1));
    let m0 = outward_normal_at(body, f0, mid)?;
    let m1 = outward_normal_at(body, f1, mid)?;
    let s0 = body.surfaces.get(body.faces.get(f0).unwrap().surface).unwrap().clone();
    let s1 = body.surfaces.get(body.faces.get(f1).unwrap().surface).unwrap().clone();
    let base = Patch {
        edge,
        faces: [f0, f1],
        surface: Surface::Plane { frame: Frame3::WORLD },
        cross_dir: IsoDirection::U,
        cross: [0.0, 0.0],
        closed: ent.v0 == ent.v1,
        end_vertex: [ent.v0, ent.v1],
        run: [(0.0, 0.0); 2],
        ends: [EndTrim::Iso(0.0), EndTrim::Iso(0.0)],
        tolerance: 0.0,
        convex: true,
        flipped: false,
    };
    let turn = m0.cross(m1);
    let base = Patch { convex: turn.norm() < FLAT_EPS || turn.dot(traversal_direction(body, edge, f0)?) > 0.0, ..base };
    match (&s0, &s1, &curve) {
        (Surface::Plane { .. }, Surface::Plane { .. }, Curve3::Line { origin, dir }) => {
            if turn.norm() < FLAT_EPS {
                return Err(BlendReason::FacesFlat.into());
            }
            let axis = unit(turn, "dihedral axis")?;
            let along = traversal_direction(body, edge, f0)?;
            let point = *origin + *dir * ent.range.0;
            match spec {
                BlendSpec::Fillet(r) => cylinder_patch(base, point, axis, m0, m1, r),
                BlendSpec::VariableFillet(..) if !base.convex => Err(KernelError::Operation("blend: a varying radius needs an outward edge".into())),
                BlendSpec::VariableFillet(r0, r1) if (r1 - r0).abs() <= DIR_EPS * r0 => cylinder_patch(base, point, axis, m0, m1, r0),
                BlendSpec::VariableFillet(r0, r1) => cone_fillet_patch(base, &curve, ent.range, m0, m1, r0, r1),
                BlendSpec::Chamfer(d0, d1) => chamfer_plane_patch(base, point, axis, along, m0, m1, d0, d1),
                BlendSpec::Ramp(..) => Err(KernelError::Operation("blend: a ramped radius needs a cap arc".into())),
            }
        }
        (Surface::Plane { .. }, Surface::Cylinder { .. }, Curve3::Circle { .. }) => cap_patch(body, base, 1, 0, spec),
        (Surface::Cylinder { .. }, Surface::Plane { .. }, Curve3::Circle { .. }) => cap_patch(body, base, 0, 1, spec),
        (Surface::Plane { .. }, Surface::Plane { .. } | Surface::Cylinder { .. }, _) | (Surface::Cylinder { .. }, Surface::Plane { .. }, _) => Err(BlendReason::EdgeCurved.into()),
        _ => Err(BlendReason::FaceCurved.into()),
    }
}

/// 🎨️ Constant-radius rolling ball between two planes: the ball centres run along the line at
/// distance `r` from both, inside an outward edge and outside an inward one, so the envelope is exactly
/// the cylinder of radius `r` about that line and the two tangency curves are its `u = const` rulings.
/// `centre = p ∓ r(m0+m1)/(1+m0·m1)` is the closed form for "distance `r` from both planes" (each dot
/// product collapses the fraction back to `r`); the frame is pinned with `x` toward face 0, putting face
/// 0's tangency at `u = 0` and face 1's at the dihedral's own exterior angle.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn cylinder_patch(base: Patch, point: Pnt3, axis: Vec3, m0: Vec3, m1: Vec3, r: f64) -> Result<Patch, KernelError> {
    let denom = 1.0 + m0.dot(m1);
    if denom <= 1e-6 {
        return Err(BlendReason::FacesFlat.into());
    }
    let sense = base.sense();
    let origin = point - (m0 + m1) * (sense * r / denom);
    let x = m0 * sense;
    let frame = Frame3 { origin, x, y: axis.cross(x), z: axis };
    let toward = m1 * sense;
    let theta = toward.dot(frame.y).atan2(toward.dot(frame.x));
    let flipped = !base.convex;
    Ok(Patch { surface: Surface::Cylinder { frame, radius: r }, cross_dir: IsoDirection::U, cross: [0.0, theta], flipped, ..base })
}

/// 🎨️ Cutting-plane chamfer between two planes: the two cut lines sit at their distances on each face
/// (`m_i × traversal_i` is that in-face direction) and the chamfer face is the plane through both. `x` runs
/// from cut line 0 to cut line 1 — making them its `u = 0` and `u = |A1 − A0|` iso-lines — and `y` is the
/// dihedral axis.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
#[allow(clippy::too_many_arguments)]
fn chamfer_plane_patch(base: Patch, point: Pnt3, axis: Vec3, along: Vec3, m0: Vec3, m1: Vec3, d0: f64, d1: f64) -> Result<Patch, KernelError> {
    let a0 = point + unit(m0.cross(along), "chamfer in-face direction")? * d0;
    let a1 = point + unit(m1.cross(-along), "chamfer in-face direction")? * d1;
    let cross = a1.distance(a0);
    if cross <= BLEND_EPS {
        return Err(KernelError::Operation("blend: the chamfer distances collapse the cut face".into()));
    }
    let x = unit(a1 - a0, "chamfer cross direction")?;
    let frame = Frame3 { origin: a0, x, y: axis, z: x.cross(axis) };
    let flipped = frame.z.dot(m0 + m1) < 0.0;
    Ok(Patch { surface: Surface::Plane { frame }, cross_dir: IsoDirection::U, cross: [0.0, cross], flipped, ..base })
}

/// 🎨️ Variable-radius rolling ball between two planes: the centres still run along a LINE (both the
/// edge point and the radius are affine in the edge's parameter) with a radius growing linearly
/// along it, so the envelope is exactly the cone of revolution about that line with
/// `sin(half_angle) = dr/ds` — a canal surface of a line is a cone — and the tangency curves are
/// two of its rulings. `v` is distance from the apex, so both tangencies stay iso-lines; the ends,
/// whose cap planes are NOT perpendicular to this tilted axis, are the exact conics of §
/// [`conic_end_trim`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn cone_fillet_patch(base: Patch, curve: &Curve3, range: (f64, f64), m0: Vec3, m1: Vec3, r0: f64, r1: f64) -> Result<Patch, KernelError> {
    let denom = 1.0 + m0.dot(m1);
    if denom <= 1e-6 {
        return Err(KernelError::Operation("blend: the dihedral angle is too flat for a rolling ball".into()));
    }
    let bisector = (m0 + m1) * (1.0 / denom);
    let c0 = curve.eval(range.0) - bisector * r0;
    let c1 = curve.eval(range.1) - bisector * r1;
    let span = c1.distance(c0);
    if span <= BLEND_EPS {
        return Err(KernelError::Operation("blend: the variable-radius spine collapses".into()));
    }
    let slope = (r1 - r0) / span;
    if slope.abs() >= 1.0 - DIR_EPS || slope.abs() <= DIR_EPS {
        return Err(KernelError::Operation("blend: this radius variation has no cone envelope — use a constant radius".into()));
    }
    let (spine, start_radius, base_center) = if slope > 0.0 { (unit(c1 - c0, "variable-fillet spine")?, r0, c0) } else { (unit(c0 - c1, "variable-fillet spine")?, r1, c1) };
    let half_angle = slope.abs().asin();
    let apex = base_center - spine * (start_radius / slope.abs());
    let radial0 = unit(m0 - spine * m0.dot(spine), "cone radial reference")?;
    let frame = Frame3 { origin: apex, x: radial0, y: spine.cross(radial0), z: spine };
    let radial1 = m1 - spine * m1.dot(spine);
    let theta = radial1.dot(frame.y).atan2(radial1.dot(frame.x));
    if !(theta.abs() > DIR_EPS && theta.abs() < PI - DIR_EPS) {
        return Err(KernelError::Operation("blend: the dihedral angle is too flat for a rolling ball".into()));
    }
    Ok(Patch { surface: Surface::Cone { frame, half_angle }, cross_dir: IsoDirection::U, cross: [0.0, theta], ..base })
}

/// 🎨️ The blend of a circular cap edge between a planar cap and its coaxial cylinder: the ball
/// centres run along a CIRCLE coaxial with the cylinder, so a constant-radius fillet's envelope is
/// exactly a torus (tube radius = the fillet radius, tube angle `v` running from the cylinder's
/// tangency at `v = 0` to the cap's at `v = π/2`) and a chamfer's is exactly a cone frustum (whose
/// two tangency circles are `v = const` iso-lines too). The band is closed in the azimuth, so its
/// two ends are one seam curve used twice — the same device `make_cylinder`'s own lateral face uses.
/// A partial arc keeps the same support over its own azimuth, run counter-clockwise about the
/// support's axis.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn cap_patch(body: &Body, base: Patch, lateral_index: usize, plane_index: usize, spec: BlendSpec) -> Result<Patch, KernelError> {
    let lateral = base.faces[lateral_index];
    let plane_face = base.faces[plane_index];
    let ent = body.edges.get(base.edge).unwrap().clone();
    let Curve3::Circle { frame: circle_frame, radius: cap_radius } = body.curves3.get(ent.curve).unwrap().clone() else {
        return Err(KernelError::Operation("blend: expected a circular cap edge".into()));
    };
    let Surface::Cylinder { frame: cyl_frame, radius: cyl_radius } = body.surfaces.get(body.faces.get(lateral).unwrap().surface).unwrap().clone() else {
        return Err(KernelError::Operation("blend: expected a cylindrical face".into()));
    };
    if (cyl_radius - cap_radius).abs() > 1e-9 {
        return Err(KernelError::Operation("blend: the cap circle does not lie on its own cylinder".into()));
    }
    let (_, plane_normal) = face_plane(body, plane_face)?;
    if cyl_frame.z.cross(plane_normal).norm() > DIR_EPS {
        return Err(KernelError::Operation("blend: an exact cap blend needs the cap plane perpendicular to the cylinder axis".into()));
    }
    let into_solid = -plane_normal;
    let mut base = base;
    let mut seam_point = body.vertices.get(ent.v0).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position;
    if !base.closed {
        let middle = body.curves3.get(ent.curve).unwrap().eval(0.5 * (ent.range.0 + ent.range.1));
        if !base.convex {
            return Err(KernelError::Operation("blend: only a full circle or a straight edge has an inward blend".into()));
        }
        let axis = if matches!(spec, BlendSpec::Chamfer(..)) { into_solid } else { plane_normal };
        let sweep = (ent.range.1 - ent.range.0) * circle_frame.z.dot(axis).signum();
        if sweep < 0.0 {
            base.end_vertex = [ent.v1, ent.v0];
            seam_point = body.vertices.get(ent.v1).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position;
        }
        base.run = [(0.0, sweep.abs()); 2];
    }
    let radial = unit(seam_point - circle_frame.origin, "cap seam radial")?;
    let sense = base.sense();
    let wall = if outward_normal_at(body, lateral, seam_point)?.dot(radial) > 0.0 { 1.0 } else { -1.0 };
    let inward = sense * wall;
    if !base.closed && wall < 0.0 {
        return Err(KernelError::Operation("blend: only a full circle blends the rim of a hollow wall".into()));
    }
    let (surface, cross) = match spec {
        BlendSpec::Fillet(r) => {
            let major = cap_radius - inward * r;
            if major <= 0.0 {
                return Err(KernelError::Operation("blend: the fillet radius exceeds the cap radius".into()));
            }
            let frame = Frame3 { origin: circle_frame.origin - plane_normal * (sense * r), x: radial, y: plane_normal.cross(radial), z: plane_normal };
            let lateral_angle = if inward > 0.0 { 0.0 } else { PI };
            let plane_angle = if inward < 0.0 && sense < 0.0 { PI + FRAC_PI_2 } else { sense * FRAC_PI_2 };
            (Surface::Torus { frame, major_radius: major, minor_radius: r }, [lateral_angle, plane_angle])
        }
        BlendSpec::Chamfer(first, second) => {
            let (d_lateral, d_plane) = if lateral_index == 0 { (first, second) } else { (second, first) };
            let reach = cap_radius - inward * d_plane;
            if reach <= 0.0 {
                return Err(KernelError::Operation("blend: the chamfer distance exceeds the cap radius".into()));
            }
            let spine = plane_normal * -wall;
            let slope = d_lateral / d_plane;
            let frame = Frame3 { origin: circle_frame.origin - spine * (reach * slope), x: radial, y: spine.cross(radial), z: spine };
            (Surface::Cone { frame, half_angle: (d_plane / d_lateral).atan() }, [cap_radius * slope, reach * slope])
        }
        BlendSpec::Ramp(a, b) => {
            if base.closed {
                return Err(KernelError::Operation("blend: a ramped radius needs an open arc".into()));
            }
            let (a, b) = if base.end_vertex[0] == ent.v0 { (a, b) } else { (b, a) };
            let frame = Frame3 { origin: circle_frame.origin, x: radial, y: plane_normal.cross(radial), z: plane_normal };
            let (surface, tolerance) = ramp_patch(frame, cap_radius, a, b, base.run[0].1)?;
            base.tolerance = tolerance.max(f64::MIN_POSITIVE);
            (surface, [0.0, 1.0])
        }
        BlendSpec::VariableFillet(..) => return Err(KernelError::Operation("blend: a variable radius needs a straight edge between two planes".into())),
    };
    let flipped = base.closed && surface.normal(0.0, 0.5 * (cross[0] + cross[1])).is_some_and(|own| own.dot(radial * wall + plane_normal) < 0.0);
    let cross = if lateral_index == 0 { cross } else { [cross[1], cross[0]] };
    Ok(Patch { surface, cross_dir: IsoDirection::V, cross, flipped, ..base })
}
// #endregion 🔖️Patch
