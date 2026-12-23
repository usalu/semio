//! 🐍 Rotation-minimizing frames along a path `Wire`, by the double-reflection method (Wang et
//! al. 2008): adaptively samples each path edge (denser where curvature is higher, bounded by
//! `max_stations`), propagates an initial perpendicular axis frame-to-frame with zero unnecessary
//! twist, and — when a guide wire is supplied — overrides each station's own in-plane axis to
//! point at the guide's closest point instead, per the ticket's "frame's x-axis points at the
//! guide" instruction. Feeds `➡️sweep`'s general (non-line/non-arc) sweep/pipe/helix path.
//!
//! Mounted as a submodule of `➡️sweep` in ticket 26/09/03/BREP-KERNEL-DEPENDENCY-FREE-RUNTIME wave
//! W2-C via `#[path]` from `➡️sweep/🦀️.rs`.

use semio_framework_3d_brep_representation::topology::Wire;
use semio_framework_3d_brep_curve::curve_ops::closest_parameter;
use semio_framework_3d_brep_curve::Curve3;
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::matrix::Frame3;
use semio_framework_3d_brep_vector::{Pnt3, Vec3};

/// 🐍 One sampled path station: world point and unit tangent for frame propagation.
pub(super) struct Station {
    pub point: Pnt3,
    pub tangent: Vec3,
}

/// 🐍 Appends the stations of path edge `index`: `min_per_edge` uniform samples (at least two per
/// knot span of a spline, so a helix keeps its turns), doubled wherever
/// the curve's own `curvature(t)` exceeds `curvature_gate` (a bounded stand-in for a fully certified
/// chordal-deviation refinement — see `📓️w2c-sweeps.md` §sweep for the scope this pass covers).
/// `prev` carries the last accepted point across edges so a shared endpoint is sampled once.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn sample_path_edge(body: &Body, wire: &Wire, index: usize, (min_per_edge, max_per_edge): (usize, usize), prev: &mut Option<Pnt3>, stations: &mut Vec<Station>) -> Result<(), KernelError> {
    let (edge_id, forward) = wire.members[index];
    let edge = body.edges.get(edge_id).ok_or_else(|| KernelError::MissingEntity(format!("edge {edge_id}")))?;
    let curve = body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?;
    let (a, b) = edge.range;
    let high_curvature = (0..5).any(|i| {
        let t = a + (b - a) * i as f64 / 4.0;
        curve.curvature(t) > 0.5
    });
    let spans = match curve {
        Curve3::Nurbs { knots, .. } => knots.knots.windows(2).filter(|pair| pair[0] < pair[1] && pair[0] >= a && pair[1] <= b).count(),
        _ => 0,
    };
    let steps = if high_curvature { max_per_edge } else { min_per_edge }.max(2 * spans);
    for i in 0..=steps {
        let s = i as f64 / steps as f64;
        let t = if forward { a + (b - a) * s } else { b + (a - b) * s };
        let point = curve.eval(t);
        let raw_tangent = curve.d1(t).normalized().unwrap_or(Vec3::X);
        let tangent = if forward { raw_tangent } else { -raw_tangent };
        if prev.is_none_or(|p| (point - p).norm() > 1e-12) {
            stations.push(Station { point, tangent });
            *prev = Some(point);
        }
    }
    Ok(())
}

/// 🐍 One rotation-minimizing frame: `origin`, unit `tangent` (=`z`), unit `x` (perpendicular to
/// `tangent`, propagated with minimal twist), `y = tangent × x`.
pub(super) struct RmfFrame {
    pub origin: Pnt3,
    pub tangent: Vec3,
    pub x: Vec3,
}

impl RmfFrame {
    pub(super) fn frame3(&self) -> Frame3 {
        Frame3 { origin: self.origin, x: self.x, y: self.tangent.cross(self.x), z: self.tangent }
    }
}

/// 🐍 Double-reflection rotation-minimizing propagation (Wang et al. 2008, Algorithm 1): `r0` is
/// any unit vector ⟂ the first station's tangent.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn propagate_rmf(stations: &[Station], r0: Vec3) -> Vec<RmfFrame> {
    let mut out = Vec::with_capacity(stations.len());
    out.push(RmfFrame { origin: stations[0].point, tangent: stations[0].tangent, x: r0 });
    for i in 1..stations.len() {
        let prev = &out[i - 1];
        let p0 = prev.origin;
        let p1 = stations[i].point;
        let t0 = prev.tangent;
        let t1 = stations[i].tangent;
        let v1 = p1 - p0;
        let c1 = v1.dot(v1);
        if c1 < 1e-20 {
            out.push(RmfFrame { origin: p1, tangent: t1, x: prev.x });
            continue;
        }
        let r_l = prev.x - v1 * (2.0 / c1 * v1.dot(prev.x));
        let t_l = t0 - v1 * (2.0 / c1 * v1.dot(t0));
        let v2 = t1 - t_l;
        let c2 = v2.dot(v2);
        let r1 = if c2 < 1e-20 { r_l } else { r_l - v2 * (2.0 / c2 * v2.dot(r_l)) };
        let r1 = (r1 - t1 * r1.dot(t1)).normalized().unwrap_or(r_l.normalized().unwrap_or(prev.x));
        out.push(RmfFrame { origin: p1, tangent: t1, x: r1 });
    }
    out
}

/// 🐍 Direct RMF frames from precomputed stations (no `Wire`/`Body` needed) — used by
/// `helical_sweep`'s analytic helix parametrization.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn stations_to_frames(stations: &[Station]) -> Vec<Frame3> {
    let r0 = stations[0].tangent.any_orthogonal();
    propagate_rmf(stations, r0).iter().map(RmfFrame::frame3).collect()
}

/// 🐍 One station frame re-pointed at the guide: `x` becomes the direction toward the guide's own
/// closest point (Gram-Schmidt-orthogonalized against the tangent), per the ticket's
/// guide-honouring instruction — the RMF propagation still seeds the very first station's axis.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn guide_frame(body: &Body, guide_edges: &[semio_framework_3d_brep_representation::arena::EdgeId], f: &RmfFrame) -> Result<Frame3, KernelError> {
    let mut best: Option<Pnt3> = None;
    let mut best_d = f64::INFINITY;
    for &eid in guide_edges {
        let edge = body.edges.get(eid).ok_or_else(|| KernelError::MissingEntity("guide edge".into()))?;
        let curve = body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity("guide curve".into()))?;
        let cp = closest_parameter(curve, edge.range, f.origin, 1e-9);
        if cp.distance < best_d {
            best_d = cp.distance;
            best = Some(cp.point);
        }
    }
    let toward = best.map_or(f.x, |p| p - f.origin);
    let projected = toward - f.tangent * toward.dot(f.tangent);
    let x = projected.normalized().unwrap_or(f.x);
    Ok(Frame3 { origin: f.origin, x, y: f.tangent.cross(x), z: f.tangent })
}
