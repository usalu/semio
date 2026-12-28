use crate::exchange::{export_file, import_file, import_objects, ImportLoss, EXPORT_ROWS, IMPORT_EXTENSIONS};
use crate::scene::{export_objects, objects_from_scene, snapshot_from_scene, triangles_of, Corner, ExportOptions, Face, Scene, SceneObject, Texture, UpAxis};
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyObject, LowpolySnapshot, LowpolyTransform};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/exchange.json")).unwrap()
}

fn read<T: serde::de::DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).unwrap()
}

/// 🧫️ The fixture's document: a painted box with a transform and a smooth tetrahedron.
fn document() -> LowpolySnapshot {
    let objects = fixture()["objects"].as_array().unwrap().iter().map(|spec| {
        let positions: Vec<[f32; 3]> = read(&spec["positions"]);
        let loops: Vec<Vec<u32>> = read(&spec["faces"]);
        let smooth = spec["smooth"].as_bool().unwrap();
        let faces = loops.iter().enumerate().map(|(index, ids)| Face {
            corners: ids.iter().enumerate().map(|(corner, &vertex)| Corner { vertex, uv: spec.get("color").map(|_| [(index as f32 + [0.0, 1.0, 1.0, 0.0][corner % 4]) / 8.0, [0.0, 0.0, 1.0, 1.0][corner % 4] / 8.0]), ..Corner::default() }).collect(),
            smooth,
        }).collect();
        let texture = spec.get("color").map(|color| Texture { width: 1, height: 1, pixels: read::<[u8; 4]>(color).to_vec() });
        SceneObject { name: spec["name"].as_str().unwrap().into(), transform: LowpolyTransform { position: read(&spec["position"]), rotation: read(&spec["rotation"]), scale: read(&spec["scale"]) }, positions, faces, texture }
    }).collect();
    snapshot_from_scene(Scene { objects }).expect("fixture document")
}

fn world(object: &LowpolyObject) -> (Vec<[f32; 3]>, usize) {
    let document = LowpolySnapshot { objects: vec![object.clone()], ..LowpolySnapshot::default() };
    let part = export_objects(&document, &ExportOptions { apply_transforms: true, ..ExportOptions::default() }).unwrap().remove(0);
    (part.positions, part.faces.len())
}

fn sorted(points: impl IntoIterator<Item = [f32; 3]>) -> Vec<[i64; 3]> {
    let mut out: Vec<[i64; 3]> = points.into_iter().map(|p| p.map(|v| (f64::from(v) * 1000.0).round() as i64)).collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn expected_world(index: usize) -> Vec<[f32; 3]> {
    read(&fixture()["objects"][index]["worldPositions"])
}

fn round_trip(format: &str, options: &ExportOptions) -> LowpolySnapshot {
    let file = export_file(&document(), format, options).unwrap_or_else(|error| panic!("{format}: {error}"));
    snapshot_from_scene(import_file(&file.name, &file.bytes).unwrap_or_else(|error| panic!("{format}: {error}"))).unwrap_or_else(|error| panic!("{format}: {error}"))
}

#[semio_framework_async_macros::async_test]
async fn txt_and_json_round_trip_the_snapshot() {
    let snapshot = document();
    let text = crate::export::serializers::artifacts::txt::v_utf_8::any::serialize_bytes(&snapshot).expect("txt export");
    assert_eq!(crate::import::deserializers::artifacts::txt::v_utf_8::any::deserialize_bytes(&text).expect("txt import"), snapshot);
    let json = crate::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&snapshot).expect("json export");
    assert_eq!(crate::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&json).expect("json import"), snapshot);
}

#[semio_framework_async_macros::async_test]
async fn standalone_document_import_refuses_a_mesh_reference_without_its_body() {
    let contract = fixture()["missingImportedMesh"].clone();
    let mut broken = document();
    let object = &mut broken.objects[contract["object"].as_u64().unwrap() as usize];
    assert!(object.mesh.is_some());
    object.mesh_state = None;
    let current = document();
    for extension in contract["formats"].as_array().unwrap().iter().filter_map(Value::as_str) {
        let bytes = match extension {
            "txt" => crate::export::serializers::artifacts::txt::v_utf_8::any::serialize_bytes(&broken).unwrap(),
            "json" => crate::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&broken).unwrap(),
            other => panic!("unexpected fixture format {other}"),
        };
        let error = crate::exchange::import_objects(&format!("incomplete.{extension}"), &bytes, &current.objects, "fixture").unwrap_err();
        assert_eq!(error.problem, LowpolyFaultKind::MediaUnreadable);
        assert!(error.detail.contains(contract["reason"].as_str().unwrap()));
    }
}

#[semio_framework_async_macros::async_test]
async fn every_model_format_carries_the_surface_back() {
    for format in ["obj", "glb", "ply", "ply-binary", "stl", "stl-binary", "dwg", "dxf"] {
        let back = round_trip(format, &ExportOptions::default());
        let positions = sorted(back.objects.iter().flat_map(|object| world(object).0));
        assert_eq!(positions, sorted(expected_world(0).into_iter().chain(expected_world(1))), "{format}");
        let faces: usize = back.objects.iter().map(|object| world(object).1).sum();
        assert_eq!(faces, if matches!(format, "obj" | "ply" | "ply-binary") { 10 } else { 16 }, "{format}");
    }
}

#[semio_framework_async_macros::async_test]
async fn obj_and_glb_keep_names_smoothing_and_paint() {
    let original = document();
    for format in ["obj", "glb"] {
        let back = round_trip(format, &ExportOptions::default());
        assert_eq!(back.objects.iter().map(|object| object.name.as_str()).collect::<Vec<_>>(), ["Crate", "Pyramid"], "{format}");
        assert_eq!(back.objects.iter().map(|object| object.smooth_shading).collect::<Vec<_>>(), [false, true], "{format}");
        assert_eq!(back.objects[0].paint_layers[0].pixels, original.objects[0].paint_layers[0].pixels, "{format}");
    }
    let glb = round_trip("glb", &ExportOptions::default());
    let transform = &glb.objects[0].transform;
    for (actual, expected) in [(transform.position, [3.0, 1.0, -2.0]), (transform.rotation, [0.0, 90.0, 0.0]), (transform.scale, [1.0, 2.0, 1.0])] {
        assert!(actual.iter().zip(expected).all(|(a, e)| (a - e).abs() < 0.05), "{actual:?} != {expected:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_gltf_crate_reads_the_exported_scene_with_its_texture() {
    let file = export_file(&document(), "glb", &ExportOptions::default()).unwrap();
    let (scene, buffers, images) = gltf::import_slice(&file.bytes).expect("independent GLB reader");
    assert_eq!(scene.nodes().filter_map(|node| node.name()).collect::<Vec<_>>(), ["Crate", "Pyramid"]);
    assert_eq!(scene.nodes().next().unwrap().transform().decomposed().0, [3.0, 1.0, -2.0]);
    let triangles: Vec<usize> = scene.meshes().map(|mesh| mesh.primitives().next().unwrap().reader(|b| Some(&buffers[b.index()])).read_indices().unwrap().into_u32().count() / 3).collect();
    assert_eq!(triangles, [12, 4]);
    let primitive = scene.meshes().next().unwrap().primitives().next().unwrap();
    assert!(primitive.material().pbr_metallic_roughness().base_color_texture().is_some());
    assert_eq!((images[0].width, images[0].height), (256, 256));
    assert_eq!(&images[0].pixels[..3], &[200, 40, 30]);
}

#[semio_framework_async_macros::async_test]
async fn tobj_reads_the_exported_obj_with_its_material() {
    let file = export_file(&document(), "obj", &ExportOptions::default()).unwrap();
    let archive = semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::decode_zip(&file.bytes).unwrap();
    let entry = |suffix: &str| archive.entries.iter().find(|entry| entry.name.ends_with(suffix)).unwrap().data.clone();
    let mtl = entry(".mtl");
    let (models, materials) = tobj::load_obj_buf(&mut std::io::Cursor::new(entry(".obj")), &tobj::LoadOptions::default(), |_| tobj::load_mtl_buf(&mut std::io::Cursor::new(mtl.clone()))).expect("independent OBJ reader");
    assert_eq!(models.iter().map(|model| model.name.as_str()).collect::<Vec<_>>(), ["Crate", "Pyramid"]);
    assert_eq!(models[0].mesh.face_arities, [4; 6]);
    assert!(!models[0].mesh.texcoords.is_empty() && !models[0].mesh.normals.is_empty());
    let materials = materials.expect("material library");
    assert!(materials.iter().any(|material| material.diffuse_texture.as_deref().is_some_and(|file| file.ends_with(".png"))));
}

#[semio_framework_async_macros::async_test]
async fn stl_io_reads_both_stl_exports() {
    for format in ["stl", "stl-binary"] {
        let file = export_file(&document(), format, &ExportOptions::default()).unwrap();
        let mesh = stl_io::read_stl(&mut std::io::Cursor::new(&file.bytes)).expect("independent STL reader");
        assert_eq!(mesh.faces.len(), 16, "{format}");
        assert_eq!(sorted(mesh.vertices.iter().map(|v| [v[0], v[1], v[2]])), sorted(expected_world(0).into_iter().chain(expected_world(1))), "{format}");
    }
}

#[semio_framework_async_macros::async_test]
async fn ply_rs_reads_both_ply_exports() {
    use ply_rs::ply::{DefaultElement, Property};
    for format in ["ply", "ply-binary"] {
        let file = export_file(&document(), format, &ExportOptions::default()).unwrap();
        assert!(file.name.ends_with(".zip"), "a painted box travels with its texture");
        let archive = semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::decode_zip(&file.bytes).unwrap();
        let data = &archive.entries.iter().find(|entry| entry.name.ends_with(".ply")).unwrap().data;
        let ply = ply_rs::parser::Parser::<DefaultElement>::new().read_ply(&mut std::io::Cursor::new(data)).expect("independent PLY reader");
        let coordinate = |element: &DefaultElement, key: &str| match element[key] {
            Property::Float(value) => value,
            ref other => panic!("{key}: {other:?}"),
        };
        assert_eq!(sorted(ply.payload["vertex"].iter().map(|v| ["x", "y", "z"].map(|key| coordinate(v, key)))), sorted(expected_world(0).into_iter().chain(expected_world(1))), "{format}");
        let corners: Vec<usize> = ply.payload["face"].iter().map(|face| match &face["vertex_indices"] {
            Property::ListInt(list) => list.len(),
            other => panic!("{other:?}"),
        }).collect();
        assert_eq!(corners, [4, 4, 4, 4, 4, 4, 3, 3, 3, 3], "{format} keeps n-gons");
    }
}

/// 🏅️ The committed files the Three.js loader test reads are exactly what the exporter writes; `LOWPOLY_GOLDEN=write` rewrites them after a deliberate change.
#[semio_framework_async_macros::async_test]
async fn the_committed_exports_are_current() {
    let mut plain = document();
    for object in &mut plain.objects {
        object.transform.rotation = [0.0; 3];
        object.paint_layers.iter_mut().for_each(|layer| layer.pixels.clear());
    }
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🧫️fixtures/exchange");
    for format in ["glb", "obj", "ply", "ply-binary", "stl", "stl-binary"] {
        let file = export_file(&plain, format, &ExportOptions::default()).unwrap();
        let (kind, extension) = (format.split('-').next().unwrap(), format.ends_with("-binary"));
        let path = folder.join(format!("scene{}.{kind}", if extension { "-binary" } else { "" }));
        if std::env::var("LOWPOLY_GOLDEN").as_deref() == Ok("write") {
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(&path, &file.bytes).unwrap();
        }
        assert_eq!(std::fs::read(&path).unwrap_or_default(), file.bytes, "{}", path.display());
    }
}

#[semio_framework_async_macros::async_test]
async fn export_options_choose_objects_scale_axis_and_topology() {
    let snapshot = document();
    let selected = export_objects(&snapshot, &ExportOptions { selection: Some(vec![snapshot.objects[1].id.clone()]), ..ExportOptions::default() }).unwrap();
    assert_eq!(selected.iter().map(|object| object.name.as_str()).collect::<Vec<_>>(), ["Pyramid"]);
    let placed = export_objects(&snapshot, &ExportOptions { scale: 2.0, up_axis: UpAxis::Z, apply_transforms: true, triangulate: true, ..ExportOptions::default() }).unwrap();
    let expected: Vec<[f32; 3]> = expected_world(0).into_iter().map(|p| [2.0 * p[0], -2.0 * p[2], 2.0 * p[1]]).collect();
    assert_eq!(sorted(placed[0].positions.clone()), sorted(expected.clone()));
    assert!(placed.iter().all(|object| object.faces.iter().all(|face| face.corners.len() == 3)));
    let kept = export_objects(&snapshot, &ExportOptions { scale: 2.0, up_axis: UpAxis::Z, ..ExportOptions::default() }).unwrap();
    let moved: Vec<[f32; 3]> = kept[0].positions.iter().map(|p| semio_s_artifact_lowpoly_lowpoly_inferences::apply_transform(&kept[0].transform, *p).map(|v| v as f32)).collect();
    assert_eq!(sorted(moved), sorted(expected));
}

#[semio_framework_async_macros::async_test]
async fn every_offered_format_exports_the_fixture() {
    for format in EXPORT_ROWS.iter().map(|row| row.id) {
        let file = export_file(&document(), format, &ExportOptions::default()).unwrap_or_else(|error| panic!("{format}: {error}"));
        assert!(!file.bytes.is_empty(), "{format}");
    }
    let error = export_file(&LowpolySnapshot::default(), "glb", &ExportOptions::default()).expect_err("empty scene");
    assert_eq!(error.problem, LowpolyFaultKind::MediaEmpty);
}

#[semio_framework_async_macros::async_test]
async fn formats_without_names_take_the_file_name() {
    let file = export_file(&document(), "stl", &ExportOptions::default()).unwrap();
    assert_eq!(snapshot_from_scene(import_file("garden-gnome.stl", &file.bytes).unwrap()).unwrap().objects[0].name, "garden-gnome");
    let added = objects_from_scene(import_file("Crate.stl", &file.bytes).unwrap(), &document().objects, "author-a").unwrap();
    assert_eq!(added[0].name, "Crate 2");
    assert!(document().objects.iter().all(|object| object.id != added[0].id));
}

#[semio_framework_async_macros::async_test]
async fn damaged_truncated_and_oversized_files_are_refused_with_their_cause() {
    let problem = |name: &str, bytes: &[u8]| import_file(name, bytes).and_then(snapshot_from_scene).expect_err(name).problem;
    for name in ["a.obj", "a.ply", "a.stl", "a.glb", "a.gltf", "a.zip", "a.dwg", "a.dxf"] {
        assert_eq!(problem(name, b""), LowpolyFaultKind::MediaUnreadable, "{name}");
        let garbage = problem(name, b"\x00\x01garbage garbage garbage");
        assert!(matches!(garbage, LowpolyFaultKind::MediaUnreadable | LowpolyFaultKind::MediaEmpty), "{name}: {garbage:?}");
    }
    assert_eq!(problem("a.step", b"x"), LowpolyFaultKind::MediaFormat);
    for format in ["glb", "ply-binary", "stl-binary", "stl"] {
        let file = export_file(&document(), format, &ExportOptions { selection: Some(vec![document().objects[1].id.clone()]), ..ExportOptions::default() }).unwrap();
        assert_eq!(problem(&file.name, &file.bytes[..file.bytes.len() / 2]), LowpolyFaultKind::MediaUnreadable, "{format}");
    }
    let mut huge = vec![0u8; 80];
    huge.extend(u32::MAX.to_le_bytes());
    assert_eq!(problem("huge.stl", &huge), LowpolyFaultKind::MediaUnreadable);
    let declared = "ply\nformat ascii 1.0\nelement vertex 4000000000\nproperty float x\nproperty float y\nproperty float z\nend_header\n0 0 0\n";
    assert_eq!(problem("huge.ply", declared.as_bytes()), LowpolyFaultKind::MediaUnreadable);
    let mut obj = String::from("v 0 0 0\nv 1 0 0\nv 0 1 0\n");
    obj.push_str(&"f 1 2 3\n".repeat(crate::scene::MAXIMUM_IMPORT_FACES + 1));
    assert_eq!(problem("large.obj", obj.as_bytes()), LowpolyFaultKind::MediaTooLarge);
}

#[semio_framework_async_macros::async_test]
async fn parts_beyond_the_object_ceiling_are_merged() {
    let obj: String = (0..70).map(|i| format!("o part{i}\nv {i} 0 0\nv {i} 1 0\nv {i} 0 1\nf -3 -2 -1\n")).collect();
    let back = snapshot_from_scene(import_file("many.obj", obj.as_bytes()).unwrap()).unwrap();
    assert_eq!(back.objects.len(), crate::scene::MAXIMUM_OBJECTS);
    assert_eq!(back.objects.iter().map(|object| world(object).1).sum::<usize>(), 70);
    let error = objects_from_scene(import_file("many.obj", obj.as_bytes()).unwrap(), &back.objects, "author-a").expect_err("full");
    assert_eq!(error.problem, LowpolyFaultKind::MediaFull);
}

#[semio_framework_async_macros::async_test]
async fn concave_faces_triangulate_inside_their_outline() {
    let positions = vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [1.0, 0.5, 0.0], [0.0, 2.0, 0.0]];
    let area: f32 = triangles_of(&positions, &Face::flat(0..5)).iter().map(|t| {
        let [a, b, c] = t.map(|i| positions[i]);
        ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() / 2.0
    }).sum();
    assert!((area - 2.5).abs() < 1e-5, "{area}");
}

fn soup(name: &str, positions: Vec<[f32; 3]>, faces: Vec<Vec<u32>>) -> LowpolySnapshot {
    snapshot_from_scene(Scene { objects: vec![SceneObject { name: name.into(), positions, faces: faces.into_iter().map(Face::flat).collect(), ..SceneObject::default() }] }).unwrap()
}

fn mesh_of(object: &LowpolyObject) -> semio_framework_3d::mesh::HalfedgeMesh {
    object.mesh_state.clone().expect("managed mesh").into_mesh().expect("managed mesh")
}

#[semio_framework_async_macros::async_test]
async fn managed_geometry_exports_current_state_independently_of_authored_source() {
    use semio_s_artifact_lowpoly_lowpoly_model::{managed_mesh::LowpolyMeshState, snapshot::managed_mesh_child_handle};
    use semio_framework_3d::mesh::HalfedgeMesh;
    let data: Value = serde_json::from_str(include_str!("../🧫️fixtures/managed-export.json")).expect("neutral fixture");
    let source_positions: Vec<[f32; 3]> = read(&data["sourcePositions"]);
    let positions: Vec<[f32; 3]> = read(&data["positions"]);
    let faces: Vec<Vec<u32>> = read(&data["faces"]);
    let source = HalfedgeMesh::from_faces(&source_positions, &faces).unwrap().to_json().unwrap();
    let state = LowpolyMeshState::from_mesh(HalfedgeMesh::from_faces(&positions, &faces).unwrap());
    let mut snapshot = document();
    snapshot.objects.truncate(1);
    snapshot.objects[0].mesh = Some(managed_mesh_child_handle(&snapshot.objects[0].id, &state));
    snapshot.objects[0].mesh_state = Some(state);
    snapshot.objects[0].transform = LowpolyTransform { position: read(&data["transform"]["position"]), rotation: read(&data["transform"]["rotation"]), scale: read(&data["transform"]["scale"]) };
    let applied = ExportOptions { apply_transforms: true, ..ExportOptions::default() };
    for (scale, output) in [(&data["transform"]["scale"], &data), (&data["reflected"]["scale"], &data["reflected"])] {
        snapshot.objects[0].transform.scale = read(scale);
        let expected: Vec<[f32; 3]> = read(&output["expectedPositions"]);
        let indices: Vec<u32> = read(&output["expectedIndices"]);
        let close = |a: &[f32; 3], b: &[f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4);
        for authored in [source.as_str(), "", "independent authored source"] {
            snapshot.objects[0].mesh_content = authored.into();
            let before = snapshot.clone();
            let placed = export_objects(&snapshot, &applied).expect("managed geometry").remove(0);
            assert!(placed.positions.len() == expected.len() && placed.positions.iter().zip(&expected).all(|(a, b)| close(a, b)));
            assert_eq!(placed.faces[0].corners.iter().map(|corner| corner.vertex).collect::<Vec<_>>(), indices);
            let file = export_file(&snapshot, "glb", &applied).expect("managed GLB");
            let (scene, buffers, _) = gltf::import_slice(&file.bytes).expect("independent GLB reader");
            let primitive = scene.meshes().next().unwrap().primitives().next().unwrap();
            let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
            let read_positions = reader.read_positions().unwrap().collect::<Vec<_>>();
            let corners = reader.read_indices().unwrap().into_u32().map(|i| read_positions[i as usize]).collect::<Vec<_>>();
            assert!(corners.iter().zip(&indices).all(|(a, &i)| close(a, &expected[i as usize])));
            assert_eq!(snapshot, before, "export preserves paint, literal source and managed owners");
        }
    }
    snapshot.objects[0].transform.scale = read(&data["tinyReflectedScale"]);
    assert_eq!(export_objects(&snapshot, &applied).unwrap()[0].faces[0].corners.iter().map(|c| c.vertex).collect::<Vec<_>>(), [2, 1, 0], "tiny binary32 scales retain reflection sign");
    let empty = LowpolyMeshState::empty();
    snapshot.objects[0].mesh = Some(managed_mesh_child_handle(&snapshot.objects[0].id, &empty));
    snapshot.objects[0].mesh_state = Some(empty);
    snapshot.objects[0].mesh_content = source;
    let parts = export_objects(&snapshot, &applied).expect("present empty managed mesh");
    assert!(parts.iter().all(|part| part.positions.is_empty() && part.faces.is_empty()));
}

#[semio_framework_async_macros::async_test]
async fn gltf_import_preserves_selected_scene_hierarchy_and_mesh_instances() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::{schema::snapshot::{GltfNode, GltfScene}, io::export::encode_glb};
    let data: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/gltf-scene.json")).unwrap();
    let positions: Vec<[f32; 3]> = serde_json::from_value(data["positions"].clone()).unwrap();
    let faces: Vec<Vec<u32>> = serde_json::from_value(data["faces"].clone()).unwrap();
    let source = soup("Triangle", positions, faces);
    let mut glb = crate::export::serializers::artifacts::gltf::v2_0::any::serialize(&source).unwrap();
    glb.document.nodes = vec![
        GltfNode { children: vec![1, 2, 3], translation: Some(serde_json::from_value(data["rootTranslation"].clone()).unwrap()), ..Default::default() },
        GltfNode { mesh: Some(0), name: Some("TRS".into()), translation: Some(serde_json::from_value(data["childTranslation"].clone()).unwrap()), rotation: Some(serde_json::from_value(data["childRotation"].clone()).unwrap()), scale: Some(serde_json::from_value(data["childScale"].clone()).unwrap()), ..Default::default() },
        GltfNode { mesh: Some(0), name: Some("Matrix".into()), matrix: Some(serde_json::from_value(data["matrix"].clone()).unwrap()), ..Default::default() },
        GltfNode { mesh: Some(0), name: Some("Reflected".into()), scale: Some(serde_json::from_value(data["reflectedScale"].clone()).unwrap()), ..Default::default() },
        GltfNode { mesh: Some(0), translation: Some([1000.0; 3]), ..Default::default() },
    ];
    glb.document.scenes[0].nodes = vec![0];
    let mut other_scene: GltfScene = glb.document.scenes[0].clone();
    other_scene.nodes = vec![4];
    glb.document.scenes.push(other_scene);
    let bytes = encode_glb(&glb).unwrap();
    let (oracle, buffers, _) = gltf::import_slice(&bytes).expect("independent valid GLB");
    let recovered = crate::import::deserializers::artifacts::gltf::v2_0::any::deserialize_bytes(&bytes).unwrap();
    let expected: Vec<Vec<[f32; 3]>> = serde_json::from_value(data["expectedPositions"].clone()).unwrap();
    assert_eq!(recovered.objects.iter().map(|object| object.name.as_str()).collect::<Vec<_>>(), vec!["TRS", "Matrix", "Reflected"]);
    let expected_faces: Vec<Vec<u32>> = serde_json::from_value(data["expectedFaces"].clone()).unwrap();
    let root = oracle.default_scene().unwrap().nodes().next().unwrap();
    for (index, node) in root.children().enumerate() {
        let primitive = node.mesh().unwrap().primitives().next().unwrap();
        let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
        let transform = |point: [f32; 3], matrix: [[f32; 4]; 4]| -> [f32; 3] {
            std::array::from_fn(|row| matrix[0][row] * point[0] + matrix[1][row] * point[1] + matrix[2][row] * point[2] + matrix[3][row])
        };
        let oracle_positions: Vec<_> = reader.read_positions().unwrap().map(|point| transform(transform(point, node.transform().matrix()), root.transform().matrix())).collect();
        let document = LowpolySnapshot { objects: vec![recovered.objects[index].clone()], ..LowpolySnapshot::default() };
        let placed = export_objects(&document, &ExportOptions { apply_transforms: true, ..ExportOptions::default() }).unwrap().remove(0);
        let mut oracle_face: Vec<u32> = reader.read_indices().unwrap().into_u32().collect();
        if node.transform().decomposed().2.into_iter().chain(root.transform().decomposed().2).product::<f32>() < 0.0 { oracle_face.reverse(); }
        assert_eq!(oracle_face, expected_faces[index]);
        assert_eq!(placed.faces[0].corners.iter().map(|corner| corner.vertex).collect::<Vec<_>>(), expected_faces[index]);
        for (vertex, point) in expected[index].iter().enumerate() {
            let actual = placed.positions[vertex];
            assert!(actual.iter().zip(point).all(|(actual, expected)| (actual - expected).abs() < 1e-4), "{actual:?} != {point:?}");
            assert!(oracle_positions[vertex].iter().zip(point).all(|(actual, expected)| (actual - expected).abs() < 1e-5));
        }
    }
    for mode in data["unsupportedModes"].as_array().unwrap() {
        glb.document.meshes[0].primitives[0].mode = mode.as_u64();
        let error = crate::import::deserializers::artifacts::gltf::v2_0::any::deserialize(&glb).expect_err("unsupported topology");
        assert!(error.to_string().contains("primitive mode"), "{error}");
    }
    glb.document.meshes[0].primitives[0].mode = Some(4);
    glb.document.nodes[1].children = vec![0];
    assert!(crate::import::deserializers::artifacts::gltf::v2_0::any::deserialize(&glb).is_err(), "cycles are refused");
    glb.document.scene = None;
    glb.document.scenes.clear();
    glb.document.nodes.truncate(2);
    glb.document.nodes[0].children = vec![1];
    let error = crate::import::deserializers::artifacts::gltf::v2_0::any::deserialize(&glb).expect_err("scene-less cycle");
    assert!(error.to_string().contains("no polygon faces") || error.to_string().contains("cycle"), "{error}");
}


#[semio_framework_async_macros::async_test]
async fn gltf_import_admits_complete_node_forests_before_scene_extraction() {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::{schema::snapshot::GltfNode, io::export::encode_glb};
    let data: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/gltf-forest.json")).unwrap();
    let positions: Vec<[f32; 3]> = serde_json::from_value(data["positions"].clone()).unwrap();
    let faces: Vec<Vec<u32>> = serde_json::from_value(data["faces"].clone()).unwrap();
    let geometry = soup("Triangle Library", positions, faces);
    let source = crate::export::serializers::artifacts::gltf::v2_0::any::serialize(&geometry).unwrap();
    for case in data["cases"].as_array().unwrap() {
        let mut snapshot = source.clone();
        let mesh_count = case["meshCount"].as_u64().or_else(|| data["meshCount"].as_u64()).unwrap() as usize;
        snapshot.document.meshes = (0..mesh_count).map(|_| source.document.meshes[0].clone()).collect();
        snapshot.document.nodes = case["nodes"].as_array().unwrap().iter().map(|node| GltfNode {
            mesh: node["mesh"].as_u64().map(|index| index as usize),
            translation: node.get("translation").map(|translation| serde_json::from_value(translation.clone()).unwrap()),
            children: node.get("children").map(|children| serde_json::from_value(children.clone()).unwrap()).unwrap_or_default(),
            ..Default::default()
        }).collect();
        snapshot.document.scenes = case["scenes"].as_array().unwrap().iter().map(|roots| {
            let mut scene = source.document.scenes[0].clone();
            scene.nodes = serde_json::from_value(roots.clone()).unwrap();
            scene
        }).collect();
        snapshot.document.scene = case["scene"].as_u64().map(|index| index as usize);
        let imported = crate::import::deserializers::artifacts::gltf::v2_0::any::deserialize(&snapshot);
        if case["valid"].as_bool().unwrap() {
            let imported = imported.unwrap_or_else(|error| panic!("{}: {error}", case["id"]));
            assert_eq!(imported.objects.len(), case["objects"].as_u64().unwrap() as usize, "{}", case["id"]);
            let (oracle, buffers, _) = gltf::import_slice(&encode_glb(&snapshot).unwrap()).expect("independent valid node forest or entity library");
            assert_eq!(oracle.meshes().count(), mesh_count);
            let primitive = oracle.meshes().next().unwrap().primitives().next().unwrap();
            let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
            let expected = reader.read_positions().unwrap().collect::<Vec<_>>();
            let object_positions: Option<Vec<Vec<[f32; 3]>>> = case.get("expectedObjectPositions").map(|value| serde_json::from_value(value.clone()).unwrap());
            for (index, object) in imported.objects.iter().enumerate() {
                let mesh = mesh_of(object);
                let expected = object_positions.as_ref().map_or(&expected, |positions| &positions[index]);
                assert_eq!(mesh.vertex_count(), expected.len());
                for (vertex, expected) in expected.iter().enumerate() {
                    assert_eq!(mesh.vertex_position(semio_framework_3d::mesh::VertexId(vertex as u32)).unwrap().0, *expected);
                }
            }
            if let Some(positions) = &object_positions {
                let matrix = oracle.nodes().next().unwrap().transform().matrix();
                let transformed: Vec<[f32; 3]> = expected.iter().map(|point| std::array::from_fn(|row| matrix[0][row]*point[0] + matrix[1][row]*point[1] + matrix[2][row]*point[2] + matrix[3][row])).collect();
                assert_eq!(transformed, positions[0]);
                assert_eq!(expected, positions[1]);
            }
            assert_eq!(oracle.nodes().count(), snapshot.document.nodes.len());
            for (node, authored) in oracle.nodes().zip(&snapshot.document.nodes) {
                assert_eq!(node.children().map(|child| child.index()).collect::<Vec<_>>(), authored.children);
                assert_eq!(node.mesh().map(|mesh| mesh.index()), authored.mesh);
            }
        } else {
            let error = imported.expect_err(case["id"].as_str().unwrap());
            assert!(error.to_string().contains(case["error"].as_str().unwrap()), "{}: {error}", case["id"]);
            if case["externalReject"].as_bool().unwrap_or(false) {
                assert!(gltf::import_slice(&encode_glb(&snapshot).unwrap()).is_err(), "independent invalid index: {}", case["id"]);
            }
        }
    }
}

fn formats() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/formats.json")).unwrap()
}

#[semio_framework_async_macros::async_test]
async fn the_offered_formats_are_exactly_the_advertised_kinds() {
    let mut exported: Vec<&str> = EXPORT_ROWS.iter().map(|row| row.kind).collect();
    exported.sort_unstable();
    exported.dedup();
    assert_eq!(exported, crate::export_stdio_kinds());
    let mut imported: Vec<String> = IMPORT_EXTENSIONS.iter().filter(|extension| **extension != ".zip").map(|extension| format!("stdio.{}", if *extension == ".glb" { "gltf" } else { &extension[1..] })).collect();
    imported.sort_unstable();
    imported.dedup();
    assert_eq!(imported, crate::import_stdio_kinds());
}

#[semio_framework_async_macros::async_test]
async fn every_export_names_what_its_format_does_not_hold() {
    let expected = formats();
    for row in &EXPORT_ROWS {
        let file = export_file(&document(), row.id, &ExportOptions::default()).unwrap();
        let losses: Vec<&str> = file.losses.iter().map(|loss| loss.id()).collect();
        assert_eq!(losses, read::<Vec<String>>(&expected["exportLosses"][row.id]), "{}", row.id);
    }
    let turned = export_file(&document(), "json", &ExportOptions { triangulate: true, ..ExportOptions::default() }).unwrap();
    assert_eq!(turned.losses.iter().map(|loss| loss.id()).collect::<Vec<_>>(), ["options"]);
}

#[semio_framework_async_macros::async_test]
async fn json_and_txt_files_add_whole_objects_with_free_ids_and_names() {
    let original = document();
    for format in ["json", "txt"] {
        let file = export_file(&original, format, &ExportOptions::default()).unwrap();
        let added = import_objects(&file.name, &file.bytes, &original.objects, "author-a").unwrap_or_else(|error| panic!("{format}: {error}"));
        assert!(added.losses.is_empty(), "{format}");
        assert_eq!(added.objects.iter().map(|object| object.name.as_str()).collect::<Vec<_>>(), ["Crate 2", "Pyramid 2"], "{format}");
        assert_eq!(added.objects[0].paint_layers, original.objects[0].paint_layers, "{format}");
        assert_eq!(added.objects[0].mesh_state, original.objects[0].mesh_state, "{format}");
        let alone = import_objects(&file.name, &file.bytes, &[], "author-a").unwrap().objects;
        assert_eq!(alone.iter().map(|object| (&object.name, &object.transform, &object.mesh_state, &object.paint_layers)).collect::<Vec<_>>(), original.objects.iter().map(|object| (&object.name, &object.transform, &object.mesh_state, &object.paint_layers)).collect::<Vec<_>>(), "{format}");
    }
}

#[semio_framework_async_macros::async_test]
async fn serde_json_reads_and_edits_the_exported_document() {
    let file = export_file(&document(), "json", &ExportOptions::default()).unwrap();
    let mut value: Value = serde_json::from_slice(&file.bytes).expect("independent JSON reader");
    assert_eq!(value["objects"].as_array().unwrap().iter().map(|object| object["name"].as_str().unwrap()).collect::<Vec<_>>(), ["Crate", "Pyramid"]);
    value["objects"][1]["name"] = "Spire".into();
    let back = import_objects("edited.json", &serde_json::to_vec(&value).unwrap(), &[], "author-a").unwrap();
    assert_eq!(back.objects[1].name, "Spire");
    assert_eq!(import_objects("other.json", b"[1, 2]", &[], "author-a").expect_err("not a lowpoly document").problem, LowpolyFaultKind::MediaUnreadable);
}

/// 🔮️ The same hand-written files through our readers and the third-party ones give the same corners.
#[semio_framework_async_macros::async_test]
async fn third_party_readers_agree_on_the_imported_triangle() {
    let data = formats();
    let triangle = &data["triangle"];
    let expected = sorted(read::<Vec<[f32; 3]>>(&triangle["positions"]));
    let text = |key: &str| triangle[key].as_str().unwrap().as_bytes();
    for key in ["obj", "ply", "stl"] {
        let scene = import_file(&format!("triangle.{key}"), text(key)).unwrap();
        assert_eq!(sorted(scene.objects[0].positions.clone()), expected, "{key}");
    }
    let (models, _) = tobj::load_obj_buf(&mut std::io::Cursor::new(text("obj")), &tobj::LoadOptions::default(), |_| Ok(Default::default())).unwrap();
    assert_eq!(sorted(models[0].mesh.positions.chunks(3).map(|p| [p[0], p[1], p[2]])), expected);
    let ply = ply_rs::parser::Parser::<ply_rs::ply::DefaultElement>::new().read_ply(&mut std::io::Cursor::new(text("ply"))).unwrap();
    assert_eq!(ply.payload["vertex"].len(), 3);
    let stl = stl_io::read_stl(&mut std::io::Cursor::new(text("stl"))).unwrap();
    assert_eq!(sorted(stl.vertices.iter().map(|v| [v[0], v[1], v[2]])), expected);
    let skipped = import_objects("triangle.obj", text("obj"), &[], "author-a").unwrap().losses;
    assert_eq!(skipped, [ImportLoss::Skipped { kinds: "l".into(), count: 1 }]);
}

#[semio_framework_async_macros::async_test]
async fn the_dxf_crate_reads_our_export_and_writes_an_import_with_a_counted_line() {
    let file = export_file(&document(), "dxf", &ExportOptions::default()).unwrap();
    let drawing = dxf::Drawing::load(&mut file.bytes.as_slice()).expect("independent DXF reader");
    let layers: Vec<&str> = drawing.entities().filter(|entity| matches!(entity.specific, dxf::entities::EntityType::Face3D(_))).map(|entity| entity.common.layer.as_str()).collect();
    assert_eq!((layers.iter().filter(|layer| **layer == "Crate").count(), layers.iter().filter(|layer| **layer == "Pyramid").count()), (12, 4));
    let mut drawing = dxf::Drawing::new();
    drawing.header.version = dxf::enums::AcadVersion::R12;
    let point = dxf::Point::new;
    let mut face = dxf::entities::Entity::new(dxf::entities::EntityType::Face3D(dxf::entities::Face3D::new(point(0.0, 0.0, 0.0), point(1.0, 0.0, 0.0), point(1.0, 1.0, 0.0), point(0.0, 1.0, 2.0))));
    face.common.layer = "roof".into();
    drawing.add_entity(face);
    drawing.add_entity(dxf::entities::Entity::new(dxf::entities::EntityType::Line(dxf::entities::Line::new(point(0.0, 0.0, 0.0), point(1.0, 0.0, 0.0)))));
    let mut bytes = Vec::new();
    drawing.save(&mut bytes).unwrap();
    let imported = import_objects("house.dxf", &bytes, &[], "author-a").unwrap();
    assert_eq!(imported.objects.iter().map(|object| object.name.as_str()).collect::<Vec<_>>(), ["roof"]);
    assert_eq!(imported.losses, [ImportLoss::Skipped { kinds: "LINE".into(), count: 1 }]);
}

#[semio_framework_async_macros::async_test]
async fn the_las_and_png_crates_read_the_point_and_picture_exports() {
    let file = export_file(&document(), "las", &ExportOptions::default()).unwrap();
    let mut reader = las::Reader::new(std::io::Cursor::new(file.bytes)).expect("independent LAS reader");
    assert_eq!(reader.read_all().expect("LAS points").len(), 12);
    let file = export_file(&document(), "png", &ExportOptions::default()).unwrap();
    let reader = png::Decoder::new(std::io::Cursor::new(file.bytes)).read_info().expect("independent PNG reader");
    assert!(reader.info().width > 0 && reader.info().height > 0);
}

/// 🪪️ Two authors importing the same file at once never mint the same id; one author replaying the import mints the same ones.
#[semio_framework_async_macros::async_test]
async fn imports_mint_ids_from_the_authoring_seed() {
    for format in ["obj", "json"] {
        let file = export_file(&document(), format, &ExportOptions::default()).unwrap();
        let ids = |seed: &str| import_objects(&file.name, &file.bytes, &[], seed).unwrap().objects.iter().map(|object| object.id.clone()).collect::<Vec<_>>();
        let (first, second) = (ids("author-a"), ids("author-b"));
        assert_eq!(first, ids("author-a"), "{format}");
        assert!(first.iter().all(|id| !second.contains(id) && !id.ends_with("-1")), "{format}: {first:?} {second:?}");
        assert_eq!(first.iter().collect::<std::collections::HashSet<_>>().len(), first.len(), "{format}");
        assert_eq!(import_objects(&file.name, &file.bytes, &[], "").expect_err("no seed").problem, LowpolyFaultKind::Internal, "{format}");
    }
}
