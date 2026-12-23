//! 🫧️ The exact corner where two blends of one radius `R` meet a smaller one `r`. The two larger cylinders
//! intersect in an elliptic seam from the end of the smaller edge to the face they share. The ball of
//! radius `r` that touches both runs on the intersection of their offset cylinders (same axes, radius
//! `R − r`): from the smaller blend's own centre line, at `θ = 0`, until it rests on the shared face, at
//! `θ = π/2`. Its envelope is a canal surface between the two contact curves, which meet in one point
//! there, so the corner face is three-sided with a pole. `u` runs across the ball from one contact curve to
//! the other and `v` along its path, so the pole collapses `u` as a sphere's does, which the queries expect. It needs the shared face to be perpendicular to
//! the other two. See [`super`] and https://en.wikipedia.org/wiki/Canal_surface.

use super::*;

/// 🧮️ The number of cross-sections the envelope is interpolated through.
const SECTIONS: usize = 384;

/// 📐️ The largest distance the spline may keep from the true envelope.
const ACCEPTED: f64 = 1e-7;

/// 🫧️ A corner face and, per larger edge, its contact curve running from the patch's first face to its second.
pub(super) struct Canal {
    pub(super) surface: Surface,
    pub(super) trims: BTreeMap<EdgeId, Curve3>,
}

/// 🔎️ Of three radii: the two equal larger ones and the smaller one, as indices.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn two_and_one(radii: [f64; 3]) -> Option<[usize; 3]> {
    (0..3).map(|small| [(small + 1) % 3, (small + 2) % 3, small]).find(|&[a, b, c]| (radii[a] - radii[b]).abs() <= DIR_EPS * radii[a] && radii[c] < radii[a] - WELD)
}

/// ✅️ Whether every vertex where `edges` of different radii meet is a corner this module builds.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn canals_everywhere(body: &Body, solid: SolidId, edges: &[(EdgeId, f64)]) -> bool {
    let Some(record) = body.solids.get(solid) else { return false };
    let solid_faces: BTreeSet<FaceId> = body.shell_faces(record.outer).into_iter().collect();
    let mut at: BTreeMap<VertexId, Vec<(EdgeId, f64)>> = BTreeMap::new();
    for &(edge, radius) in edges {
        let Some(entity) = body.edges.get(edge) else { return false };
        for vertex in [entity.v0, entity.v1] {
            at.entry(vertex).or_default().push((edge, radius));
        }
    }
    at.values().filter(|here| here.iter().any(|&(_, radius)| radius != here[0].1)).all(|here| {
        let &[first, second, third] = here.as_slice() else { return false };
        let radii = [first.1, second.1, third.1];
        let equal = two_and_one(radii);
        let Some([a, b, c]) = equal.or_else(|| {
            let mut order = [0, 1, 2];
            order.sort_by(|&i, &j| radii[j].total_cmp(&radii[i]));
            (radii[order[0]] > radii[order[1]] + WELD && radii[order[1]] > radii[order[2]] + WELD).then_some(order)
        }) else {
            return false;
        };
        let faces = [a, b, c].map(|i| edge_faces(body, &solid_faces, here[i].0));
        let Some(&shared) = faces[0].iter().find(|face| faces[1].contains(face)) else { return false };
        let Ok((_, up)) = face_plane(body, shared) else { return false };
        let square = || match faces[2].as_slice() {
            &[one, other] => matches!((face_plane(body, one), face_plane(body, other)), (Ok((_, first)), Ok((_, second))) if first.dot(second).abs() <= DIR_EPS),
            _ => false,
        };
        (equal.is_some() || square()) && faces[2].len() == 2 && faces[2].iter().all(|&side| face_plane(body, side).is_ok_and(|(_, normal)| normal.dot(up).abs() <= DIR_EPS))
    })
}

/// 🔁️ The same spline run the other way over `[0, 1]`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn reversed(curve: Curve3) -> Option<Curve3> {
    let Curve3::Nurbs { knots, mut controls, mut weights } = curve else { return None };
    controls.reverse();
    weights.reverse();
    let knots = KnotVector::new(knots.knots.iter().rev().map(|knot| 1.0 - knot).collect(), knots.degree, controls.len())?;
    Some(Curve3::Nurbs { knots, controls, weights })
}

/// 🌀️ The envelope of the balls of `radius` whose centre and two unit contact directions at `θ` in
/// `[0, π/2]` `section` gives, as a rational spline with `u` across from one contact to the other and
/// `v = θ / (π/2)`, ending in one point. The second value is the `u` of the first contact, chosen so that the normal points outward.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn canal_surface(radius: f64, section: impl Fn(f64) -> (Pnt3, Vec3, Vec3)) -> Result<(Surface, f64), KernelError> {
    let refused = || KernelError::Operation("blend: no canal surface closes this corner".into());
    let mut columns: [Vec<Pnt3>; 3] = Default::default();
    let mut scales: [Vec<Pnt3>; 3] = Default::default();
    for i in 0..=SECTIONS {
        let (middle, to_one, to_other) = section(FRAC_PI_2 * i as f64 / SECTIONS as f64);
        let cosine = to_one.dot(to_other);
        let tip = middle + (to_one + to_other) * (radius / (1.0 + cosine));
        let points = [(middle + to_one * radius, 1.0), (tip, (0.5 * (1.0 + cosine)).sqrt()), (middle + to_other * radius, 1.0)];
        for (j, (point, weight)) in points.into_iter().enumerate() {
            columns[j].push(Pnt3::new(point.x * weight, point.y * weight, point.z * weight));
            scales[j].push(Pnt3::new(weight, 0.0, 0.0));
        }
    }
    let (tip_middle, tip_one, _) = section(FRAC_PI_2);
    let apex = tip_middle + tip_one * radius;
    let count = SECTIONS + 1;
    let mut controls: Vec<Vec<Pnt3>> = vec![Vec::with_capacity(count); 3];
    let mut weights: Vec<Vec<f64>> = vec![Vec::with_capacity(count); 3];
    let mut v_knots = None;
    for j in 0..3 {
        let homogeneous = interpolate_curve(&columns[j], 3, ParamMethod::Uniform, None, false).ok_or_else(refused)?;
        let scale = interpolate_curve(&scales[j], 3, ParamMethod::Uniform, None, false).ok_or_else(refused)?;
        for i in 0..count {
            let weight = scale.controls[i].x;
            let control = homogeneous.controls[i];
            controls[j].push(Pnt3::new(control.x / weight, control.y / weight, control.z / weight));
            weights[j].push(weight);
        }
        controls[j][count - 1] = apex;
        weights[j][count - 1] = 1.0;
        v_knots = Some(homogeneous.knots);
    }
    let v_knots = v_knots.ok_or_else(refused)?;
    let u_knots = KnotVector::new(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2, 3).ok_or_else(refused)?;
    let mut surface = Surface::Nurbs { u_knots: u_knots.clone(), v_knots: v_knots.clone(), controls: controls.clone(), weights: weights.clone() };
    let mut at_one = 0.0;
    if surface.normal(0.5, 0.5).is_none_or(|normal| normal.dot(surface.eval(0.5, 0.5) - section(0.5 * FRAC_PI_2).0) <= 0.0) {
        controls.reverse();
        weights.reverse();
        surface = Surface::Nurbs { u_knots, v_knots, controls, weights };
        at_one = 1.0;
    }
    for i in 0..SECTIONS {
        let v = (i as f64 + 0.5) / SECTIONS as f64;
        let middle = section(FRAC_PI_2 * v).0;
        for u in [0.0, 0.5, 1.0] {
            if (surface.eval(u, v).distance(middle) - radius).abs() > ACCEPTED {
                return Err(refused());
            }
        }
    }
    Ok((surface, at_one))
}

/// 🫧️ The canal corner of three blended edges meeting with the given corner `points` and outward face
/// `normals`, or `None` when their radii or faces are not of that shape.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn canal_corner(incident: &[EdgeId], patches: &BTreeMap<EdgeId, Patch>, points: &BTreeMap<FaceId, Pnt3>, normals: &BTreeMap<FaceId, Vec3>) -> Result<Option<Canal>, KernelError> {
    let refused = || KernelError::Operation("blend: no canal surface closes this corner".into());
    let &[first, second, third] = incident else { return Ok(None) };
    let mut radii = [0.0; 3];
    for (slot, edge) in [first, second, third].iter().enumerate() {
        let Surface::Cylinder { radius, .. } = patches[edge].surface else { return Ok(None) };
        radii[slot] = radius;
    }
    let Some([a, b, c]) = two_and_one(radii) else { return Ok(None) };
    let (large, radius) = (radii[a], radii[c]);
    let [one, other] = [incident[a], incident[b]];
    let Some(shared) = patches[&one].faces.into_iter().find(|face| patches[&other].faces.contains(face)) else { return Ok(None) };
    let side = |edge: EdgeId| patches[&edge].faces.into_iter().find(|&face| face != shared).ok_or_else(refused);
    let (side_one, side_other) = (side(one)?, side(other)?);
    let (up, n_one, n_other) = (normals[&shared], normals[&side_one], normals[&side_other]);
    if n_one.dot(up).abs() > DIR_EPS || n_other.dot(up).abs() > DIR_EPS || 1.0 + n_one.dot(n_other) <= DIR_EPS {
        return Ok(None);
    }
    let inset = large - radius;
    let start = points[&side_one] - n_one * radius;
    let across = (n_one + n_other) * (inset / (1.0 + n_one.dot(n_other)));
    let center = |theta: f64| start - across * (1.0 - theta.cos()) + up * (inset * theta.sin());
    let outward = |side: Vec3, theta: f64| side * theta.cos() + up * theta.sin();
    let apex = center(FRAC_PI_2) + up * radius;
    if (start + n_other * radius).distance(points[&side_other]) > WELD || apex.distance(points[&shared]) > WELD {
        return Ok(None);
    }
    let (surface, at_one) = canal_surface(radius, |theta| (center(theta), outward(n_one, theta), outward(n_other, theta)))?;
    let mut trims = BTreeMap::new();
    for (edge, face, u) in [(one, side_one, at_one), (other, side_other, 1.0 - at_one)] {
        let contact = surface.isocurve(IsoDirection::U, u);
        let trim = if patches[&edge].faces[0] == face { contact } else { reversed(contact).ok_or_else(refused)? };
        trims.insert(edge, trim);
    }
    Ok(Some(Canal { surface, trims }))
}
