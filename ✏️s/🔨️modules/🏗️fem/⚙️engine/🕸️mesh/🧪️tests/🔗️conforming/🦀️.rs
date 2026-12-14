use super::controlled_mesh_tests::{mesh_area, plate_with_circle};
use super::*;
use std::collections::{HashMap, HashSet};

fn rectangle(x0: f64, y0: f64, x1: f64, y1: f64) -> PlanarDomain {
    PlanarDomain { outer: vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]], holes: vec![] }
}

fn region(domain: PlanarDomain, size: f64) -> MeshRegion {
    MeshRegion { domain, controls: MeshControls { size, ..MeshControls::default() } }
}

type Key = (u64, u64);

fn key(p: [f64; 2]) -> Key {
    (p[0].to_bits(), p[1].to_bits())
}

fn edges_of(mesh: &TriMesh2) -> HashSet<(Key, Key)> {
    mesh.tris
        .iter()
        .flat_map(|t| (0..3).map(move |i| (key(mesh.points[t[i] as usize]), key(mesh.points[t[(i + 1) % 3] as usize]))))
        .map(|(a, b)| (a.min(b), a.max(b)))
        .collect()
}

fn region_area(outcome: &MeshOutcome) -> f64 {
    mesh_area(&outcome.mesh)
}

fn assert_no_hanging_nodes(outcomes: &[MeshOutcome]) {
    let all: HashSet<(Key, Key)> = outcomes.iter().flat_map(|outcome| edges_of(&outcome.mesh)).collect();
    let points: HashSet<Key> = all.iter().flat_map(|&(a, b)| [a, b]).collect();
    let coordinates = |k: Key| [f64::from_bits(k.0), f64::from_bits(k.1)];
    for &(a, b) in &all {
        let (pa, pb) = (coordinates(a), coordinates(b));
        for &vertex in &points {
            if vertex != a && vertex != b {
                assert!(segment_distance(coordinates(vertex), pa, pb) > 1e-9, "vertex {:?} hangs on the edge {pa:?}-{pb:?}", coordinates(vertex));
            }
        }
    }
}

#[test]
fn adjacent_rectangles_share_every_interface_vertex() {
    let outcomes = mesh_regions(&[region(rectangle(0.0, 0.0, 1.0, 1.0), 0.2), region(rectangle(1.0, 0.0, 2.0, 1.0), 0.2)]).unwrap();
    let on_interface = |outcome: &MeshOutcome| -> HashSet<Key> { outcome.mesh.points.iter().filter(|p| p[0] == 1.0).map(|&p| key(p)).collect() };
    let (left, right) = (on_interface(&outcomes[0]), on_interface(&outcomes[1]));
    assert!(left.len() >= 6 && left == right, "left {} right {}", left.len(), right.len());
    let shared: HashSet<(Key, Key)> = edges_of(&outcomes[0].mesh).intersection(&edges_of(&outcomes[1].mesh)).copied().collect();
    assert_eq!(shared.len(), left.len() - 1, "every interface edge is an edge of both meshes");
    assert!((region_area(&outcomes[0]) - 1.0).abs() < 1e-12 && (region_area(&outcomes[1]) - 1.0).abs() < 1e-12);
    assert_no_hanging_nodes(&outcomes);
    assert!(outcomes.iter().all(|outcome| outcome.quality.min_angle_deg >= 25.0 - 1e-9 && outcome.quality.min_jacobian_sign_positive));
}

#[test]
fn a_vertex_on_the_edge_of_another_region_splits_that_edge() {
    let outcomes = mesh_regions(&[region(rectangle(0.0, 0.0, 2.0, 1.0), 0.3), region(rectangle(0.35, 1.0, 1.15, 1.8), 0.3)]).unwrap();
    for corner in [[0.35, 1.0], [1.15, 1.0]] {
        assert!(outcomes[0].mesh.points.contains(&corner), "the big region has the T-junction vertex {corner:?}");
        assert!(outcomes[1].mesh.points.contains(&corner));
    }
    let big_edges = edges_of(&outcomes[0].mesh);
    let small_edges = edges_of(&outcomes[1].mesh);
    let touching: Vec<_> = small_edges.iter().filter(|(a, b)| f64::from_bits(a.1) == 1.0 && f64::from_bits(b.1) == 1.0).collect();
    assert!(!touching.is_empty() && touching.iter().all(|edge| big_edges.contains(edge)), "the small region's base edges are edges of the big region");
    assert!((region_area(&outcomes[0]) - 2.0).abs() < 1e-12 && (region_area(&outcomes[1]) - 0.64).abs() < 1e-12);
    assert_no_hanging_nodes(&outcomes);
}

#[test]
fn the_size_at_an_interface_is_the_smaller_of_both_regions() {
    let outcomes = mesh_regions(&[region(rectangle(0.0, 0.0, 1.0, 1.0), 0.5), region(rectangle(1.0, 0.0, 2.0, 1.0), 0.1)]).unwrap();
    let mut heights: Vec<f64> = outcomes[0].mesh.points.iter().filter(|p| p[0] == 1.0).map(|p| p[1]).collect();
    heights.sort_by(f64::total_cmp);
    assert!(heights.windows(2).all(|pair| pair[1] - pair[0] <= 0.1 + 1e-9), "the coarse side follows the fine side on the interface: {heights:?}");
    assert!(outcomes[1].mesh.tris.len() > 4 * outcomes[0].mesh.tris.len());
    assert_no_hanging_nodes(&outcomes);
}

#[test]
fn overlapping_regions_share_the_triangles_of_the_overlap() {
    let (small, big) = (rectangle(0.5, 0.5, 1.5, 1.5), rectangle(0.0, 0.0, 2.0, 2.0));
    let outcomes = mesh_regions(&[region(big, 0.3), region(small, 0.3)]).unwrap();
    let (big_edges, small_edges) = (edges_of(&outcomes[0].mesh), edges_of(&outcomes[1].mesh));
    assert!(small_edges.is_subset(&big_edges), "the stacked region is a sub-mesh of the one it lies on");
    assert!((region_area(&outcomes[1]) - 1.0).abs() < 1e-12);
    assert_no_hanging_nodes(&outcomes);
}

#[test]
fn identical_regions_get_identical_meshes() {
    let outcomes = mesh_regions(&[region(rectangle(0.0, 0.0, 1.0, 1.0), 0.2), region(rectangle(0.0, 0.0, 1.0, 1.0), 0.2)]).unwrap();
    assert_eq!(outcomes[0], outcomes[1]);
    assert_eq!(outcomes[0], mesh_domain(&rectangle(0.0, 0.0, 1.0, 1.0), &MeshControls { size: 0.2, ..MeshControls::default() }).unwrap());
}

#[test]
fn crossing_outlines_are_cut_where_they_cross() {
    let outcomes = mesh_regions(&[region(rectangle(0.0, 0.0, 2.0, 1.0), 0.25), region(rectangle(1.0, -0.5, 1.5, 1.5), 0.25)]).unwrap();
    for crossing in [[1.0, 0.0], [1.5, 0.0], [1.0, 1.0], [1.5, 1.0]] {
        assert!(outcomes[0].mesh.points.contains(&crossing) && outcomes[1].mesh.points.contains(&crossing), "{crossing:?}");
    }
    assert!((region_area(&outcomes[0]) - 2.0).abs() < 1e-12 && (region_area(&outcomes[1]) - 1.0).abs() < 1e-12);
    assert_no_hanging_nodes(&outcomes);
}

#[test]
fn anchors_become_vertices_in_every_region_they_touch() {
    let mut a = region(rectangle(0.0, 0.0, 1.0, 1.0), 0.5);
    let mut b = region(rectangle(1.0, 0.0, 2.0, 1.0), 0.5);
    let anchors = vec![[1.0, 0.37], [0.4, 0.61], [1.5, 0.2]];
    a.controls.anchor_points = anchors.clone();
    b.controls.anchor_points = anchors;
    let outcomes = mesh_regions(&[a, b]).unwrap();
    assert!(outcomes[0].mesh.points.contains(&[1.0, 0.37]) && outcomes[1].mesh.points.contains(&[1.0, 0.37]), "an anchor on the interface is a vertex of both");
    assert!(outcomes[0].mesh.points.contains(&[0.4, 0.61]) && !outcomes[1].mesh.points.contains(&[0.4, 0.61]));
    assert!(outcomes[1].mesh.points.contains(&[1.5, 0.2]));
    assert_no_hanging_nodes(&outcomes);
}

#[test]
fn a_conforming_build_steps_to_the_same_outcomes_as_the_one_shot_call() {
    let regions = [region(rectangle(0.0, 0.0, 1.0, 1.0), 0.1), region(rectangle(1.0, 0.0, 2.0, 0.5), 0.1)];
    let direct = mesh_regions(&regions).unwrap();
    let mut build = MeshBuild::conforming(&regions).unwrap();
    while build.step(32).unwrap().stage != MeshBuildStage::Done {}
    assert_eq!(build.region_count(), 2);
    assert_eq!((build.take_region_outcome(0).unwrap(), build.take_region_outcome(1).unwrap()), (direct[0].clone(), direct[1].clone()));
    assert!(build.take_region_outcome(0).is_none());
}

#[test]
fn the_union_matches_the_spade_constrained_delaunay_reference() {
    use spade::{ConstrainedDelaunayTriangulation, Point2, Triangulation};
    let regions = [region(rectangle(0.0, 0.0, 1.0, 1.0), 0.25), region(rectangle(1.0, 0.0, 2.0, 1.0), 0.25), region(rectangle(0.25, 1.0, 1.25, 1.75), 0.25)];
    let controls_free = |mut region: MeshRegion| {
        region.controls.smoothing_iterations = 0;
        region
    };
    let outcomes = mesh_regions(&regions.clone().map(controls_free)).unwrap();
    let mut points: Vec<[f64; 2]> = outcomes.iter().flat_map(|outcome| outcome.mesh.points.iter().copied()).collect();
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    points.dedup();
    let mut reference = ConstrainedDelaunayTriangulation::<Point2<f64>>::new();
    let handles: HashMap<Key, _> = points.iter().map(|&p| (key(p), reference.insert(Point2::new(p[0], p[1])).unwrap())).collect();
    let boundary: HashSet<(Key, Key)> = outcomes
        .iter()
        .flat_map(|outcome| {
            let mut owners: HashMap<(Key, Key), usize> = HashMap::new();
            for edge in outcome.mesh.tris.iter().flat_map(|t| (0..3).map(move |i| (key(outcome.mesh.points[t[i] as usize]), key(outcome.mesh.points[t[(i + 1) % 3] as usize])))) {
                *owners.entry((edge.0.min(edge.1), edge.0.max(edge.1))).or_default() += 1;
            }
            owners.into_iter().filter(|&(_, count)| count == 1).map(|(edge, _)| edge)
        })
        .collect();
    for &(a, b) in &boundary {
        reference.add_constraint(handles[&a], handles[&b]);
    }
    let inside = |p: [f64; 2]| regions.iter().any(|region| point_in_polygon(p, &region.domain.outer));
    let theirs: usize = reference
        .inner_faces()
        .filter(|face| {
            let p = face.vertices().map(|v| [v.position().x, v.position().y]);
            inside([(p[0][0] + p[1][0] + p[2][0]) / 3.0, (p[0][1] + p[1][1] + p[2][1]) / 3.0])
        })
        .count();
    let ours: HashSet<[Key; 3]> = outcomes
        .iter()
        .flat_map(|outcome| outcome.mesh.tris.iter().map(|t| { let mut k = t.map(|v| key(outcome.mesh.points[v as usize])); k.sort(); k }))
        .collect();
    assert_eq!(ours.len(), theirs, "one Delaunay triangulation of the union: {} against spade {theirs}", ours.len());
    let area: f64 = outcomes.iter().map(region_area).sum();
    assert!((area - (1.0 + 1.0 + 0.75)).abs() < 1e-12);
}

#[test]
fn a_single_region_conforming_build_equals_mesh_domain() {
    let domain = plate_with_circle();
    let controls = MeshControls { size: 0.3, ..MeshControls::default() };
    assert_eq!(mesh_regions(&[MeshRegion { domain: domain.clone(), controls: controls.clone() }]).unwrap()[0], mesh_domain(&domain, &controls).unwrap());
    assert!(mesh_regions(&[]).is_err());
}

#[test]
fn the_language_agnostic_fixture_cases_hold() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔗️conforming-mesh.json")).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let regions: Vec<MeshRegion> = case["regions"].as_array().unwrap().iter().map(|region| region_of(&serde_json::from_value::<Vec<[f64; 2]>>(region["outer"].clone()).unwrap(), region["size"].as_f64().unwrap())).collect();
        let outcomes = mesh_regions(&regions).unwrap();
        let areas: Vec<f64> = serde_json::from_value(case["areas"].clone()).unwrap();
        for (outcome, area) in outcomes.iter().zip(&areas) {
            assert!((region_area(outcome) - area).abs() < 1e-9 * area, "{name}: area {} against {area}", region_area(outcome));
            assert!(outcome.quality.min_angle_deg >= case["minAngleAtLeast"].as_f64().unwrap() - 1e-9, "{name}");
        }
        let sets: Vec<HashSet<Key>> = outcomes.iter().map(|outcome| outcome.mesh.points.iter().map(|&p| key(p)).collect()).collect();
        let shared: HashSet<Key> = sets[0].intersection(&sets[1]).copied().collect();
        assert!(shared.len() as u64 >= case["sharedVerticesAtLeast"].as_u64().unwrap(), "{name}: {} shared vertices", shared.len());
        assert_no_hanging_nodes(&outcomes);
        if let Some(spacing) = case["maxInterfaceSpacing"].as_f64() {
            let mut along: Vec<f64> = shared.iter().map(|&k| f64::from_bits(k.1)).collect();
            along.sort_by(f64::total_cmp);
            assert!(along.windows(2).all(|pair| pair[1] - pair[0] <= spacing + 1e-9), "{name}: {along:?}");
        }
    }
}

fn region_of(outer: &[[f64; 2]], size: f64) -> MeshRegion {
    region(PlanarDomain { outer: outer.to_vec(), holes: vec![] }, size)
}
