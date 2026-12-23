//! 🧪️ Shared mesh topology fixtures.

use std::collections::BTreeMap;

use super::{MeshTopology, MeshTopologyBuilder, Silhouettes, View};

type Point = [f32; 3];

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🕸️topology/🔣️.json")).expect("mesh topology fixture")
}

fn point(value: &serde_json::Value) -> Point {
    std::array::from_fn(|axis| value[axis].as_f64().expect("fixture coordinate") as f32)
}

fn key(mut segment: [Point; 2]) -> [[u32; 3]; 2] {
    segment.sort_by(|a, b| a.partial_cmp(b).expect("finite fixture point"));
    segment.map(|point| point.map(f32::to_bits))
}

fn sorted(segments: impl Iterator<Item = [Point; 2]>) -> Vec<[[u32; 3]; 2]> {
    let mut keys: Vec<_> = segments.map(key).collect();
    keys.sort_unstable();
    keys
}

fn build(triangles: &[[Point; 3]], normals: bool, budget: usize) -> MeshTopology {
    let mut builder = MeshTopologyBuilder::with_capacity(triangles.len());
    for triangle in triangles {
        builder.add(*triangle, normals.then_some(*triangle));
    }
    loop {
        if let Some(topology) = builder.step(budget) {
            return topology;
        }
    }
}

fn facing(topology: &MeshTopology, view: [f64; 3]) -> Vec<f64> {
    (0..topology.faces()).map(|face| topology.normal(face).iter().zip(view).map(|(a, b)| a * b).sum()).collect()
}

#[test]
fn fixture_meshes_give_creases_boundaries_and_silhouettes_in_any_order() {
    for case in fixture()["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let mut triangles: Vec<[Point; 3]> = case["triangles"].as_array().unwrap().iter().map(|triangle| std::array::from_fn(|corner| point(&triangle[corner]))).collect();
        for budget in [1, 7, 4096] {
            let topology = build(&triangles, false, budget);
            if let Some(edges) = case["edges"].as_u64() {
                assert_eq!(topology.edges() as u64, edges, "{id}");
            }
            let view = std::array::from_fn(|axis| case["view"][axis].as_f64().unwrap());
            let facing = facing(&topology, view);
            let expected = |name: &str| sorted(case[name].as_array().unwrap().iter().map(|edge| [point(&edge[0]), point(&edge[1])]));
            assert_eq!(sorted(topology.creases(case["creaseAngle"].as_f64().unwrap()).map(|edge| topology.points(edge))), expected("creases"), "{id} creases");
            assert_eq!(sorted(topology.boundaries().map(|edge| topology.points(edge))), expected("boundaries"), "{id} boundaries");
            assert_eq!(sorted(topology.silhouettes(Silhouettes::Edges { facing: &facing })), expected("silhouettes"), "{id} silhouettes");
            triangles.reverse();
        }
    }
}

fn sphere(latitudes: usize, longitudes: usize) -> Vec<[Point; 3]> {
    let vertex = |i: usize, j: usize| -> Point {
        if i == 0 || i == latitudes {
            return [0.0, if i == 0 { 1.0 } else { -1.0 }, 0.0];
        }
        let polar = std::f64::consts::PI * i as f64 / latitudes as f64;
        let around = std::f64::consts::TAU * (j % longitudes) as f64 / longitudes as f64;
        [(polar.sin() * around.cos()) as f32, polar.cos() as f32, (polar.sin() * around.sin()) as f32]
    };
    let mut triangles = Vec::new();
    for i in 0..latitudes {
        for j in 0..longitudes {
            let [a, b, c, d] = [vertex(i, j), vertex(i, j + 1), vertex(i + 1, j), vertex(i + 1, j + 1)];
            if i > 0 {
                triangles.push([a, b, d]);
            }
            if i + 1 < latitudes {
                triangles.push([a, d, c]);
            }
        }
    }
    triangles
}

#[test]
fn interpolated_sphere_silhouettes_are_closed_chains_without_branches() {
    let fixture = fixture();
    let case = &fixture["sphere"];
    let triangles = sphere(case["latitudes"].as_u64().unwrap() as usize, case["longitudes"].as_u64().unwrap() as usize);
    let topology = build(&triangles, true, 64);
    assert_eq!(topology.boundaries().count(), 0);
    let direction: [f64; 3] = std::array::from_fn(|axis| case["view"][axis].as_f64().unwrap());
    let eye: [f64; 3] = std::array::from_fn(|axis| case["eye"][axis].as_f64().unwrap());
    for view in [View::Direction(direction), View::Eye(eye)] {
        let facing = facing(&topology, direction);
        let segments: Vec<_> = topology.silhouettes(Silhouettes::Interpolated { facing: &facing, view }).collect();
        assert!(segments.len() > 16, "{view:?}");
        let mut degree = BTreeMap::<[u32; 3], usize>::new();
        for segment in &segments {
            for end in segment {
                *degree.entry(end.map(f32::to_bits)).or_default() += 1;
                let towards: [f64; 3] = match view {
                    View::Direction(direction) => direction,
                    View::Eye(eye) => std::array::from_fn(|axis| eye[axis] - f64::from(end[axis])),
                };
                let length = towards.iter().map(|part| part * part).sum::<f64>().sqrt();
                let cosine: f64 = end.iter().zip(towards).map(|(a, b)| f64::from(*a) * b / length).sum();
                assert!(cosine.abs() < 0.03, "{view:?} {cosine}");
            }
        }
        assert!(degree.values().all(|count| *count == 2), "{view:?} {degree:?}");
    }
}

#[test]
fn edge_silhouettes_of_a_closed_mesh_form_cycles() {
    let triangles = sphere(16, 24);
    let topology = build(&triangles, false, 64);
    let facing = facing(&topology, [0.3, 0.5, 1.0]);
    let mut degree = BTreeMap::<[u32; 3], usize>::new();
    for segment in topology.silhouettes(Silhouettes::Edges { facing: &facing }) {
        for end in segment {
            *degree.entry(end.map(f32::to_bits)).or_default() += 1;
        }
    }
    assert!(!degree.is_empty() && degree.values().all(|count| count % 2 == 0));
}
