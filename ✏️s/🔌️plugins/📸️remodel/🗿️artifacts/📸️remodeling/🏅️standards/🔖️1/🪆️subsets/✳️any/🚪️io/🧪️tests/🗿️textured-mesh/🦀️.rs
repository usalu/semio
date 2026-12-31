//! 🧩️ Primitive material and texture conversion laws.
use super::{mesh_data_to_semio_mesh, semio_mesh_to_mesh_data, SemioMaterial, SemioMeshSnapshot, SemioRgba, SemioTexture};
use semio_plugin::mesh_io::{GlbExporter, MeshExporter};
use semio_plugin::MeshData;

fn number(value: &serde_json::Value, key: &str) -> usize {
    value[key].as_u64().unwrap() as usize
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
