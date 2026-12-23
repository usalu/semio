//! 🌀️ The exact corner of a right box corner where blends of three radii `R1 > R2 > r` meet. The ball of
//! radius `r` leaves the straight blend of the smallest edge at depth `R1`, then rests on the largest
//! cylinder and the flat face of the middle edge along a circular arc of radius `R1 − r` (a torus piece),
//! and from depth `R2` on touches both cylinders (a canal surface) until it rests on the shared face, where
//! the two contact curves meet. See [`super`] and https://en.wikipedia.org/wiki/Canal_surface.

use super::*;

/// 🧵️ A stretch of an edge a corner asks for: the curve, its parameter range and whether it is walked
/// against that range.
pub(super) type Piece = (Curve3, (f64, f64), bool);

/// 🧩️ A corner of more than one face.
#[derive(Default)]
pub(super) struct Compound {
    /// 🧵️ Patch ends of several stretches, each from the patch's first face to its second.
    pub(super) chains: BTreeMap<EdgeId, Vec<Piece>>,
    /// 🪡️ The curve a face of the solid gains between the two blends it carries.
    pub(super) splice: Option<(FaceId, Piece)>,
    /// 🎭️ The corner faces, each with its ring counter-clockwise in its own `(u, v)`.
    pub(super) rings: Vec<(Surface, Vec<Piece>)>,
}

/// 🌀️ The corner of `incident`, or `None` when the radii or faces are not of that shape.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn three_radii_corner(body: &Body, vertex: VertexId, incident: &[EdgeId], patches: &BTreeMap<EdgeId, Patch>) -> Result<Option<Corner>, KernelError> {
    let &[first, second, third] = incident else { return Ok(None) };
    let mut sorted = [(first, 0.0), (second, 0.0), (third, 0.0)];
    for entry in &mut sorted {
        let Surface::Cylinder { radius, .. } = patches[&entry.0].surface else { return Ok(None) };
        entry.1 = radius;
    }
    sorted.sort_by(|a, b| b.1.total_cmp(&a.1));
    let [(one, large), (two, middle), (least, radius)] = sorted;
    if !(large > middle + WELD && middle > radius + WELD) {
        return Ok(None);
    }
    let Some(top) = patches[&one].faces.into_iter().find(|face| patches[&two].faces.contains(face)) else { return Ok(None) };
    let side = |edge: EdgeId| patches[&edge].faces.into_iter().find(|&face| face != top).ok_or_else(|| KernelError::Operation("blend: a corner edge lost its side face".into()));
    let (side_one, side_two) = (side(one)?, side(two)?);
    if !patches[&least].faces.contains(&side_one) || !patches[&least].faces.contains(&side_two) {
        return Ok(None);
    }
    let origin = body.vertices.get(vertex).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position;
    let (m, n1, n2) = (outward_normal_at(body, top, origin)?, outward_normal_at(body, side_one, origin)?, outward_normal_at(body, side_two, origin)?);
    if [m.dot(n1), m.dot(n2), n1.dot(n2)].iter().any(|cosine| cosine.abs() > DIR_EPS) {
        return Ok(None);
    }
    let at = |d1: f64, d2: f64, depth: f64| origin - n1 * d1 - n2 * d2 - m * depth;
    let (a1, a2) = (large - radius, middle - radius);
    let drop = large - middle;
    let sweep = (drop / a1).asin();
    let inset = large - (a1 * a1 - drop * drop).sqrt();
    let points = BTreeMap::from([(side_one, at(0.0, radius, large)), (side_two, at(radius, 0.0, large)), (top, at(large, middle, 0.0))]);
    let mut corner = Corner { points, verts: BTreeMap::new(), runs: BTreeMap::new(), cap: None, corner_surface: None, corner_edges: incident.to_vec(), trims: BTreeMap::new(), compound: None };
    for (edge, face, point) in [
        (least, side_one, corner.points[&side_one]),
        (least, side_two, corner.points[&side_two]),
        (one, side_one, corner.points[&side_one]),
        (one, top, corner.points[&top]),
        (two, side_two, at(inset, 0.0, middle)),
        (two, top, corner.points[&top]),
    ] {
        let patch = &patches[&edge];
        let i = usize::from(patch.faces[1] == face);
        corner.runs.insert((edge, face), tangency_param(patch, i, point)?);
    }

    let start = n1;
    let end = n1 * sweep.cos() + m * sweep.sin();
    let forward = n2.cross(n1).dot(m) > 0.0;
    let x = if forward { start } else { end };
    let torus = Surface::Torus { frame: Frame3 { origin: at(large, radius, large), x, y: n2.cross(x), z: n2 }, major_radius: a1, minor_radius: radius };
    let lateral = torus.isocurve(IsoDirection::V, 0.0);
    let flat = torus.isocurve(IsoDirection::V, FRAC_PI_2);
    let torus_ring = vec![
        (lateral.clone(), (0.0, sweep), false),
        (torus.isocurve(IsoDirection::U, sweep), (0.0, FRAC_PI_2), false),
        (flat.clone(), (0.0, sweep), true),
        (torus.isocurve(IsoDirection::U, 0.0), (0.0, FRAC_PI_2), true),
    ];

    let (canal, at_one) = canal_surface(radius, |theta| {
        let across = (a2 * (a1 + drop + a2 * theta.sin()) / (1.0 + theta.sin())).sqrt();
        let (d1, d2, depth) = (large - theta.cos() * across, middle - a2 * theta.cos(), middle - a2 * theta.sin());
        let first = (n1 * (large - d1) + m * (large - depth)) * (1.0 / a1);
        (at(d1, d2, depth), first, n2 * theta.cos() + m * theta.sin())
    })?;
    let contact_one = canal.isocurve(IsoDirection::U, at_one);
    let contact_two = canal.isocurve(IsoDirection::U, 1.0 - at_one);
    let canal_ring = vec![
        (canal.isocurve(IsoDirection::V, 0.0), (0.0, 1.0), false),
        (canal.isocurve(IsoDirection::U, 1.0), (0.0, 1.0), false),
        (canal.isocurve(IsoDirection::U, 0.0), (0.0, 1.0), true),
    ];

    let mut largest = vec![(lateral, (0.0, sweep), !forward), (contact_one, (0.0, 1.0), false)];
    if patches[&one].faces[0] != side_one {
        largest.reverse();
        largest.iter_mut().for_each(|piece| piece.2 = !piece.2);
    }
    let chains = BTreeMap::from([(one, largest), (two, vec![(contact_two, (0.0, 1.0), patches[&two].faces[0] != side_two)])]);
    corner.compound = Some(Box::new(Compound { chains, splice: Some((side_two, (flat, (0.0, sweep), false))), rings: vec![(torus, torus_ring), (canal, canal_ring)] }));
    Ok(Some(corner))
}
