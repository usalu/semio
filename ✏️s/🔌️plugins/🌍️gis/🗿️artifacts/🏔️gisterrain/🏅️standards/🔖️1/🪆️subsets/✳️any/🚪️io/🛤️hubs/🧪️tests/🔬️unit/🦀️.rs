//! 🧪️ Hub edges of the terrain: the language-agnostic fixture (asymmetric grid with one missing sample), the third-party
//! `gltf` reader over the hub's export of the mesh and the third-party `image` PNG codec over the height map.

use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn terrain_fixture() -> GisTerrainSnapshot {
    let fixture = fixture();
    let source = ElevationSource {
        bounds: serde_json::from_value(fixture["bounds"].clone()).unwrap(),
        rows_millimetres: serde_json::from_value(fixture["rowsMillimetres"].clone()).unwrap(),
        missing_samples: fixture["missingSamples"].as_str().map(str::to_owned),
    };
    source.validate().unwrap();
    GisTerrainSnapshot { exaggeration: fixture["exaggeration"].as_f64().unwrap(), elevation_source: Some(source), ..GisTerrainSnapshot::default() }
}

#[test]
fn mesh_places_every_present_sample_in_metres_around_the_centre_of_the_bounds() {
    let outcome = terrain_to_mesh(&terrain_fixture()).unwrap();
    assert!(outcome.diagnostics.is_empty());
    let surface = &outcome.value.meshes[0];
    assert_eq!(surface.id, "gisterrain-surface;crs=CRS84;bounds=5.5,50.5,5.6,50.55;size=3,2;exaggeration=2");
    let per_degree = fixture()["mesh"]["metresPerDegreeOfLatitude"].as_f64().unwrap();
    let expected: Vec<[f64; 3]> = serde_json::from_value(fixture()["mesh"]["vertices"].clone()).unwrap();
    assert_eq!(surface.primitives[0].positions.len(), expected.len());
    for (position, [lon, lat, z]) in surface.primitives[0].positions.iter().zip(expected) {
        assert!((position.x - (lon - 5.55) * per_degree * 50.525_f64.to_radians().cos()).abs() < 1e-6);
        assert!((position.y - (lat - 50.525) * per_degree).abs() < 1e-6);
        assert!((position.z - z).abs() < 1e-9);
    }
    let at = |index: u32| &surface.primitives[0].positions[index as usize];
    for face in surface.primitives[0].indices.chunks_exact(3) {
        let [a, b, c] = [at(face[0]), at(face[1]), at(face[2])];
        assert!((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x) > 0.0, "faces wind counterclockwise seen from above");
    }
}

#[test]
fn mesh_round_trip_is_exact_for_elevations_bounds_and_holes() {
    let terrain = terrain_fixture();
    let imported = mesh_to_terrain(&terrain_to_mesh(&terrain).unwrap().value).unwrap();
    assert!(imported.diagnostics.is_empty());
    assert_eq!(imported.value, terrain);
}

#[test]
fn a_small_region_far_from_the_origin_keeps_millimetres() {
    let source = ElevationSource { bounds: [179.999_98, 84.999_98, 179.999_99, 84.999_99], rows_millimetres: vec![vec![1, -2, 3], vec![4, 5, 6], vec![7, 8, -9]], missing_samples: None };
    let terrain = GisTerrainSnapshot { exaggeration: 1.5, elevation_source: Some(source), ..GisTerrainSnapshot::default() };
    let mesh = terrain_to_mesh(&terrain).unwrap().value;
    assert!(mesh.meshes[0].primitives[0].positions.iter().all(|position| position.x.abs() < 1.0 && position.y.abs() < 1.0));
    assert_eq!(mesh_to_terrain(&mesh).unwrap().value, terrain);
}

#[test]
fn gltf_reader_sees_the_same_surface() {
    let mesh = terrain_to_mesh(&terrain_fixture()).unwrap().value;
    let bytes = semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&mesh, semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat::Gltf).unwrap();
    let (document, buffers, _) = gltf::import_slice(&bytes).unwrap();
    let primitive = document.meshes().next().unwrap().primitives().next().unwrap();
    let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()].0));
    let mut heights: Vec<f32> = reader.read_positions().unwrap().map(|position| position[2]).collect();
    heights.sort_by(f32::total_cmp);
    assert_eq!(heights, [-8.5, 0.0, 2.0, 7.0, 17696.246]);
    assert_eq!(reader.read_indices().unwrap().into_u32().count(), mesh.meshes[0].primitives[0].indices.len());
}

#[test]
fn a_mesh_without_a_georeference_is_refused() {
    let mut mesh = terrain_to_mesh(&terrain_fixture()).unwrap().value;
    mesh.meshes[0].id = "surface".into();
    assert!(mesh_to_terrain(&mesh).is_err());
    assert!(terrain_to_mesh(&GisTerrainSnapshot::default()).is_err());
}

#[test]
fn height_map_is_north_up_terrarium_that_the_png_codec_preserves() {
    let outcome = terrain_to_image(&terrain_fixture()).unwrap();
    let image = &outcome.value;
    assert_eq!((image.width, image.height), (3, 2));
    let pixels: Vec<u8> = serde_json::from_value::<Vec<[u8; 4]>>(fixture()["terrariumNorthUp"].clone()).unwrap().concat();
    assert_eq!(image.frames[0].rgba8, pixels);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code.as_str(), "gis.terrain.quantized");
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_raw(image.width, image.height, image.frames[0].rgba8.clone()).unwrap().write_to(&mut png, image::ImageFormat::Png).unwrap();
    assert_eq!(image::load_from_memory(png.get_ref()).unwrap().to_rgba8().into_raw(), pixels);
}

#[test]
fn height_map_round_trip_is_within_the_terrarium_step() {
    let terrain = terrain_fixture();
    let imported = image_to_terrain(&terrain_to_image(&terrain).unwrap().value).unwrap().value;
    let (before, after) = (terrain.elevation_source.unwrap(), imported.elevation_source.unwrap());
    assert_eq!((before.bounds, &before.missing_samples, imported.exaggeration), (after.bounds, &after.missing_samples, terrain.exaggeration));
    before.rows_millimetres.iter().flatten().zip(after.rows_millimetres.iter().flatten()).for_each(|(a, b)| assert!((a - b).abs() <= 2, "{a} {b}"));
}

#[test]
fn pixels_without_scale_and_elevations_outside_terrarium_are_refused() {
    let mut image = terrain_to_image(&terrain_fixture()).unwrap().value;
    image.metadata.retain(|entry| entry.key != "gis:bounds");
    assert!(image_to_terrain(&image).is_err());
    let source = ElevationSource { bounds: [0.0, 0.0, 1.0, 1.0], rows_millimetres: vec![vec![40_000_000, 0], vec![0, 0]], missing_samples: None };
    assert!(terrain_to_image(&GisTerrainSnapshot { elevation_source: Some(source), ..GisTerrainSnapshot::default() }).is_err());
}

#[test]
fn registered_entries_run_on_snapshot_packs() {
    let routes: Vec<(&str, &str)> = entries().iter().map(|entry| (entry.from.subset.0, entry.into.subset.0)).collect();
    assert_eq!(routes, [("image", "*"), ("mesh", "*"), ("*", "image"), ("*", "mesh")]);
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 16 << 20, maximum_capacity_bytes: 16 << 20, maximum_release_bytes: 16 << 20, maximum_depth: 512 };
    let (mut receive, mut publish) = (|_| true, |_| true);
    let mut decode = semio_framework_value::NativeDecodeControl::new(grant.maximum_capacity_bytes, &mut receive);
    let mut encode = semio_framework_value::NativeEncodeControl::new(grant.maximum_capacity_bytes, &mut publish);
    let mut control = IoRunControl::new(&mut decode, &mut encode, grant);
    let native = IoPayload::Binary(<GisTerrainSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&terrain_fixture()));
    let mesh = (entries()[3].run)(&native, &mut control).unwrap();
    let back = (entries()[1].run)(&mesh.value, &mut control).unwrap();
    assert_eq!(unpack::<GisTerrainSnapshot>(&back.value).unwrap(), terrain_fixture());
}

#[test]
fn entries_match_the_descriptor_parity_fixture_of_the_typescript_mirror() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📇️descriptor-parity.json")).unwrap();
    let registered: Vec<Value> = entries()
        .iter()
        .map(|entry| {
            let dialect = |d: Dialect| serde_json::json!({ "artifactKind": d.artifact_kind, "standard": d.standard.0, "subset": d.subset.0 });
            serde_json::json!({ "from": dialect(entry.from), "into": dialect(entry.into), "fidelity": format!("{:?}", entry.fidelity), "sniffs": entry.sniff.is_some() })
        })
        .collect();
    assert_eq!(Value::from(registered), fixture["entries"]);
}
