//! 🧭️ Constant radii per edge. Where edges of different radii share a vertex, the edges of the largest
//! radius are blended first; their blends run tangentially into the remaining edges, which are then
//! blended as one chain. Between two equal radii the arc of that chain takes a torus (exact). Between two
//! different ones it takes the envelope of a ball whose radius passes smoothly from one to the other,
//! carried as a rational spline surface. Only where that cannot be built, which includes a changing
//! radius that reaches the radius of the arc (the ball centre stops there), do all edges take the smallest
//! radius. Two equal larger and one smaller radius at a corner
//! between perpendicular faces need no stages: [`corner_canal`] closes it. See [`super`] and https://en.wikipedia.org/wiki/Canal_surface.

use super::*;

/// 🧮️ The number of cross-sections a changing radius is interpolated through.
const SECTIONS: usize = 192;

/// 📐️ The largest distance a changing-radius surface may keep from its true envelope.
const ACCEPTED: f64 = 1e-6;

/// 🧾️ A request with one radius per edge, kept until it is built so that it can be restarted.
pub(super) struct Staged {
    /// 🧱️ The untouched input solid.
    pub(super) original: SolidId,
    /// 📋️ Every requested edge with its radius.
    pub(super) edges: Vec<(EdgeId, f64)>,
    /// ⏳️ The edges still to be blended once the largest ones are.
    pub(super) rest: Vec<(EdgeId, f64)>,
}

impl Rung for Staged {
    fn release(&mut self) -> bool {
        self.edges.release() || self.rest.release()
    }
}

impl BlendJob {
    /// 🎨️ Plans a rolling-ball fillet with its own radius on each edge.
    pub fn fillet_radii(body: &Body, solid: SolidId, edges: &[(EdgeId, f64)]) -> Result<Self, KernelError> {
        require_amounts(&edges.iter().map(|&(_, radius)| radius).collect::<Vec<_>>())?;
        let ids: Vec<EdgeId> = edges.iter().map(|&(edge, _)| edge).collect();
        validate_blend_request(body, solid, &ids)?;
        let edges: Vec<(EdgeId, f64)> = edges.iter().copied().filter(|&(_, radius)| radius > 0.0).collect::<BTreeMap<_, _>>().into_iter().collect();
        let Some(largest) = edges.iter().map(|&(_, radius)| radius).reduce(f64::max) else {
            return Ok(Self::keep(solid, BlendSpec::Fillet(0.0), BlendAdjustment::ZeroAmount));
        };
        let ids: Vec<EdgeId> = edges.iter().map(|&(edge, _)| edge).collect();
        if edges.iter().all(|&(_, radius)| radius == largest) {
            return Self::fillet(body, solid, &ids, largest);
        }
        let ends = |edge: EdgeId| body.edges.get(edge).map(|e| [e.v0, e.v1]).ok_or_else(|| KernelError::MissingEntity("edge".into()));
        let mut at: BTreeMap<VertexId, f64> = BTreeMap::new();
        let mut mixed = false;
        for &(edge, radius) in &edges {
            for vertex in ends(edge)? {
                mixed |= *at.entry(vertex).or_insert(radius) != radius;
            }
        }
        let canals = mixed && canals_everywhere(body, solid, &edges);
        let (mut first, mut rest, mut taken) = (Vec::new(), Vec::new(), BTreeSet::new());
        for &(edge, radius) in &edges {
            let here = ends(edge)?;
            if !mixed || canals || (radius == largest && here.iter().all(|vertex| !taken.contains(vertex))) {
                taken.extend(here);
                first.push((edge, radius));
            } else {
                rest.push((edge, radius));
            }
        }
        let staged = Staged { original: solid, edges, rest };
        let selected: Vec<EdgeId> = first.iter().map(|&(edge, _)| edge).collect();
        match Self::plan(body, solid, &selected, BlendSpec::Fillet(largest)) {
            Ok(mut job) => {
                job.radii = first.into_iter().map(|(edge, radius)| (edge, BlendSpec::Fillet(radius))).collect();
                job.staged = Some(Box::new(staged));
                Ok(job)
            }
            Err(_) => Self::unified(body, &staged),
        }
    }

    /// ⬇️ Every requested edge with the smallest requested radius, said as an adjustment.
    fn unified(body: &Body, staged: &Staged) -> Result<Self, KernelError> {
        let ids: Vec<EdgeId> = staged.edges.iter().map(|&(edge, _)| edge).collect();
        let used = staged.edges.iter().map(|&(_, radius)| radius).fold(f64::INFINITY, f64::min);
        let mut job = Self::fillet(body, staged.original, &ids, used)?;
        job.adjustments.insert(0, BlendAdjustment::CornerRadiusUnified { used, edges: ids.len() });
        Ok(job)
    }

    /// 🔁️ Replaces a staged job that could not be built by the unified one; any other failure stands.
    pub(super) fn recover(&mut self, body: &Body, error: KernelError) -> Result<(), KernelError> {
        let Some(staged) = self.staged.take() else { return Err(error) };
        let prior = self.prior + self.plan.progress().done;
        *self = Self::unified(body, &staged)?;
        self.prior = prior;
        Ok(())
    }

    /// ⏭️ Plans the second stage on `solid`, the result of the first: the remaining edges together with
    /// the arcs that now join them, each arc taking the radii of the two edges it joins.
    pub(super) fn follow(&self, body: &Body, solid: SolidId, staged: Staged) -> Result<Self, KernelError> {
        let lost = || KernelError::Operation("blend: an edge of the second stage did not survive the first".into());
        let mut radii: BTreeMap<EdgeId, f64> = BTreeMap::new();
        for &(edge, radius) in &staged.rest {
            radii.insert(*self.minted.edges.get(&edge).ok_or_else(lost)?, radius);
        }
        let carried: BTreeSet<EdgeId> = self.minted.edges.values().copied().collect();
        let (chain, _) = tangent_chain(body, solid, &radii.keys().copied().collect::<Vec<_>>())?;
        let ends = |edge: EdgeId| body.edges.get(edge).map(|e| [e.v0, e.v1]).ok_or_else(|| KernelError::MissingEntity("edge".into()));
        let mut specs: BTreeMap<EdgeId, BlendSpec> = radii.iter().map(|(&edge, &radius)| (edge, BlendSpec::Fillet(radius))).collect();
        for &arc in chain.iter().filter(|edge| !radii.contains_key(*edge)) {
            if carried.contains(&arc) {
                return Err(lost());
            }
            let mut joined = [0.0; 2];
            for (slot, vertex) in ends(arc)?.into_iter().enumerate() {
                joined[slot] = radii.iter().find(|entry| ends(*entry.0).is_ok_and(|here| here.contains(&vertex))).map(|entry| *entry.1).ok_or_else(lost)?;
            }
            specs.insert(arc, if joined[0] == joined[1] { BlendSpec::Fillet(joined[0]) } else { BlendSpec::Ramp(joined[0], joined[1]) });
        }
        let smallest = radii.values().copied().fold(f64::INFINITY, f64::min);
        let mut job = Self::plan(body, solid, &chain, BlendSpec::Fillet(smallest))?;
        job.radii = specs;
        job.staged = Some(Box::new(Staged { rest: Vec::new(), ..staged }));
        job.prior = self.prior + self.plan.progress().total;
        job.adjustments = self.adjustments.clone();
        Ok(job)
    }
}

/// 📈️ The radius at `t` in `[0, 1]` and its slope in `t`: from `a` to `b`, level at both ends.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn radius_at(a: f64, b: f64, t: f64) -> (f64, f64) {
    (a + (b - a) * t * t * (3.0 - 2.0 * t), (b - a) * 6.0 * t * (1.0 - t))
}

/// 🌀️ The envelope of the balls that touch a planar cap from below and a coaxial cylinder of radius
/// `cap_radius` from inside while their radius passes from `a` to `b` over the azimuth `[0, sweep]`.
/// `frame` sits on the axis in the cap plane, `z` outward and `x` toward azimuth zero. `v` runs from the
/// cylinder (0) to the cap (1). Returns the surface and the largest distance measured from the true one.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn ramp_patch(frame: Frame3, cap_radius: f64, a: f64, b: f64, sweep: f64) -> Result<(Surface, f64), KernelError> {
    let refused = || KernelError::Operation("blend: no surface with a changing radius fits this arc".into());
    if !(sweep > DIR_EPS) || a.max(b) > cap_radius + WELD || !(a.min(b) > 0.0) {
        return Err(refused());
    }
    let ball = |u: f64| {
        let (radius, slope) = radius_at(a, b, u / sweep);
        let rate = slope / sweep;
        let radial = frame.x * u.cos() + frame.y * u.sin();
        let tangent = frame.y * u.cos() - frame.x * u.sin();
        let center = frame.origin + radial * (cap_radius - radius) - frame.z * radius;
        let velocity = tangent * (cap_radius - radius) - radial * rate - frame.z * rate;
        (center, radius, rate, radial, velocity)
    };
    let mut points: [Vec<Pnt3>; 3] = Default::default();
    let mut weights: [Vec<Pnt3>; 3] = Default::default();
    for i in 0..=SECTIONS {
        let (center, radius, rate, radial, velocity) = ball(sweep * i as f64 / SECTIONS as f64);
        let speed = velocity.norm();
        if !(speed > rate.abs() + DIR_EPS) {
            return Err(refused());
        }
        let along = velocity * (1.0 / speed);
        let middle = center - along * (radius * rate / speed);
        let rho = radius * (1.0 - (rate / speed) * (rate / speed)).sqrt();
        let lateral = center + radial * radius;
        let cap = center + frame.z * radius;
        let first = unit(lateral - middle, "ramp section")?;
        let last = unit(cap - middle, "ramp section")?;
        let half = (0.5 * first.dot(last).clamp(-1.0, 1.0).acos()).cos();
        let corner = middle + unit(first + last, "ramp section")? * (rho / half);
        for (j, (point, weight)) in [(lateral, 1.0), (corner, half), (cap, 1.0)].into_iter().enumerate() {
            points[j].push(Pnt3::new(point.x * weight, point.y * weight, point.z * weight));
            weights[j].push(Pnt3::new(weight, 0.0, 0.0));
        }
    }
    let count = SECTIONS + 1;
    let mut controls: Vec<Vec<Pnt3>> = vec![Vec::with_capacity(3); count];
    let mut rational: Vec<Vec<f64>> = vec![Vec::with_capacity(3); count];
    let mut u_knots = None;
    for j in 0..3 {
        let homogeneous = interpolate_curve(&points[j], 3, ParamMethod::Uniform, None, false).ok_or_else(refused)?;
        let scale = interpolate_curve(&weights[j], 3, ParamMethod::Uniform, None, false).ok_or_else(refused)?;
        for i in 0..count {
            let weight = scale.controls[i].x;
            let control = homogeneous.controls[i];
            controls[i].push(Pnt3::new(control.x / weight, control.y / weight, control.z / weight));
            rational[i].push(weight);
        }
        u_knots = KnotVector::new(homogeneous.knots.knots.iter().map(|knot| knot * sweep).collect(), homogeneous.knots.degree, count);
    }
    let v_knots = KnotVector::new(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2, 3).ok_or_else(refused)?;
    let surface = Surface::Nurbs { u_knots: u_knots.ok_or_else(refused)?, v_knots, controls, weights: rational };
    let mut deviation = 0.0f64;
    for i in 0..SECTIONS {
        let u = sweep * (i as f64 + 0.5) / SECTIONS as f64;
        let (center, radius, _, _, _) = ball(u);
        let on_lateral = surface.eval(u, 0.0) - frame.origin;
        let axial = on_lateral.dot(frame.z);
        deviation = deviation.max(((on_lateral - frame.z * axial).norm() - cap_radius).abs()).max((surface.eval(u, 1.0) - frame.origin).dot(frame.z).abs());
        for step in 0..=8 {
            let v = f64::from(step) / 8.0;
            let inside = surface.eval(u, v);
            deviation = deviation.max((inside.distance(center) - radius).abs());
            if surface.normal(u, v).is_none_or(|normal| normal.dot(inside - center) <= 0.0) {
                return Err(refused());
            }
        }
    }
    if deviation > ACCEPTED { Err(refused()) } else { Ok((surface, deviation)) }
}
