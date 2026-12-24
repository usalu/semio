use super::*;
use crate::TerrainElevationGrid;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

#[test]
fn every_vertex_of_a_planar_surface_carries_its_true_slope_aspect_and_hillshade_coordinate() {
    let fixture = fixture();
    let bounds: [f64; 4] = serde_json::from_value(fixture["bounds"].clone()).unwrap();
    for surface in fixture["surfaces"].as_array().unwrap() {
        let east = surface["eastStepMillimetres"].as_i64().unwrap() as i32;
        let north = surface["northStepMillimetres"].as_i64().unwrap() as i32;
        let rows_millimetres = (0..3).map(|row| (0..3).map(|column| column * east + row * north).collect()).collect();
        let grid = TerrainElevationGrid { bounds, rows_millimetres, missing_samples: None };
        let mesh = grid.mesh(0.0, 0.0, surface["exaggeration"].as_f64().unwrap()).unwrap();
        let slope = surface["slopeDegrees"].as_f64().unwrap() / catalog().slope_maximum_degrees;
        let shade = surface["hillshade"].as_f64().unwrap();
        let aspect = surface["aspectDegrees"].as_f64().map_or([0.5, 0.5], |degrees| {
            let (east, north) = degrees.to_radians().sin_cos();
            [0.5 + 0.5 * east, 0.5 + 0.5 * north]
        });
        assert_eq!(mesh.ramp_uvs(TerrainDisplayMode::Slope).len(), 18);
        for vertex in 0..9 {
            let at = |mode, axis: usize| f64::from(mesh.ramp_uvs(mode)[vertex * 2 + axis]);
            let name = surface["name"].as_str().unwrap();
            assert!((at(TerrainDisplayMode::Slope, 1) - slope).abs() < 1e-4, "{name} slope");
            assert!((at(TerrainDisplayMode::Hillshade, 1) - shade).abs() < 1e-4, "{name} hillshade");
            for axis in 0..2 {
                assert!((at(TerrainDisplayMode::Aspect, axis) - aspect[axis]).abs() < 1e-4, "{name} aspect");
            }
        }
    }
}

#[test]
fn a_chosen_sun_lights_the_planar_surfaces_of_the_shared_fixture() {
    let fixture = fixture();
    let bounds: [f64; 4] = serde_json::from_value(fixture["bounds"].clone()).unwrap();
    for light in fixture["suns"].as_array().unwrap() {
        let surface = fixture["surfaces"].as_array().unwrap().iter().find(|surface| surface["name"] == light["surface"]).unwrap();
        let east = surface["eastStepMillimetres"].as_i64().unwrap() as i32;
        let north = surface["northStepMillimetres"].as_i64().unwrap() as i32;
        let rows_millimetres = (0..3).map(|row| (0..3).map(|column| column * east + row * north).collect()).collect();
        let grid = TerrainElevationGrid { bounds, rows_millimetres, missing_samples: None };
        let sun = TerrainSun { azimuth_degrees: light["azimuthDegrees"].as_u64().unwrap() as u32, altitude_degrees: light["altitudeDegrees"].as_u64().unwrap() as u32 };
        let mesh = grid.mesh_lit(0.0, 0.0, 1.0, sun).unwrap();
        let shade = light["hillshade"].as_f64().unwrap();
        for vertex in mesh.ramp_uvs(TerrainDisplayMode::Hillshade).as_chunks::<2>().0 {
            assert!((f64::from(vertex[1]) - shade).abs() < 1e-4, "{}", light["name"]);
        }
    }
}

#[test]
fn ramp_coordinates_map_to_the_shared_fixture_colours() {
    for row in fixture()["colours"].as_array().unwrap() {
        let mode = TerrainDisplayMode::from_id(row["mode"].as_str().unwrap()).unwrap();
        let ramp = catalog().ramp(row["ramp"].as_str().unwrap()).unwrap();
        let uv: [f32; 2] = serde_json::from_value(row["uv"].clone()).unwrap();
        let expected: [u8; 3] = serde_json::from_value(row["rgb"].clone()).unwrap();
        assert_eq!(colour(mode, ramp, uv), expected, "{row}");
    }
}

#[test]
fn a_paint_colours_every_vertex_with_its_own_mode_and_ramp() {
    for row in fixture()["colours"].as_array().unwrap() {
        let (mode, ramp) = (row["mode"].as_str().unwrap(), row["ramp"].as_str().unwrap());
        let uv: Vec<f32> = serde_json::from_value(row["uv"].clone()).unwrap();
        let rgb: [f32; 3] = serde_json::from_value(row["rgb"].clone()).unwrap();
        let mut mesh = crate::TerrainTileMeshJson::default();
        match TerrainDisplayMode::from_id(mode).unwrap() {
            TerrainDisplayMode::Elevation => mesh.uvs = uv,
            TerrainDisplayMode::Slope => mesh.slope_uvs = uv,
            TerrainDisplayMode::Aspect => mesh.aspect_uvs = uv,
            TerrainDisplayMode::Hillshade => mesh.hillshade_uvs = uv,
        }
        assert_eq!(TerrainPaint::from_ids(mode, ramp).vertex_colours(&mesh), [rgb[0] / 255.0, rgb[1] / 255.0, rgb[2] / 255.0, 1.0], "{row}");
    }
    assert_eq!(TerrainPaint::from_ids("", ""), TerrainPaint::default());
}

#[test]
fn the_catalog_lists_exactly_the_typed_modes() {
    let listed: Vec<_> = catalog().modes.iter().map(|mode| mode.id.as_str()).collect();
    assert_eq!(listed, TerrainDisplayMode::ALL.map(TerrainDisplayMode::id));
}

#[test]
fn elevation_range_spans_the_samples_that_carry_faces() {
    let grid = TerrainElevationGrid { bounds: [0.0, 0.0, 0.002, 0.002], rows_millimetres: vec![vec![1_000, 2_500], vec![-500, 4_000]], missing_samples: None };
    assert_eq!(grid.elevation_range(), Some([-0.5, 4.0]));
}
