use super::*;
use crate::TerrainElevationGrid;
use serde_json::Value;

fn session(source: &Value, origin: [f64; 2], exaggeration: f64) -> TerrainSessionCore {
    let mut session = TerrainSessionCore::default();
    session.set_project_origin(origin[0], origin[1]);
    session.set_exaggeration(exaggeration);
    assert!(session.set_elevation_grid(Some(TerrainElevationGrid {
        bounds: serde_json::from_value(source["bounds"].clone()).unwrap(),
        rows_millimetres: serde_json::from_value(source["rowsMillimetres"].clone()).unwrap(),
        missing_samples: source["missingSamples"].as_str().map(str::to_owned),
    })));
    session
}

#[test]
fn cell_walk_keeps_every_pinned_hit() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let origin = serde_json::from_value(fixture["origin"].clone()).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let session = session(&case["source"], origin, fixture["exaggeration"].as_f64().unwrap());
        for ray in case["rays"].as_array().unwrap() {
            let vector = |key: &str| serde_json::from_value::<[f64; 3]>(ray[key].clone()).unwrap();
            let hit = session.pick_elevation_grid(vector("origin"), vector("direction"));
            let expected = &ray["hit"];
            assert_eq!(hit.is_some(), !expected.is_null(), "{} {ray}", case["name"]);
            let Some(hit) = hit else { continue };
            assert_eq!(serde_json::json!(hit.sample), expected["sample"], "{ray}");
            for (actual, expected) in hit.position.into_iter().chain(hit.coordinates).zip(
                expected["position"].as_array().unwrap().iter().chain(expected["coordinates"].as_array().unwrap()),
            ) {
                assert!((actual - expected.as_f64().unwrap()).abs() <= 1.0e-9 * actual.abs().max(1.0), "{ray}");
            }
        }
    }
}

#[test]
fn cell_walk_equals_testing_every_face_at_the_largest_grid() {
    let rows_millimetres: Vec<Vec<i32>> = (0..65).map(|row| (0..65).map(|column| ((row * 37 + column * 91 + row * column * 13) % 4001 - 2000) * 100).collect()).collect();
    let mut session = TerrainSessionCore::default();
    session.set_project_origin(5.5, 50.5);
    assert!(session.set_elevation_grid(Some(TerrainElevationGrid { bounds: [5.0, 50.0, 6.0, 51.0], rows_millimetres, missing_samples: None })));
    let mesh = session.terrain_tile_mesh(0, 0, 0).unwrap();
    let vertex = |index: u32| std::array::from_fn(|axis| f64::from(mesh.positions[index as usize * 3 + axis]));
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    for index in 0..600 {
        let target = [(next() - 0.5) * 80_000.0, (next() - 0.5) * 120_000.0, (next() - 0.5) * 300.0];
        let origin = match index % 4 {
            0 => [target[0], target[1], 20_000.0],
            1 => [(next() - 0.5) * 140_000.0, (next() - 0.5) * 220_000.0, 2_000.0 + next() * 30_000.0],
            2 => [(next() - 0.5) * 210_000.0, target[1], 250.0 + next() * 400.0],
            _ => vertex((next() * 4_225.0) as u32),
        };
        let origin = if index % 4 == 3 { [origin[0], origin[1], 20_000.0] } else { origin };
        let direction = if index % 4 == 3 { [0.0, 0.0, -1.0] } else { std::array::from_fn(|axis| target[axis] - origin[axis]) };
        let scale = direction.into_iter().map(f64::abs).fold(0.0, f64::max);
        let direction = direction.map(|component| component / scale);
        let brute = mesh.indices.as_chunks::<3>().0.iter().filter_map(|&face| {
            let [a, b, c] = face.map(vertex);
            triangle_hit(origin, direction, a, b, c)
        }).min_by(f64::total_cmp);
        let walked = session.pick_elevation_grid(origin, direction).map(|hit| hit.position);
        assert_eq!(walked, brute.map(|distance| std::array::from_fn(|axis| direction[axis].mul_add(distance, origin[axis]))), "ray {index}");
    }
}
