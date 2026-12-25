//! 🗿️ A generated 200 000-triangle textured surface survives storage, view preparation and GLB export; `gltf` and `png` are the independent readers.
use super::{mesh_data_to_semio_mesh, semio_mesh_to_mesh_data, SemioMaterial, SemioMeshSnapshot, SemioRgba, SemioTexture, remodeling_mesh_preview, remodeling_view_data, REMODELING_VIEW_TRIANGLES_MAX, REMODELING_VIEW_TEXTURE_EDGE_MAX, scene_mesh_data, seed_remodeling_mesh};
use semio_plugin::mesh_io::{GlbExporter, MeshExporter};
use semio_plugin::MeshData;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;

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
fn every_primitive_of_every_mesh_is_imported_with_its_own_colour() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧩️primitives.json")).unwrap();
    let edge = number(&law, "textureEdge");
    let primitives = law["primitives"].as_array().unwrap();
    let mut semio = SemioMeshSnapshot { schema: "stdio.semio.mesh".into(), ..Default::default() };
    for (at, entry) in primitives.iter().enumerate() {
        let mut quad = MeshData { indices: vec![0, 1, 2, 0, 2, 3], uvs: vec![0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0], ..MeshData::default() };
        let x = entry["x"].as_f64().unwrap() as f32;
        quad.positions = vec![x, 0.0, 0.0, x + 1.0, 0.0, 0.0, x + 1.0, 1.0, 0.0, x, 1.0, 0.0];
        let mut part = mesh_data_to_semio_mesh(&quad);
        let tint: [f32; 3] = std::array::from_fn(|channel| entry["baseColor"][channel].as_f64().unwrap() as f32);
        let texture = entry["texture"].as_array().map(|rgba| {
            let pixel: Vec<u8> = rgba.iter().map(|value| value.as_u64().unwrap() as u8).collect();
            let mut bytes = Vec::new();
            let mut encoder = png::Encoder::new(&mut bytes, edge as u32, edge as u32);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.write_header().unwrap().write_image_data(&pixel.repeat(edge * edge)).unwrap();
            bytes
        });
        part.meshes[0].primitives[0].material_id = Some(format!("material-{at}"));
        semio.materials.push(SemioMaterial { id: format!("material-{at}"), base_color: SemioRgba { r: tint[0], g: tint[1], b: tint[2], a: 1.0 }, base_color_texture: texture.as_ref().map(|_| format!("texture-{at}")), ..SemioMaterial::default() });
        if let Some(bytes) = texture {
            semio.textures.push(SemioTexture { id: format!("texture-{at}"), mime: "image/png".into(), bytes });
        }
        semio.meshes.append(&mut part.meshes);
    }
    let mesh = semio_mesh_to_mesh_data(&semio).expect("merge");
    assert_eq!((mesh.positions.len() / 3, mesh.indices.len() / 3), (primitives.len() * 4, primitives.len() * 2));
    let glb = GlbExporter.export(&mesh).expect("glb");
    let document = gltf::Gltf::from_slice(&glb).expect("the independent reader accepts the export");
    let blob = document.blob.as_deref().unwrap();
    let primitive = document.meshes().next().unwrap().primitives().next().unwrap();
    let reader = primitive.reader(|buffer| (buffer.index() == 0).then_some(blob));
    assert_eq!(reader.read_indices().unwrap().into_u32().count(), primitives.len() * 6);
    let uvs: Vec<[f32; 2]> = reader.read_tex_coords(0).unwrap().into_f32().collect();
    let base = primitive.material().pbr_metallic_roughness().base_color_texture().unwrap().texture();
    let gltf::image::Source::View { view, .. } = base.source().source() else { panic!("the image is embedded") };
    let mut decoder = png::Decoder::new(std::io::Cursor::new(&blob[view.offset()..view.offset() + view.length()])).read_info().unwrap();
    let mut pixels = vec![0; decoder.output_buffer_size()];
    let image = decoder.next_frame(&mut pixels).unwrap();
    let channels = image.color_type.samples();
    for (at, entry) in primitives.iter().enumerate() {
        for corner in at * 4..at * 4 + 4 {
            let (x, y) = ((uvs[corner][0] * image.width as f32) as usize, (uvs[corner][1] * image.height as f32) as usize);
            let texel = &pixels[(y * image.width as usize + x) * channels..][..3];
            let expected: [u8; 3] = std::array::from_fn(|channel| entry["texture"][channel].as_u64().unwrap_or_else(|| entry["baseColor"][channel].as_u64().unwrap() * 255) as u8);
            assert_eq!(texel, expected, "primitive {at} shows its own texture or material colour");
        }
    }
}

#[test]
fn a_jpeg_textured_primitive_is_imported_and_exported_as_png() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🖼️jpeg-texture.json")).unwrap();
    let jpeg = base64_codec::base64_standard_decode(law["jpegBase64"].as_str().unwrap().as_bytes()).unwrap();
    let quad = MeshData { indices: vec![0, 1, 2, 0, 2, 3], positions: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0], uvs: vec![0.25, 0.25, 0.75, 0.25, 0.75, 0.75, 0.25, 0.75], ..MeshData::default() };
    let mut semio = mesh_data_to_semio_mesh(&quad);
    semio.meshes[0].primitives[0].material_id = Some("material".into());
    semio.materials.push(SemioMaterial { id: "material".into(), base_color: SemioRgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, base_color_texture: Some("texture".into()), ..SemioMaterial::default() });
    semio.textures.push(SemioTexture { id: "texture".into(), mime: "image/jpeg".into(), bytes: jpeg });
    let glb = GlbExporter.export(&semio_mesh_to_mesh_data(&semio).expect("a JPEG texture is read")).expect("glb");
    let document = gltf::Gltf::from_slice(&glb).expect("the independent reader accepts the export");
    let blob = document.blob.as_deref().unwrap();
    let primitive = document.meshes().next().unwrap().primitives().next().unwrap();
    let reader = primitive.reader(|buffer| (buffer.index() == 0).then_some(blob));
    let uvs: Vec<[f32; 2]> = reader.read_tex_coords(0).unwrap().into_f32().collect();
    let base = primitive.material().pbr_metallic_roughness().base_color_texture().unwrap().texture();
    let gltf::image::Source::View { view, mime_type } = base.source().source() else { panic!("the image is embedded") };
    assert_eq!(mime_type, "image/png");
    let mut decoder = png::Decoder::new(std::io::Cursor::new(&blob[view.offset()..view.offset() + view.length()])).read_info().unwrap();
    let mut pixels = vec![0; decoder.output_buffer_size()];
    let image = decoder.next_frame(&mut pixels).unwrap();
    let channels = image.color_type.samples();
    assert_eq!(uvs.len(), 4);
    for (corner, quadrant) in [0usize, 1, 3, 2].into_iter().enumerate() {
        let (x, y) = ((uvs[corner][0] * image.width as f32) as usize, (uvs[corner][1] * image.height as f32) as usize);
        let texel = &pixels[(y * image.width as usize + x) * channels..][..3];
        for channel in 0..3 {
            let expected = law["quadrants"][quadrant][channel].as_u64().unwrap() as i64;
            assert!((i64::from(texel[channel]) - expected).abs() <= law["tolerance"].as_i64().unwrap(), "corner {corner}: {texel:?}");
        }
    }
}
