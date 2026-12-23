//! 📦️ A finished 200 000-triangle textured mesh becomes bounded `append-content` ops that replay into the same mesh within the
//! quantisation of its packed leaves; the gltf crate reads the export of the stored mesh; an unstorable mesh is refused.
use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{committed_remodeling_asset_handle, default_remodeling_scene, resolve_remodeling_result_mesh};
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation;
use semio_framework_mesh_engine::MeshData;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn number(value: &serde_json::Value, key: &str) -> usize {
    value[key].as_u64().unwrap() as usize
}

fn textured_grid(columns: usize, rows: usize, edge: usize) -> MeshData {
    let mut mesh = MeshData::default();
    for row in 0..=rows {
        for column in 0..=columns {
            let (u, v) = (column as f32 / columns as f32, row as f32 / rows as f32);
            mesh.positions.extend([u, v, 0.0]);
            mesh.normals.extend([0.0, 0.0, 1.0]);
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
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend((edge as u32).to_be_bytes());
    png.extend((edge as u32).to_be_bytes());
    png.extend((0..edge * edge * 4).map(|at| (at % 251) as u8));
    mesh.paint_texture_base64 = Some(base64_codec::base64_standard_encode(png));
    mesh
}

/// 🧱️ `mesh` published through [`MeshEncoding`] into a fresh document and resolved again, with the leaf bytes it took.
fn published(mesh: &MeshData, tick_bytes: usize) -> (MeshData, usize, (u32, u32)) {
    let mut encoding = MeshEncoding::new(mesh.clone()).expect("the mesh is storable");
    while encoding.step().expect("texture decodes") {}
    let (bytes, size) = (encoding.content.bytes, encoding.texture_size);
    let mime = if encoding.texture_jpeg { "image/jpeg" } else { "image/png" };
    let (mesh_id, mesh_leaves, mesh_ops) = encoding.content.into_ops(None, 0, 0);
    let (texture_id, _, texture_ops) = encoding.texture_content.into_ops(Some(mime.into()), size.0, size.1);
    let mut scene = default_remodeling_scene();
    for op in mesh_ops.iter().chain(&texture_ops) {
        assert!(semio_framework_pack_json::to_json_string(op).len() < tick_bytes);
        scene = apply_remodeling_mutation(&scene, op).expect("append applies");
    }
    scene.assets.cold_insert("texture".into(), committed_remodeling_asset_handle("texture", &texture_id));
    scene.results.mesh = RemodelingMesh { mesh: remodeling_mesh_content_handle(&mesh_id, mesh_leaves), source: MeshSource::Reconstructed, texture_asset_id: Some("texture".into()), watertight: None };
    (resolve_remodeling_result_mesh(&scene).expect("published mesh resolves"), bytes, size)
}

fn furthest(left: &[f32], right: &[f32]) -> f32 {
    assert_eq!(left.len(), right.len());
    left.iter().zip(right).map(|(left, right)| (left - right).abs()).fold(0.0, f32::max)
}

#[test]
fn large_textured_mesh_publishes_in_bounded_ops_that_replay_within_the_quantisation() {
    let fixture = fixture();
    let tolerance = |key: &str| fixture[key].as_f64().unwrap() as f32;
    let mesh = textured_grid(number(&fixture, "columns"), number(&fixture, "rows"), number(&fixture, "textureEdge"));
    assert_eq!((mesh.positions.len() / 3, mesh.indices.len() / 3), (number(&fixture, "vertices"), number(&fixture, "triangles")));
    let (stored, bytes, size) = published(&mesh, number(&fixture, "tickBytes"));
    assert!(bytes < number(&fixture, "bytesPerVertexMaximum") * number(&fixture, "vertices"), "{bytes} mesh leaf bytes");
    assert_eq!(size, (1024, 1024));
    assert_eq!(stored.paint_texture_base64, mesh.paint_texture_base64);

    let glb = gltf::Gltf::from_slice(&semio_framework_mesh_engine::io::binary::mesh_to_glb(&stored).expect("export")).expect("an independent reader accepts the export");
    let blob = glb.blob.as_deref().unwrap();
    let primitive = glb.meshes().next().unwrap().primitives().next().unwrap();
    let reader = primitive.reader(|buffer| (buffer.index() == 0).then_some(blob));
    let positions: Vec<f32> = reader.read_positions().unwrap().flatten().collect();
    let normals: Vec<f32> = reader.read_normals().unwrap().flatten().collect();
    let uvs: Vec<f32> = reader.read_tex_coords(0).unwrap().into_f32().flat_map(|[u, v]| [u, 1.0 - v]).collect();
    assert!(furthest(&positions, &mesh.positions) <= tolerance("positionTolerance"));
    assert!(furthest(&normals, &mesh.normals) <= tolerance("normalTolerance"));
    assert!(furthest(&uvs, &mesh.uvs) <= tolerance("uvTolerance"));
    assert_eq!(reader.read_indices().unwrap().into_u32().collect::<Vec<_>>(), mesh.indices);
}

#[test]
fn packed_leaves_keep_tilted_normals_and_distant_coordinates_within_the_tolerance() {
    let fixture = fixture();
    let tolerance = |key: &str| fixture[key].as_f64().unwrap() as f32;
    let numbers = |key: &str| fixture["tilted"][key].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect::<Vec<_>>();
    let mut mesh = MeshData { positions: numbers("positions"), normals: numbers("normals"), indices: fixture["tilted"]["indices"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect(), ..Default::default() };
    mesh.uvs = numbers("uvs");
    mesh.paint_texture_base64 = Some(fixture["tilted"]["jpegBase64"].as_str().unwrap().into());
    let (stored, _, size) = published(&mesh, number(&fixture, "tickBytes"));
    assert_eq!(size, (16, 8));
    assert_eq!(stored.paint_texture_base64, mesh.paint_texture_base64);
    assert_eq!(stored.indices, mesh.indices);
    let extent = mesh.positions.iter().fold(0.0f32, |largest, value| largest.max(value.abs()));
    assert!(furthest(&stored.positions, &mesh.positions) <= extent * tolerance("positionTolerance"));
    assert!(furthest(&stored.normals, &mesh.normals) <= tolerance("normalTolerance"));
    assert_eq!(stored.uvs, mesh.uvs, "coordinates outside 0..1 stay unpacked");
    let glb = gltf::Gltf::from_slice(&semio_framework_mesh_engine::io::binary::mesh_to_glb(&stored).expect("export")).expect("an independent reader accepts the export");
    let gltf::image::Source::View { mime_type, view } = glb.images().next().expect("one image").source() else { panic!("embedded image") };
    assert_eq!(mime_type, "image/jpeg");
    assert_eq!(base64_codec::base64_standard_encode(&glb.blob.as_deref().unwrap()[view.offset()..view.offset() + view.length()]), mesh.paint_texture_base64.unwrap());
}

#[test]
fn a_mesh_beyond_the_document_envelope_is_refused() {
    let triangles = number(&fixture(), "unstorableTriangles");
    let mesh = MeshData { positions: vec![0.0; 9], indices: [0, 1, 2].repeat(triangles), ..MeshData::default() };
    assert!(MeshEncoding::new(mesh).is_none());
}
