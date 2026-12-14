use super::*;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

fn domain_from(value: &Value) -> PlanarDomain {
    PlanarDomain { outer: serde_json::from_value(value["outer"].clone()).unwrap(), holes: serde_json::from_value(value["holes"].clone()).unwrap() }
}

fn controls_from(value: &Value) -> MeshControls {
    let mut controls = MeshControls::default();
    let number = |key: &str| value.get(key).and_then(Value::as_f64);
    controls.size = number("size").unwrap_or(controls.size);
    controls.min_size = number("minSize").unwrap_or(controls.min_size);
    controls.max_size = number("maxSize").unwrap_or(controls.max_size);
    controls.growth_rate = number("growthRate").unwrap_or(controls.growth_rate);
    controls.min_angle_deg = number("minAngle").unwrap_or(controls.min_angle_deg);
    controls.max_elements = number("maxElements").map_or(controls.max_elements, |n| n as usize);
    controls.smoothing_iterations = number("smoothingIterations").map_or(controls.smoothing_iterations, |n| n as u32);
    if value.get("order").and_then(Value::as_str) == Some("quadratic") {
        controls.order = ElementOrder::Quadratic;
    }
    if let Some(settings) = value.get("singularities") {
        let s = &mut controls.singularities;
        s.mode = match settings.get("mode").and_then(Value::as_str) {
            Some("off") => SingularityMode::Off,
            Some("detect") => SingularityMode::Detect,
            _ => SingularityMode::Refine,
        };
        s.corner_angle_deg = settings.get("cornerAngle").and_then(Value::as_f64).unwrap_or(s.corner_angle_deg);
        s.size_ratio = settings.get("sizeRatio").and_then(Value::as_f64).unwrap_or(s.size_ratio);
        s.radius = settings.get("radius").and_then(Value::as_f64);
    }
    for size in value.get("sizes").and_then(Value::as_array).into_iter().flatten() {
        let at: [f64; 2] = serde_json::from_value(size["at"].clone()).unwrap();
        controls.sources.push(SizeSource::Point { at, size: size["size"].as_f64().unwrap(), radius: size["radius"].as_f64() });
    }
    controls
}

fn square() -> PlanarDomain {
    PlanarDomain { outer: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], holes: vec![] }
}

fn circle(center: [f64; 2], radius: f64, n: usize) -> Vec<[f64; 2]> {
    (0..n).map(|i| { let a = std::f64::consts::TAU * i as f64 / n as f64; [center[0] + radius * a.cos(), center[1] + radius * a.sin()] }).collect()
}

fn plate_with_circle() -> PlanarDomain {
    PlanarDomain { outer: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]], holes: vec![circle([2.0, 1.5], 0.5, 32)] }
}

fn polygon_area(polygon: &[[f64; 2]]) -> f64 {
    signed_area(polygon).abs()
}

fn domain_area(domain: &PlanarDomain) -> f64 {
    polygon_area(&domain.outer) - domain.holes.iter().map(|hole| polygon_area(hole)).sum::<f64>()
}

fn mesh_area(mesh: &TriMesh2) -> f64 {
    mesh.tris.iter().map(|t| 0.5 * orient2d(mesh.points[t[0] as usize], mesh.points[t[1] as usize], mesh.points[t[2] as usize])).sum()
}

fn centroid(mesh: &TriMesh2, t: &[u32; 3]) -> [f64; 2] {
    let p = t.map(|v| mesh.points[v as usize]);
    [(p[0][0] + p[1][0] + p[2][0]) / 3.0, (p[0][1] + p[1][1] + p[2][1]) / 3.0]
}

fn longest_edge(mesh: &TriMesh2, t: &[u32; 3]) -> f64 {
    let p = t.map(|v| mesh.points[v as usize]);
    (0..3).map(|i| distance(p[i], p[(i + 1) % 3])).fold(0.0, f64::max)
}

fn mean_longest_edge_within(mesh: &TriMesh2, at: [f64; 2], radius: f64) -> f64 {
    let sizes: Vec<f64> = mesh.tris.iter().filter(|t| distance(centroid(mesh, t), at) <= radius).map(|t| longest_edge(mesh, t)).collect();
    sizes.iter().sum::<f64>() / sizes.len() as f64
}

fn assert_valid(domain: &PlanarDomain, outcome: &MeshOutcome) {
    assert!(outcome.quality.min_jacobian_sign_positive, "every triangle is counter-clockwise");
    assert!((mesh_area(&outcome.mesh) - domain_area(domain)).abs() < 1e-9 * domain_area(domain), "the mesh covers the domain exactly");
    assert_eq!(outcome.quality.element_count, outcome.mesh.tris.len());
    assert_eq!(outcome.quality.node_count, outcome.mesh.points.len());
}

#[test]
fn fixture_cases_hold() {
    let law: Value = serde_json::from_str(include_str!("../🧫️fixtures/🎛️controlled-mesh.json")).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let domain = domain_from(&law["domains"][case["domain"].as_str().unwrap()]);
        let outcome = mesh_domain(&domain, &controls_from(&case["controls"])).unwrap();
        let expect = &case["expect"];
        assert_valid(&domain, &outcome);
        assert!((domain_area(&domain) - expect["area"].as_f64().unwrap()).abs() < 1e-12, "{name}");
        assert!(outcome.quality.min_angle_deg >= expect["minAngleAtLeast"].as_f64().unwrap() - 1e-9, "{name}: min angle {}", outcome.quality.min_angle_deg);
        let corners: Vec<[f64; 2]> = outcome.singularities.iter().filter(|s| matches!(s.kind, SingularityKind::ReentrantCorner { .. })).map(|s| s.at).collect();
        let expected: Vec<[f64; 2]> = serde_json::from_value(expect["reentrantCorners"].clone()).unwrap();
        assert_eq!(corners.len(), expected.len(), "{name}");
        assert!(expected.iter().all(|e| corners.contains(e)), "{name}: {corners:?}");
        if let Some(least) = expect["elementsAtLeast"].as_u64() {
            assert!(outcome.mesh.tris.len() as u64 >= least, "{name}");
        }
        if let Some(refined) = expect.get("refinedAround") {
            let at: [f64; 2] = serde_json::from_value(refined["at"].clone()).unwrap();
            let near = mean_longest_edge_within(&outcome.mesh, at, refined["radius"].as_f64().unwrap());
            let size = case["controls"]["size"].as_f64().unwrap();
            assert!(near <= size * refined["ratioAtMost"].as_f64().unwrap(), "{name}: near {near} size {size}");
        }
    }
}

#[test]
fn l_shape_refinement_grades_towards_the_corner() {
    let law: Value = serde_json::from_str(include_str!("../🧫️fixtures/🎛️controlled-mesh.json")).unwrap();
    let domain = domain_from(&law["domains"]["lShape"]);
    let refined = mesh_domain(&domain, &MeshControls { size: 0.3, ..MeshControls::default() }).unwrap();
    let detected = mesh_domain(&domain, &MeshControls { size: 0.3, singularities: SingularityControls { mode: SingularityMode::Detect, ..SingularityControls::default() }, ..MeshControls::default() }).unwrap();
    assert_eq!(refined.singularities, detected.singularities);
    assert!(refined.mesh.tris.len() > detected.mesh.tris.len());
    let near_refined = mean_longest_edge_within(&refined.mesh, [1.0, 1.0], 0.2);
    let near_detected = mean_longest_edge_within(&detected.mesh, [1.0, 1.0], 0.2);
    assert!(near_refined < 0.5 * near_detected, "{near_refined} vs {near_detected}");
    let corner = refined.singularities[0];
    assert!(matches!(corner.kind, SingularityKind::ReentrantCorner { angle_deg } if (angle_deg - 270.0).abs() < 1e-9));
    assert!((corner.size - 0.06).abs() < 1e-12);
}

#[test]
fn minimum_angle_is_met_on_square_l_shape_and_plates() {
    let law: Value = serde_json::from_str(include_str!("../🧫️fixtures/🎛️controlled-mesh.json")).unwrap();
    let domains = [square(), domain_from(&law["domains"]["lShape"]), domain_from(&law["domains"]["plateWithSquareHole"]), plate_with_circle()];
    for domain in &domains {
        for size in [0.5, 0.2, 0.1] {
            for angle in [20.0, 25.0, 28.0] {
                let outcome = mesh_domain(domain, &MeshControls { size, min_angle_deg: angle, ..MeshControls::default() }).unwrap();
                assert_valid(domain, &outcome);
                assert!(!outcome.truncated);
                assert!(outcome.quality.min_angle_deg >= angle - 1e-9, "size {size} angle {angle}: {}", outcome.quality.min_angle_deg);
            }
        }
    }
}

#[test]
fn smoothing_never_lowers_the_minimum_angle() {
    let domain = plate_with_circle();
    let raw = mesh_domain(&domain, &MeshControls { size: 0.2, smoothing_iterations: 0, ..MeshControls::default() }).unwrap();
    let smooth = mesh_domain(&domain, &MeshControls { size: 0.2, smoothing_iterations: 10, ..MeshControls::default() }).unwrap();
    assert_eq!(raw.mesh.tris, smooth.mesh.tris);
    assert!(smooth.quality.min_angle_deg >= raw.quality.min_angle_deg);
    assert!(smooth.quality.max_aspect_ratio <= raw.quality.max_aspect_ratio + 1e-9);
}

#[test]
fn size_field_is_graded_by_the_growth_rate() {
    let controls = MeshControls { size: 1.0, growth_rate: 1.3, sources: vec![SizeSource::Point { at: [0.0, 0.0], size: 0.05, radius: Some(0.2) }, SizeSource::Segment { a: [3.0, 0.0], b: [3.0, 2.0], size: 0.1, radius: None }], ..MeshControls::default() };
    let field = SizeField::new(&controls);
    assert!((field.at([0.1, 0.0]) - 0.05).abs() < 1e-12);
    assert!((field.at([1.2, 0.0]) - (0.05 + 0.3 * 1.0)).abs() < 1e-12);
    assert!((field.at([3.0, 1.0]) - 0.1).abs() < 1e-12);
    assert_eq!(field.at([50.0, 50.0]), 1.0);
    for i in 0..400 {
        for j in 0..100 {
            let (p, q) = ([i as f64 * 0.01, j as f64 * 0.03], [i as f64 * 0.01 + 0.007, j as f64 * 0.03 - 0.011]);
            assert!((field.at(p) - field.at(q)).abs() <= 0.3 * distance(p, q) + 1e-12);
        }
    }
}

#[test]
fn neighbouring_elements_grow_no_faster_than_the_growth_rate_allows() {
    let controls = MeshControls { size: 0.5, growth_rate: 1.3, sources: vec![SizeSource::Point { at: [0.0, 0.0], size: 0.02, radius: None }], ..MeshControls::default() };
    let outcome = mesh_domain(&square(), &controls).unwrap();
    let mut owners: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (index, t) in outcome.mesh.tris.iter().enumerate() {
        for i in 0..3 {
            let (a, b) = (t[i], t[(i + 1) % 3]);
            owners.entry((a.min(b), a.max(b))).or_default().push(index);
        }
    }
    let worst = owners.values().filter(|o| o.len() == 2).map(|o| {
        let (x, y) = (longest_edge(&outcome.mesh, &outcome.mesh.tris[o[0]]), longest_edge(&outcome.mesh, &outcome.mesh.tris[o[1]]));
        x.max(y) / x.min(y)
    }).fold(0.0, f64::max);
    assert!(worst <= 1.3 + 0.7, "neighbouring longest-edge ratio {worst}");
    let field = SizeField::new(&controls);
    for t in &outcome.mesh.tris {
        assert!(longest_edge(&outcome.mesh, t) <= field.at(centroid(&outcome.mesh, t)) * 1.5);
    }
}

#[test]
fn element_budget_truncates_the_refinement() {
    let outcome = mesh_domain(&square(), &MeshControls { size: 0.05, max_elements: 300, ..MeshControls::default() }).unwrap();
    assert!(outcome.truncated);
    assert!(outcome.mesh.tris.len() <= 300 + 8, "{}", outcome.mesh.tris.len());
    assert!(outcome.quality.min_jacobian_sign_positive);
    let roomy = mesh_domain(&square(), &MeshControls { size: 0.25, max_elements: 300, ..MeshControls::default() }).unwrap();
    assert!(!roomy.truncated);
}

#[test]
fn local_point_and_segment_sources_refine_their_surroundings() {
    let base = mesh_domain(&square(), &MeshControls { size: 0.3, ..MeshControls::default() }).unwrap();
    let point = mesh_domain(&square(), &MeshControls { size: 0.3, sources: vec![SizeSource::Point { at: [0.5, 0.5], size: 0.03, radius: Some(0.1) }], ..MeshControls::default() }).unwrap();
    let segment = mesh_domain(&square(), &MeshControls { size: 0.3, sources: vec![SizeSource::Segment { a: [0.2, 0.5], b: [0.8, 0.5], size: 0.04, radius: Some(0.05) }], ..MeshControls::default() }).unwrap();
    assert!(mean_longest_edge_within(&point.mesh, [0.5, 0.5], 0.1) <= 0.05);
    assert!(mean_longest_edge_within(&segment.mesh, [0.5, 0.5], 0.05) <= 0.06);
    assert!(point.mesh.tris.len() > base.mesh.tris.len() && segment.mesh.tris.len() > base.mesh.tris.len());
    assert!(point.quality.min_angle_deg >= 25.0 - 1e-9 && segment.quality.min_angle_deg >= 25.0 - 1e-9);
}

#[test]
fn load_and_support_points_become_nodes_and_singularities() {
    let controls = MeshControls { size: 0.4, load_points: vec![[0.5, 0.5], [1.0, 0.3]], support_points: vec![[0.0, 0.0], [0.3, 0.0]], ..MeshControls::default() };
    let refined = mesh_domain(&square(), &controls).unwrap();
    let kinds: Vec<_> = refined.singularities.iter().map(|s| s.kind).collect();
    assert_eq!(kinds.iter().filter(|k| **k == SingularityKind::PointLoad).count(), 2);
    assert_eq!(kinds.iter().filter(|k| **k == SingularityKind::PointSupport).count(), 2);
    for p in [[0.5, 0.5], [1.0, 0.3], [0.3, 0.0]] {
        assert!(refined.mesh.points.contains(&p), "{p:?} is a mesh node");
    }
    assert!(refined.singularities.iter().all(|s| (s.size - 0.08).abs() < 1e-12));
    let outside = mesh_domain(&square(), &MeshControls { load_points: vec![[5.0, 5.0]], ..controls.clone() }).unwrap();
    assert_eq!(outside.singularities.iter().filter(|s| s.kind == SingularityKind::PointLoad).count(), 0);
    let switched_off = mesh_domain(&square(), &MeshControls { singularities: SingularityControls { point_loads: false, point_supports: false, ..SingularityControls::default() }, ..controls.clone() }).unwrap();
    assert!(switched_off.singularities.is_empty());
    let off = mesh_domain(&square(), &MeshControls { singularities: SingularityControls { mode: SingularityMode::Off, ..SingularityControls::default() }, ..controls }).unwrap();
    assert!(off.singularities.is_empty());
}

#[test]
fn quadratic_order_adds_one_midside_node_per_unique_edge() {
    for domain in [square(), plate_with_circle()] {
        let outcome = mesh_domain(&domain, &MeshControls { size: 0.3, order: ElementOrder::Quadratic, ..MeshControls::default() }).unwrap();
        let quadratic = outcome.quadratic.as_ref().unwrap();
        let edges: HashSet<(u32, u32)> = outcome.mesh.tris.iter().flat_map(|t| (0..3).map(move |i| (t[i].min(t[(i + 1) % 3]), t[i].max(t[(i + 1) % 3])))).collect();
        assert_eq!(quadratic.points.len(), outcome.mesh.points.len() + edges.len());
        assert_eq!(quadratic.tris6.len(), outcome.mesh.tris.len());
        for (t3, t6) in outcome.mesh.tris.iter().zip(&quadratic.tris6) {
            assert_eq!(t3[..], t6[..3]);
            for i in 0..3 {
                let (a, b) = (quadratic.points[t6[i] as usize], quadratic.points[t6[(i + 1) % 3] as usize]);
                let mid = quadratic.points[t6[3 + i] as usize];
                assert!((mid[0] - (a[0] + b[0]) / 2.0).abs() < 1e-15 && (mid[1] - (a[1] + b[1]) / 2.0).abs() < 1e-15);
            }
        }
        assert!(mesh_domain(&domain, &MeshControls { size: 0.3, ..MeshControls::default() }).unwrap().quadratic.is_none());
    }
}

#[test]
fn quality_report_describes_the_mesh() {
    let outcome = mesh_domain(&plate_with_circle(), &MeshControls { size: 0.3, ..MeshControls::default() }).unwrap();
    let quality = outcome.quality;
    assert_eq!(quality.angle_histogram.iter().sum::<u32>() as usize, 3 * quality.element_count);
    assert!(quality.min_angle_deg >= 25.0 && quality.max_angle_deg <= 180.0 - 2.0 * 25.0 + 1e-9);
    assert!(quality.min_edge > 0.0 && quality.min_edge < quality.max_edge && quality.max_edge <= 0.3 * 1.5);
    assert!(quality.max_aspect_ratio >= 1.0 && quality.max_aspect_ratio < 3.0);
    assert_eq!(tri_mesh_quality(&outcome.mesh), quality);
}

#[test]
fn invalid_controls_and_degenerate_domains_are_refused() {
    for controls in [MeshControls { size: 0.0, ..MeshControls::default() }, MeshControls { growth_rate: 0.9, ..MeshControls::default() }, MeshControls { min_size: 2.0, max_size: 1.0, ..MeshControls::default() }, MeshControls { max_elements: 0, ..MeshControls::default() }, MeshControls { min_angle_deg: 95.0, ..MeshControls::default() }] {
        assert!(matches!(mesh_domain(&square(), &controls), Err(MeshError::InvalidControls(_))));
    }
    assert!(matches!(mesh_domain(&PlanarDomain { outer: vec![[0.0, 0.0], [1.0, 1.0]], holes: vec![] }, &MeshControls::default()), Err(MeshError::DegenerateDomain)));
    assert!(matches!(mesh_domain(&PlanarDomain { outer: vec![[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]], holes: vec![] }, &MeshControls::default()), Err(MeshError::DegenerateDomain)));
}

#[test]
fn clockwise_loops_and_rotated_domains_mesh_alike() {
    let mut clockwise = square();
    clockwise.outer.reverse();
    let (a, b) = (mesh_domain(&square(), &MeshControls::default()).unwrap(), mesh_domain(&clockwise, &MeshControls::default()).unwrap());
    assert_eq!(a.mesh.tris.len(), b.mesh.tris.len());
    let angle = 0.6f64;
    let rotated = PlanarDomain { outer: square().outer.iter().map(|p| [p[0] * angle.cos() - p[1] * angle.sin(), p[0] * angle.sin() + p[1] * angle.cos()]).collect(), holes: vec![] };
    let outcome = mesh_domain(&rotated, &MeshControls { size: 0.07, ..MeshControls::default() }).unwrap();
    assert_valid(&rotated, &outcome);
    assert!(outcome.quality.min_angle_deg >= 25.0 - 1e-9);
}

#[test]
fn legacy_options_wire_the_angle_target_into_the_controls() {
    let controls = MeshControls::from(&MeshOpts { max_edge: 0.2, min_angle_deg: 22.0 });
    assert_eq!((controls.size, controls.min_angle_deg), (0.2, 22.0));
    let outcome = mesh_domain(&square(), &controls).unwrap();
    assert!(outcome.quality.min_angle_deg >= 22.0 - 1e-9);
    let boundary_only = mesh_domain(&square(), &MeshControls::from(&MeshOpts { max_edge: 0.0, min_angle_deg: 0.0 })).unwrap();
    assert_eq!(boundary_only.mesh.tris.len(), 2);
}

#[test]
fn predicates_are_exact_on_near_degenerate_input() {
    let mut state = 0x9e3779b97f4a7c15u64;
    let mut next = || { state ^= state << 13; state ^= state >> 7; state ^= state << 17; (state >> 11) as f64 / (1u64 << 53) as f64 };
    for _ in 0..2000 {
        let (a, d) = ([next(), next()], [next() - 0.5, next() - 0.5]);
        let t = [next() * 4.0, next() * 4.0];
        let (b, c) = ([a[0] + d[0] * t[0], a[1] + d[1] * t[0]], [a[0] + d[0] * t[1] + f64::EPSILON * next(), a[1] + d[1] * t[1]]);
        let sign = |x: f64| x.partial_cmp(&0.0).unwrap();
        assert_eq!(sign(orient2d(a, b, c)), sign(orient2d(b, c, a)));
        assert_eq!(sign(orient2d(a, b, c)), sign(orient2d(c, a, b)));
        assert_eq!(sign(orient2d(a, b, c)), sign(orient2d(b, a, c)).reverse());
        let e = [c[0] + next() * 1e-3, c[1] + next() * 1e-3];
        if orient2d(a, b, c) > 0.0 {
            assert_eq!(sign(incircle(a, b, c, e)), sign(incircle(b, c, a, e)));
            assert_eq!(sign(incircle(a, b, c, a)), std::cmp::Ordering::Equal);
        }
    }
    assert_eq!(orient2d([0.0, 0.0], [1.0, 1.0], [3.0, 3.0]), 0.0);
    assert_eq!(incircle([1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]), 0.0);
    assert!(incircle([1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, 0.5]) > 0.0);
    assert!(incircle([1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [2.0, 2.0]) < 0.0);
}

fn spade_cross_check(domain: &PlanarDomain, controls: &MeshControls) {
    use spade::{ConstrainedDelaunayTriangulation, Point2, Triangulation};
    let outcome = mesh_domain(domain, &MeshControls { smoothing_iterations: 0, ..controls.clone() }).unwrap();
    let mesh = &outcome.mesh;
    let mut owners: HashMap<(u32, u32), usize> = HashMap::new();
    for t in &mesh.tris {
        for i in 0..3 {
            *owners.entry((t[i].min(t[(i + 1) % 3]), t[i].max(t[(i + 1) % 3]))).or_default() += 1;
        }
    }
    let mut reference = ConstrainedDelaunayTriangulation::<Point2<f64>>::new();
    let handles: Vec<_> = mesh.points.iter().map(|p| reference.insert(Point2::new(p[0], p[1])).unwrap()).collect();
    for (&(a, b), &count) in &owners {
        if count == 1 {
            reference.add_constraint(handles[a as usize], handles[b as usize]);
        }
    }
    let inside = |p: [f64; 2]| point_in_polygon(p, &domain.outer) && !domain.holes.iter().any(|h| point_in_polygon(p, h));
    let theirs = TriMesh2 { points: mesh.points.clone(), tris: reference.inner_faces().filter_map(|face| {
        let v = face.vertices().map(|v| v.fix().index() as u32);
        let p = v.map(|i| mesh.points[i as usize]);
        inside([(p[0][0] + p[1][0] + p[2][0]) / 3.0, (p[0][1] + p[1][1] + p[2][1]) / 3.0]).then_some(v)
    }).collect() };
    let angles = |m: &TriMesh2| {
        let mut all: Vec<f64> = m.tris.iter().flat_map(|t| { let p = t.map(|v| m.points[v as usize]); (0..3).map(move |i| corner_angle(p[(i + 2) % 3], p[i], p[(i + 1) % 3])) }).collect();
        all.sort_by(f64::total_cmp);
        all
    };
    assert_eq!(theirs.tris.len(), mesh.tris.len());
    assert!((mesh_area(&TriMesh2 { points: theirs.points.clone(), tris: theirs.tris.iter().map(|t| { let p = t.map(|v| theirs.points[v as usize]); if orient2d(p[0], p[1], p[2]) > 0.0 { *t } else { [t[0], t[2], t[1]] } }).collect() }) - mesh_area(mesh)).abs() < 1e-9);
    let (ours, reference_angles) = (angles(mesh), angles(&theirs));
    for (x, y) in ours.iter().zip(&reference_angles) {
        assert!((x - y).abs() < 1e-6, "angle {x} against spade {y}");
    }
    assert!((tri_mesh_quality(mesh).min_angle_deg - reference_angles[0]).abs() < 1e-6);
}

#[test]
fn constrained_delaunay_matches_the_spade_reference() {
    let law: Value = serde_json::from_str(include_str!("../🧫️fixtures/🎛️controlled-mesh.json")).unwrap();
    spade_cross_check(&square(), &MeshControls { size: 0.2, ..MeshControls::default() });
    spade_cross_check(&domain_from(&law["domains"]["lShape"]), &MeshControls { size: 0.25, ..MeshControls::default() });
    spade_cross_check(&plate_with_circle(), &MeshControls { size: 0.25, ..MeshControls::default() });
    spade_cross_check(&plate_with_circle(), &MeshControls { size: 0.4, sources: vec![SizeSource::Point { at: [0.5, 0.5], size: 0.05, radius: Some(0.2) }], ..MeshControls::default() });
}

#[test]
fn fifty_thousand_elements_mesh_quickly() {
    let controls = MeshControls { size: 0.0075, max_elements: 100_000, smoothing_iterations: 3, ..MeshControls::default() };
    let start = Instant::now();
    let outcome = mesh_domain(&square(), &controls).unwrap();
    let elapsed = start.elapsed();
    eprintln!("mesh_domain: {} elements, {} nodes in {elapsed:?}", outcome.mesh.tris.len(), outcome.mesh.points.len());
    assert!(outcome.mesh.tris.len() > 30_000 && !outcome.truncated);
    assert!(outcome.quality.min_angle_deg >= 25.0 - 1e-9);
    assert!(elapsed.as_secs() < if cfg!(debug_assertions) { 60 } else { 2 });
}

#[test]
fn mounted_slot_caps_cannot_hold_a_controlled_mesh() {
    let outcome = mesh_domain(&square(), &MeshControls { size: 0.25, ..MeshControls::default() }).unwrap();
    eprintln!("unit square at 0.25 m: {} points, {} triangles; mounted caps {MOUNTED_MESH_POINT_SLOTS} points, {MOUNTED_MESH_TRIANGLE_SLOTS} triangles", outcome.mesh.points.len(), outcome.mesh.tris.len());
    assert!(outcome.mesh.tris.len() > MOUNTED_MESH_TRIANGLE_SLOTS);
}

#[test]
fn acute_concave_rotated_and_multi_hole_domains_terminate_and_cover() {
    let acute = PlanarDomain { outer: vec![[0.0, 0.0], [4.0, 0.0], [3.8, 1.4]], holes: vec![] };
    let star = PlanarDomain { outer: (0..14).map(|i| { let r = if i % 2 == 0 { 2.0 } else { 0.8 }; let a = std::f64::consts::TAU * i as f64 / 14.0; [r * a.cos(), r * a.sin()] }).collect(), holes: vec![] };
    let holes = PlanarDomain { outer: vec![[0.0, 0.0], [6.0, 0.0], [6.0, 3.0], [0.0, 3.0]], holes: vec![circle([1.5, 1.5], 0.6, 20), circle([3.0, 1.0], 0.3, 12), circle([4.5, 1.8], 0.5, 16)] };
    let comb = PlanarDomain { outer: vec![[0.0, 0.0], [5.0, 0.0], [5.0, 2.0], [4.0, 2.0], [4.0, 0.5], [3.0, 0.5], [3.0, 2.0], [2.0, 2.0], [2.0, 0.5], [1.0, 0.5], [1.0, 2.0], [0.0, 2.0]], holes: vec![] };
    for domain in [&acute, &star, &holes, &comb] {
        let outcome = mesh_domain(domain, &MeshControls { size: 0.3, ..MeshControls::default() }).unwrap();
        assert_valid(domain, &outcome);
        assert!(!outcome.truncated);
    }
    for degrees in (0..90).step_by(7) {
        let a = f64::from(degrees).to_radians();
        let turned = PlanarDomain { outer: square().outer.iter().map(|p| [p[0] * a.cos() - p[1] * a.sin() + 3.0, p[0] * a.sin() + p[1] * a.cos() - 2.0]).collect(), holes: vec![] };
        let outcome = mesh_domain(&turned, &MeshControls { size: 0.1, ..MeshControls::default() }).unwrap();
        assert_valid(&turned, &outcome);
        assert!(outcome.quality.min_angle_deg >= 25.0 - 1e-9, "{degrees} degrees: {}", outcome.quality.min_angle_deg);
    }
}
