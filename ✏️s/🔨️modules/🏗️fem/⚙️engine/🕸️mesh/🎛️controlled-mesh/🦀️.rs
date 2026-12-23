//! 🎛️ [`mesh_domain`]: size-field boundary discretisation, constrained Delaunay, Ruppert refinement, smoothing, singularities and Tri6 promotion in one call.

use super::*;

/// 🕸️ A controlled mesh: the Tri3 mesh (always present), the Tri6 mesh when the order is quadratic, its quality, the singularities found and whether the element budget cut the refinement short.
#[derive(Clone, Debug, PartialEq)]
pub struct MeshOutcome {
    pub mesh: TriMesh2,
    pub quadratic: Option<TriMesh2Quadratic>,
    pub quality: QualityReport,
    pub singularities: Vec<Singularity>,
    pub truncated: bool,
}

fn in_domain(p: [f64; 2], loops: &[Vec<[f64; 2]>], tol: f64) -> bool {
    let near = loops.iter().any(|polygon| (0..polygon.len()).any(|i| segment_distance(p, polygon[i], polygon[(i + 1) % polygon.len()]) <= tol));
    near || (point_in_polygon(p, &loops[0]) && !loops[1..].iter().any(|hole| point_in_polygon(p, hole)))
}

fn march(a: [f64; 2], b: [f64; 2], field: &SizeField, limit: usize) -> Result<Vec<[f64; 2]>, MeshError> {
    let length = distance(a, b);
    let at = |t: f64| [a[0] + (b[0] - a[0]) * t / length, a[1] + (b[1] - a[1]) * t / length];
    let mut positions = vec![0.0];
    let mut t = 0.0;
    let scale = loop {
        let next = t + field.at(at(t));
        if next >= length * (1.0 - 1e-9) {
            break length / next;
        }
        positions.push(next);
        t = next;
        if positions.len() > limit {
            return Err(MeshError::TriangulationFailed("the size field needs more boundary segments than the element budget allows".to_string()));
        }
    };
    Ok(positions.into_iter().enumerate().map(|(i, position)| if i == 0 { a } else { at(position * scale) }).collect())
}

fn discretise(loops: &[Vec<[f64; 2]>], field: &SizeField, forced: &[[f64; 2]], tol: f64, limit: usize) -> Result<Vec<Vec<[f64; 2]>>, MeshError> {
    let mut discretised = Vec::with_capacity(loops.len());
    for polygon in loops {
        let mut points = Vec::new();
        for i in 0..polygon.len() {
            let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
            let length = distance(a, b);
            let mut anchors: Vec<(f64, [f64; 2])> = forced.iter().filter_map(|&p| {
                let t = ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / length;
                (segment_distance(p, a, b) <= tol && t > tol && t < length - tol).then_some((t, p))
            }).collect();
            anchors.sort_by(|x, y| x.0.total_cmp(&y.0));
            anchors.dedup_by(|x, y| distance(x.1, y.1) <= tol);
            let mut previous = a;
            for end in anchors.iter().map(|anchor| anchor.1).chain(std::iter::once(b)) {
                points.extend(march(previous, end, field, limit)?);
                previous = end;
            }
        }
        discretised.push(points);
    }
    Ok(discretised)
}

/// 🕸️ Meshes `domain` under `controls`: the boundary is discretised by the graded size field, recovered as constrained edges, refined by Ruppert/Chew circumcenter insertion until every triangle meets the minimum angle (capped at [`MAX_TARGET_ANGLE_DEG`]) and the local size `h(centroid)`, smoothed `smoothing_iterations` times and, when quadratic, promoted to Tri6. Refinement stops at `max_elements` and the outcome is then `truncated`. Segments are split at midpoints, so triangles squeezed into an input angle below 60 degrees may stay under the angle target. Point loads and supports become mesh nodes when the singularity mode is `Refine`. <https://www.cs.cmu.edu/~quake/triangle.quality.html>
pub fn mesh_domain(domain: &PlanarDomain, controls: &MeshControls) -> Result<MeshOutcome, MeshError> {
    validate_controls(controls)?;
    let loops = oriented_loops(domain)?;
    let (low, high) = loops[0].iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(low, high), p| ([low[0].min(p[0]), low[1].min(p[1])], [high[0].max(p[0]), high[1].max(p[1])]));
    let extent = (high[0] - low[0]).max(high[1] - low[1]);
    let tol = extent * 1e-9;
    let mut field = SizeField::new(controls);
    let settings = &controls.singularities;
    let mut singularities = Vec::new();
    let mut forced: Vec<[f64; 2]> = controls.anchor_points.iter().copied().filter(|&p| in_domain(p, &loops, tol)).collect();
    if settings.mode != SingularityMode::Off {
        let base = field.clone();
        let mut found: Vec<([f64; 2], SingularityKind)> = reentrant_corners(&loops, settings.corner_angle_deg).into_iter().map(|(at, angle_deg)| (at, SingularityKind::ReentrantCorner { angle_deg })).collect();
        let domain_loops = &loops;
        let listed = |enabled: bool, points: &[[f64; 2]], kind: SingularityKind| points.iter().filter(|p| enabled && in_domain(**p, domain_loops, tol)).map(|&p| (p, kind)).collect::<Vec<_>>();
        found.extend(listed(settings.point_loads, &controls.load_points, SingularityKind::PointLoad));
        found.extend(listed(settings.point_supports, &controls.support_points, SingularityKind::PointSupport));
        for (at, kind) in found {
            let local = base.at(at);
            singularities.push(Singularity { at, kind, size: base.ramp_size(local, settings.size_ratio) });
            if settings.mode == SingularityMode::Refine {
                field.add_ramp(at, local, settings.size_ratio, settings.radius);
                if !matches!(kind, SingularityKind::ReentrantCorner { .. }) {
                    forced.push(at);
                }
            }
        }
    }
    let boundary = discretise(&loops, &field, &forced, tol, controls.max_elements.max(1000).saturating_mul(4))?;
    let mut cdt = Cdt::new([(low[0] + high[0]) * 0.5, (low[1] + high[1]) * 0.5], extent);
    let mut pieces = Vec::new();
    for points in &boundary {
        let ids: Vec<u32> = points.iter().map(|&p| cdt.insert(p, cdt.last)).collect();
        pieces.extend((0..ids.len()).map(|i| (ids[i], ids[(i + 1) % ids.len()])));
    }
    while let Some((a, b)) = pieces.pop() {
        if a == b {
            continue;
        }
        if let Some((t, i)) = cdt.find_edge(a, b) {
            cdt.set_constrained(t, i);
            continue;
        }
        let (pa, pb) = (cdt.points[a as usize], cdt.points[b as usize]);
        if distance(pa, pb) < extent * 1e-12 {
            return Err(MeshError::TriangulationFailed("a boundary segment cannot be recovered".to_string()));
        }
        let middle = cdt.insert([(pa[0] + pb[0]) * 0.5, (pa[1] + pb[1]) * 0.5], cdt.last);
        if middle == a || middle == b {
            return Err(MeshError::TriangulationFailed("a boundary segment cannot be recovered".to_string()));
        }
        pieces.extend([(a, middle), (middle, b)]);
    }
    let pinned: Vec<u32> = forced.iter().map(|&p| cdt.insert(p, cdt.last)).collect();
    cdt.classify();
    let plan = RefinementPlan { field: &field, target_angle_deg: controls.min_angle_deg.min(MAX_TARGET_ANGLE_DEG), min_size: controls.min_size, max_elements: controls.max_elements };
    let mut refinement = Refinement::new(cdt, plan);
    refinement.scan_all();
    refinement.run();
    let truncated = refinement.truncated;
    let cdt = refinement.cdt;
    let triangles = cdt.inside_triangles();
    let mut remap = vec![u32::MAX; cdt.points.len()];
    for &v in triangles.iter().flatten() {
        remap[v as usize] = 0;
    }
    let mut points = Vec::new();
    for (id, slot) in remap.iter_mut().enumerate().filter(|(_, slot)| **slot == 0) {
        *slot = points.len() as u32;
        points.push(cdt.points[id]);
    }
    let mut fixed = vec![false; points.len()];
    for (a, b) in cdt.constrained_edges() {
        fixed[remap[a as usize] as usize] = true;
        fixed[remap[b as usize] as usize] = true;
    }
    for id in pinned {
        fixed[remap[id as usize] as usize] = true;
    }
    let mut mesh = TriMesh2 { points, tris: triangles.iter().map(|tri| tri.map(|v| remap[v as usize])).collect() };
    smooth_laplacian(&mut mesh, &fixed, controls.smoothing_iterations);
    let quality = tri_mesh_quality(&mesh);
    let quadratic = (controls.order == ElementOrder::Quadratic).then(|| to_quadratic(&mesh));
    Ok(MeshOutcome { mesh, quadratic, quality, singularities, truncated })
}
