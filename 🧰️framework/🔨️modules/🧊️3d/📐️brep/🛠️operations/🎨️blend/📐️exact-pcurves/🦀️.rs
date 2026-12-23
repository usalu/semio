//! 📐️ Closed-form p-curves of the boundaries that blend and offset surgery rebuild.

use super::*;

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
/// ↔️ Exact p-curve for a `Curve3::Circle` lying in a `Surface::Plane`, EVEN when the circle's
/// own frame is rotated relative to the plane's `x`/`y` axes (a rebuilt cap boundary, e.g. an
/// offset cylinder's cap circle, is coplanar with its cap plane but virtually never axis-aligned
/// with it — `analytic_pcurve_shortcut`'s own axis-aligned shortcut, `➰️⁄curve/🦀️.rs`, does not
/// cover this). Represented as a `Curve2::Ellipse` with `major_radius == minor_radius` (an exact
/// circle) and `x_axis` the circle's own `x` mapped into the plane's local frame —
/// `Curve2::Ellipse::eval` computes its `y` term via `x_axis.perp()`, a FIXED right-handed
/// rotation in the plane's own local frame; when the circle's frame is left-handed relative to the
/// plane's (its `z` anti-parallel to the plane's `z`), negating `minor_radius` flips that term's
/// sign to match — exact for either handedness, no numeric fit. Bypasses `Surface::project_curve`'s
/// general fit entirely, which measured multiple orders of magnitude too unstable for a full
/// closed loop in this exact scenario (confirmed by a direct debug run: a rebuilt cylinder cap's
/// sampled area/volume via the general fit came out ~10⁵× too large; this exact construction
/// fixes it outright).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn exact_pcurve_for_circle_on_plane(surface: &Surface, curve: &Curve3) -> Option<Curve2> {
    let Surface::Plane { frame } = surface else { return None };
    let Curve3::Circle { frame: cf, radius } = curve else { return None };
    if cf.z.cross(frame.z).norm() > 1e-9 {
        return None;
    }
    let lo = frame.to_local(cf.origin);
    if lo.z.abs() > 1e-6 {
        return None;
    }
    let ax = frame.to_local_vector(cf.x);
    let sign = if cf.z.dot(frame.z) >= 0.0 { 1.0 } else { -1.0 };
    Some(Curve2::Ellipse { center: Pnt2::new(lo.x, lo.y), x_axis: Vec2::new(ax.x, ax.y), major_radius: *radius, minor_radius: sign * *radius })
}

/// ↔️ [`exact_pcurve_for_circle_on_plane`]'s twin for a native azimuthal `Curve3::Circle` on a
/// coaxial `Surface::Cylinder` (a rebuilt lateral face's own cap-boundary seam edge): the circle
/// maps to a straight LINE in `(u, v)` — constant `v` (its height along the axis), `u` affine in
/// the circle's own parameter (slope `±1` depending on the two frames' relative handedness) — the
/// same affine relationship the intersect module's own `linear_pcurve_on_axisymmetric` exploits
/// internally for rulings, applied here to the azimuthal direction instead, for the general
/// `Surface::project_curve` call path (which has no such shortcut of its own for a
/// non-plane target). `None` when the circle is not exactly coaxial/co-radius with the cylinder.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn exact_pcurve_for_circle_on_cylinder(surface: &Surface, curve: &Curve3) -> Option<Curve2> {
    let Surface::Cylinder { frame, radius } = surface else { return None };
    let Curve3::Circle { frame: cf, radius: cr } = curve else { return None };
    if (cr - radius).abs() > 1e-9 {
        return None;
    }
    if cf.z.cross(frame.z).norm() > 1e-9 {
        return None;
    }
    let rel = cf.origin - frame.origin;
    let v0 = rel.dot(frame.z);
    if (rel - frame.z * v0).norm() > 1e-6 {
        return None;
    }
    let cx = frame.x.dot(cf.x);
    let cy = frame.y.dot(cf.x);
    let phi = cy.atan2(cx);
    let sign = if cf.z.dot(frame.z) >= 0.0 { 1.0 } else { -1.0 };
    Some(Curve2::Line { origin: Pnt2::new(phi, v0), dir: Vec2::new(sign, 0.0) })
}

/// ↔️ [`exact_pcurve_for_circle_on_cylinder`]'s ruling-direction twin: a `Curve3::Line` parallel to
/// a coaxial `Surface::Cylinder`'s own axis (a rebuilt lateral face's own seam edge) maps to a
/// straight `(u, v)` line too — constant `u`, `v` affine in the line's own parameter.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn exact_pcurve_for_line_on_cylinder(surface: &Surface, curve: &Curve3) -> Option<Curve2> {
    let Surface::Cylinder { frame, radius } = surface else { return None };
    let Curve3::Line { origin, dir } = curve else { return None };
    if dir.cross(frame.z).norm() > 1e-9 * dir.norm().max(1.0) {
        return None;
    }
    let rel = *origin - frame.origin;
    let v0 = rel.dot(frame.z);
    let radial = rel - frame.z * v0;
    if (radial.norm() - radius).abs() > 1e-6 {
        return None;
    }
    let u0 = (frame.y.dot(radial) / radius).atan2(frame.x.dot(radial) / radius);
    Some(Curve2::Line { origin: Pnt2::new(u0, v0), dir: Vec2::new(0.0, dir.dot(frame.z)) })
}

/// ↔️ Tries every exact (non-fitted) p-curve shortcut this file knows for a rebuilt face's own
/// surface/curve pair before falling back to [`Surface::project_curve`]'s general numeric fit —
/// see [`exact_pcurve_for_circle_on_plane`], [`exact_pcurve_for_circle_on_cylinder`] and
/// [`exact_pcurve_for_line_on_cylinder`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn exact_pcurve(surface: &Surface, curve: &Curve3, range: (f64, f64)) -> Option<Curve2> {
    exact_pcurve_for_circle_on_plane(surface, curve)
        .or_else(|| exact_pcurve_for_circle_on_cylinder(surface, curve))
        .or_else(|| exact_pcurve_for_line_on_cylinder(surface, curve))
        .or_else(|| exact_pcurve_on_ruled_boundary(surface, curve, range))
}

/// ↔️ The exact p-curve of a boundary that is an ISO-LINE of its own NURBS patch — which every
/// boundary of a ruled/lofted/blend patch is, since those patches are built ALONG their boundaries.
///
/// The image is then a straight line in `(u, v)`: one coordinate constant, the other affine in the
/// edge's own parameter. Without this, every such boundary went through `Surface::project_curve`'s
/// general fit — which, on a NURBS support, inverts each of up to 1025 samples with a `1e-9`
/// Bézier-subdivision `closest_uv` and re-interpolates the lot, once per doubling, per edge, per
/// face: measured in MINUTES for a four-sided planar thicken whose whole answer is four straight
/// lines. Every candidate is VERIFIED against the real curve before it is returned, so a boundary
/// whose own parameter is NOT affine in the patch's (a circular rail, whose `to_nurbs` parameter is
/// a Möbius map of angle rather than angle itself) correctly falls through to the fit.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn exact_pcurve_on_ruled_boundary(surface: &Surface, curve: &Curve3, range: (f64, f64)) -> Option<Curve2> {
    let Surface::Nurbs { u_knots, v_knots, .. } = surface else { return None };
    let ((u_lo, u_hi), (v_lo, v_hi)) = (u_knots.domain(), v_knots.domain());
    let span = range.1 - range.0;
    if !(span.abs() > 1e-15) {
        return None;
    }
    let deviation = |candidate: &Curve2| {
        (0..=12)
            .map(|i| {
                let t = range.0 + span * f64::from(i) / 12.0;
                let uv = candidate.eval(t);
                surface.eval(uv.x, uv.y).distance(curve.eval(t))
            })
            .fold(0.0f64, f64::max)
    };
    let along = |konst: f64, (lo, hi): (f64, f64), swept_is_u: bool| {
        let rate = (hi - lo) / span;
        let base = lo - rate * range.0;
        if swept_is_u {
            Curve2::Line { origin: Pnt2::new(base, konst), dir: Vec2::new(rate, 0.0) }
        } else {
            Curve2::Line { origin: Pnt2::new(konst, base), dir: Vec2::new(0.0, rate) }
        }
    };
    let forward = (u_lo, u_hi);
    let backward = (u_hi, u_lo);
    let up = (v_lo, v_hi);
    let down = (v_hi, v_lo);
    [
        Curve2::Line { origin: Pnt2::new(0.0, v_lo), dir: Vec2::new(1.0, 0.0) },
        Curve2::Line { origin: Pnt2::new(0.0, v_hi), dir: Vec2::new(1.0, 0.0) },
        along(v_lo, forward, true),
        along(v_hi, forward, true),
        along(v_lo, backward, true),
        along(v_hi, backward, true),
        along(u_lo, up, false),
        along(u_hi, up, false),
        along(u_lo, down, false),
        along(u_hi, down, false),
    ]
    .into_iter()
    .find(|candidate| deviation(candidate) <= 1e-9)
}
