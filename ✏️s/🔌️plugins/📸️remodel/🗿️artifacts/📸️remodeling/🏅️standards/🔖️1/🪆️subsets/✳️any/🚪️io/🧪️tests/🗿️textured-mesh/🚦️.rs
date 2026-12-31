//! 🗿️ A generated 200 000-triangle textured surface survives storage, view preparation and GLB export; `gltf` and `png` are the independent readers.
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{remodeling_mesh_preview, remodeling_recolour_sparse, remodeling_view_data, REMODELING_VIEW_TRIANGLES_MAX, REMODELING_VIEW_TEXTURE_EDGE_MAX, scene_mesh_data, seed_remodeling_mesh};
use semio_plugin::mesh_io::{GlbExporter, MeshExporter};
use semio_plugin::MeshData;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, Float32Buffer, SparseCloud};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn number(value: &serde_json::Value, key: &str) -> usize {
    value[key].as_u64().unwrap() as usize
}

fn checker_png(edge: usize, checker: usize) -> Vec<u8> {
    let pixels: Vec<u8> = (0..edge * edge).flat_map(|at| if (at % edge / checker + at / edge / checker) % 2 == 0 { [220, 40, 40, 255] } else { [30, 60, 200, 255] }).collect();
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, edge as u32, edge as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&pixels).unwrap();
    bytes
}

fn textured_grid(fixture: &serde_json::Value) -> (MeshData, Vec<u8>) {
    let (columns, rows) = (number(fixture, "columns"), number(fixture, "rows"));
    let mut mesh = MeshData::default();
    for row in 0..=rows {
        for column in 0..=columns {
            let (u, v) = (column as f32 / columns as f32, row as f32 / rows as f32);
            mesh.positions.extend([u * 2.0 - 1.0, v * 2.0 - 1.0, (u * 7.0).sin() * (v * 5.0).cos() * 0.1]);
            mesh.uvs.extend([u, v]);
        }
    }
    for row in 0..rows {
        for column in 0..columns {
            let at = (row * (columns + 1) + column) as u32;
            let above = at + columns as u32 + 1;
            mesh.indices.extend([at, at + 1, above + 1, at, above + 1, above]);
        }
    }
    mesh.compute_normals();
    let png = checker_png(number(fixture, "textureEdge"), number(fixture, "checkerEdge"));
    mesh.paint_texture_base64 = Some(base64_codec::base64_standard_encode(&png));
    (mesh, png)
}

#[test]
fn large_textured_mesh_is_stored_read_back_and_exported() {
    let fixture = fixture();
    let (mesh, texture) = textured_grid(&fixture);
    assert_eq!((mesh.positions.len() / 3, mesh.indices.len() / 3), (number(&fixture, "vertices"), number(&fixture, "triangles")));
    let mut scene = default_remodeling_scene();
    seed_remodeling_mesh(&mut scene, &mesh).expect("a 200 000-triangle textured mesh is storable");
    assert!(scene.results.mesh.texture_asset_id.is_some());
    let stored = scene_mesh_data(&scene).expect("stored mesh reads back");
    assert!(stored.positions == mesh.positions && stored.normals == mesh.normals && stored.indices == mesh.indices && stored.uvs == mesh.uvs);
    assert_eq!(stored.paint_texture_base64, mesh.paint_texture_base64);

    let bytes = MeshExporter::export(&GlbExporter, &stored).expect("glb export");
    let glb = gltf::Gltf::from_slice(&bytes).expect("independent glTF reader accepts the file");
    let blob = glb.blob.as_deref().unwrap();
    let primitive = glb.meshes().next().unwrap().primitives().next().unwrap();
    let reader = primitive.reader(|buffer| (buffer.index() == 0).then_some(blob));
    assert!(reader.read_positions().unwrap().flatten().eq(mesh.positions.iter().copied()));
    assert!(reader.read_indices().unwrap().into_u32().eq(mesh.indices.iter().copied()));
    assert!(reader.read_tex_coords(0).unwrap().into_f32().eq(mesh.uvs.as_chunks::<2>().0.iter().map(|uv| [uv[0], 1.0 - uv[1]])));
    let base = primitive.material().pbr_metallic_roughness().base_color_texture().expect("material binds a colour texture").texture();
    let gltf::image::Source::View { view, mime_type } = base.source().source() else { panic!("the image is embedded") };
    assert_eq!(mime_type, "image/png");
    let embedded = &blob[view.offset()..view.offset() + view.length()];
    assert_eq!(embedded, texture);
    let decoded = png::Decoder::new(std::io::Cursor::new(embedded)).read_info().unwrap();
    assert_eq!((decoded.info().width as usize, decoded.info().height as usize), (number(&fixture, "textureEdge"), number(&fixture, "textureEdge")));
}

#[test]
fn view_preview_is_bounded_textured_and_keeps_the_surface_extent() {
    let fixture = fixture();
    let (mesh, _) = textured_grid(&fixture);
    let preview = remodeling_mesh_preview(&mesh, number(&fixture, "previewMaximumTriangles"), number(&fixture, "previewMaximumTextureEdge") as u32);
    let triangles = preview.indices.len() / 3;
    assert!(triangles > number(&fixture, "previewMaximumTriangles") / 4 && triangles <= number(&fixture, "previewMaximumTriangles"), "{triangles}");
    assert_eq!(preview.uvs.len() / 2, preview.positions.len() / 3);
    assert!(preview.indices.iter().all(|index| (*index as usize) < preview.positions.len() / 3));
    for axis in 0..2 {
        let extent = preview.positions.as_chunks::<3>().0.iter().map(|position| position[axis]).fold((0.0f32, 0.0f32), |range, value| (range.0.min(value), range.1.max(value)));
        assert!(extent.0 < -0.97 && extent.1 > 0.97, "{extent:?}");
    }
    let png = base64_codec::base64_standard_decode(preview.paint_texture_base64.as_deref().unwrap().as_bytes()).unwrap();
    let decoded = png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap();
    assert!(decoded.info().width <= 512 && decoded.info().height <= 512);
    assert_eq!(remodeling_mesh_preview(&preview, number(&fixture, "previewMaximumTriangles"), 512).indices, preview.indices);
}

#[test]
fn view_data_shows_only_a_real_mesh_and_frames_it() {
    let mut scene = default_remodeling_scene();
    let empty = remodeling_view_data(&scene, Default::default());
    assert!(empty.mesh_json.is_none() && empty.bounds.is_none(), "the placeholder is never shown");
    let (mesh, _) = textured_grid(&fixture());
    seed_remodeling_mesh(&mut scene, &mesh).expect("store");
    let view = remodeling_view_data(&scene, Default::default());
    let data: serde_json::Value = serde_json::from_str(view.mesh_json.as_deref().expect("mesh data")).expect("mesh data is json");
    let triangles = data["indices"].as_array().expect("indices").len() / 3;
    assert!(triangles > 0 && triangles <= REMODELING_VIEW_TRIANGLES_MAX);
    assert_eq!(data["uvs"].as_array().expect("uvs").len() / 2, data["positions"].as_array().expect("positions").len() / 3);
    let png = base64_codec::base64_standard_decode(data["paintTextureBase64"].as_str().expect("the display copy keeps its texture").as_bytes()).unwrap();
    let decoded = png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap();
    assert!(decoded.info().width.max(decoded.info().height) <= REMODELING_VIEW_TEXTURE_EDGE_MAX);
    assert!(data["colors"].as_array().expect("colors").iter().all(|channel| channel.as_f64() == Some(1.0)), "nothing tints the texture");
    assert!(view.mesh_json.as_deref().expect("mesh data").len() < number(&fixture(), "displayMaximumBytes"));
    let (low, high) = view.bounds.expect("bounds");
    assert!((0..3).all(|axis| low[axis] <= high[axis]));
    assert_ne!(view.revision, empty.revision);
}

#[test]
fn a_growing_result_keeps_its_framing_revision() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🎯️framing.json")).unwrap();
    let mut scene = default_remodeling_scene();
    scene.results.mesh = Default::default();
    let views: Vec<_> = law["clouds"].as_array().unwrap().iter().map(|cloud| {
        let points: Vec<f32> = cloud.as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect();
        scene.results.sparse = Some(SparseCloud { points: Float32Buffer::from_f32_slice(&points), colors: None });
        remodeling_view_data(&scene, Default::default())
    }).collect();
    assert_ne!(views[0].bounds, views[1].bounds);
    assert_eq!(views[0].revision, views[1].revision);
}

#[test]
fn recolouring_preserves_placed_sparse_positions() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🎨️placed-sparse.json")).unwrap();
    let floats = |key: &str| law[key].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect::<Vec<_>>();
    let points = floats("points");
    let colours = law["colours"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let mut scene = default_remodeling_scene();
    scene.placement.translation = [10.0, -5.0, 2.0];
    scene.placement.scale = 2.0;
    scene.results.sparse = Some(SparseCloud { points: Float32Buffer::from_f32_slice(&points), colors: None });
    let mut view = remodeling_view_data(&scene, Default::default());
    let original: serde_json::Value = serde_json::from_str(view.sparse_layer.as_deref().unwrap()).unwrap();
    remodeling_recolour_sparse(&mut view, &scene, &colours, 20_000);
    let recoloured: serde_json::Value = serde_json::from_str(view.sparse_layer.as_deref().unwrap()).unwrap();
    assert_eq!(recoloured["positionsB64"], original["positionsB64"]);
    let bytes = base64_codec::base64_standard_decode(recoloured["positionsB64"].as_str().unwrap().as_bytes()).unwrap();
    let actual: Vec<f32> = bytes.chunks_exact(4).map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap())).collect();
    assert_eq!(actual, floats("placed"));
    assert_eq!(base64_codec::base64_standard_decode(recoloured["colorsB64"].as_str().unwrap().as_bytes()).unwrap(), colours);
}
