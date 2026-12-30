//! 🧊️ The block's mesh files, read by independent decoders, and a glTF file back into one more representation.

use semio_s_artifact_block_3d_io_read::deserializers::artifacts::{gltf::v2_0::any as read_gltf, json::v_rfc8259::any::from_json_text, zip::v2_0::any::from_zip_bytes};
use semio_s_artifact_block_3d_io_write::serializers::artifacts::{gltf::v2_0::any as gltf_leaf, json::v_rfc8259::any::json_text, obj::v3_0::any as obj_leaf, ply::v1_0::any as ply_leaf, png::v1_2::any as png_leaf, stl::v_ascii::any as stl_leaf, zip::v2_0::any::archive_of};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_plugin_block::BlockRepresentation;
use std::io::Cursor;

const CASE: &str = include_str!("../🧫️fixtures/🧊️mesh-files/🔣️.json");

fn case() -> serde_json::Value {
    serde_json::from_str(CASE).unwrap()
}

fn representation(key: &str) -> BlockRepresentation {
    let row = &case()[key];
    let text = |field: &str| row[field].as_str().unwrap().to_string();
    BlockRepresentation { id: text("id"), name: text("name"), mesh_url: Some(text("meshUrl")), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() }
}

fn block() -> Block3dSnapshot {
    let mut snapshot = Block3dSnapshot::default();
    snapshot.representations = vec![representation("representation"), representation("further")];
    snapshot
}

fn assert_cloud(actual: &[[f64; 3]], frame: &str) {
    for wanted in case()[frame].as_array().unwrap() {
        let point: [f64; 3] = std::array::from_fn(|i| wanted[i].as_f64().unwrap());
        assert!(actual.iter().any(|a| a.iter().zip(point).all(|(x, y)| (x - y).abs() < 1e-4)), "{point:?} missing from {actual:?}");
    }
}

#[test]
fn glb_and_gltf_hold_the_first_representation_for_an_independent_reader() {
    for file in [gltf_leaf::serialize_bytes(&block()).unwrap(), gltf_leaf::serialize_document(&block()).unwrap()] {
        let (document, buffers, _) = gltf::import_slice(&file.bytes).unwrap();
        let nodes: Vec<_> = document.default_scene().unwrap().nodes().collect();
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].name(), Some("triangle"));
        let primitive = nodes[0].mesh().unwrap().primitives().next().unwrap();
        let points: Vec<[f64; 3]> = primitive.reader(|b| Some(&buffers[b.index()])).read_positions().unwrap().map(|p| p.map(f64::from)).collect();
        assert_cloud(&points, "yUp");
    }
}

#[test]
fn obj_stl_and_ply_hold_its_surfaces_for_independent_readers() {
    let bytes = obj_leaf::serialize_bytes(&block()).unwrap().bytes;
    let (models, _) = tobj::load_obj_buf(&mut Cursor::new(&bytes), &tobj::LoadOptions::default(), |_| Ok(Default::default())).unwrap();
    assert_cloud(&models.iter().flat_map(|model| model.mesh.positions.chunks(3).map(|p| [p[0].into(), p[1].into(), p[2].into()])).collect::<Vec<_>>(), "yUp");
    let mesh = stl_io::read_stl(&mut Cursor::new(stl_leaf::serialize_bytes(&block()).unwrap().bytes)).unwrap();
    assert_eq!(mesh.faces.len() as u64, case()["triangles"].as_u64().unwrap());
    assert_cloud(&mesh.vertices.iter().map(|v| [v[0].into(), v[1].into(), v[2].into()]).collect::<Vec<_>>(), "zUp");
    let ply = ply_rs::parser::Parser::<ply_rs::ply::DefaultElement>::new().read_ply(&mut Cursor::new(ply_leaf::serialize_bytes(&block()).unwrap().bytes)).unwrap();
    let number = |property: &ply_rs::ply::Property| match property {
        ply_rs::ply::Property::Float(v) => f64::from(*v),
        ply_rs::ply::Property::Double(v) => *v,
        other => panic!("{other:?}"),
    };
    assert_cloud(&ply.payload["vertex"].iter().map(|v| [number(&v["x"]), number(&v["y"]), number(&v["z"])]).collect::<Vec<_>>(), "zUp");
}

#[test]
fn png_is_an_image_an_independent_decoder_reads() {
    let bytes = png_leaf::serialize_bytes(&block()).unwrap().bytes;
    let reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
    assert!(reader.info().width > 0 && reader.info().height > 0);
}

#[test]
fn a_gltf_file_becomes_one_more_representation() {
    let file = gltf_leaf::serialize_bytes(&block()).unwrap().bytes;
    let added = read_gltf::deserialize_bytes("spare part.glb", &file, &["representation-1"]).unwrap();
    assert_eq!((added.id.as_str(), added.name.as_str()), ("representation-2", "spare part"));
    let mut snapshot = Block3dSnapshot::default();
    snapshot.representations = vec![added];
    let again = stl_leaf::serialize_bytes(&snapshot).unwrap();
    assert!(again.losses.is_empty(), "{:?}", again.losses);
    assert_eq!(stl_io::read_stl(&mut Cursor::new(again.bytes)).unwrap().faces.len(), 1);
}

#[test]
fn json_and_zip_keep_the_whole_block() {
    let snapshot = block();
    assert_eq!(from_json_text(&json_text(&snapshot)).unwrap(), snapshot);
    let bytes = semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_zip(&archive_of(&snapshot)).unwrap();
    assert_eq!(from_zip_bytes(&bytes).unwrap(), snapshot);
}

#[semio_framework_async_macros::async_test]
async fn shell_routes_import_surface_files_with_consistent_coordinates() {
    use semio_framework::io_schema::{IoPayload, IoRoute};
    use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
    use semio_os_kernel::io::io_mechanism::{io_entries, io_register};
    use pack::snapshot::ArtifactPack;
    io_register(super::io().entries).unwrap();
    let files = [
        ("s.stdio.gltf@2.0/*", gltf_leaf::serialize_bytes(&block()).unwrap().bytes),
        ("s.stdio.obj@3.0/*", obj_leaf::serialize_bytes(&block()).unwrap().bytes),
        ("s.stdio.stl@ascii/*", stl_leaf::serialize_bytes(&block()).unwrap().bytes),
        ("s.stdio.ply@1.0/*", ply_leaf::serialize_bytes(&block()).unwrap().bytes),
    ];
    for (source, bytes) in files {
        let entry = io_entries().into_iter().find(|entry| entry.from.to_coordinate() == source && entry.into.to_coordinate() == "s.block.block3d@1/*").expect("direct route");
        let route = IoRoute { fidelity: entry.fidelity, hops: vec![entry] };
        let outcome = semio_framework_test_original_snapshot_owners::io_run(&route, IoPayload::Binary(bytes), semio_os_kernel::sqlite_snapshot::SqliteDatabaseLimits::default(), &mut |_| true).await.expect("import");
        assert!(!outcome.diagnostics.is_empty());
        let IoPayload::Binary(data) = outcome.value else { panic!("block pack") };
        let imported = Block3dSnapshot::decode_pack(&data).expect("block");
        let glb = gltf_leaf::serialize_bytes(&imported).expect("export").bytes;
        let (document, buffers, _) = gltf::import_slice(&glb).expect("independent reader");
        let primitive = document.meshes().next().unwrap().primitives().next().unwrap();
        let points: Vec<[f64; 3]> = primitive.reader(|buffer| Some(&buffers[buffer.index()])).read_positions().unwrap().map(|point| point.map(f64::from)).collect();
        assert_cloud(&points, "yUp");
    }
}

/// 📤️ The parts list the editor hands the host for the shared cases, read back by `serde_json`.
#[test]
fn a_mesh_export_names_the_shown_representations_or_is_refused_by_name() {
    use semio_s_plugin_block_exchange::mesh_export::{mesh_parts, mesh_parts_at_revision, shown_meshes, MeshRefusal};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🔀️exchange/📤️mesh-export/🧪️tests/🔣️.json")).unwrap();
    let strings = |value: &serde_json::Value| value.as_array().map_or_else(Vec::new, |rows| rows.iter().map(|row| row.as_str().unwrap().to_string()).collect::<Vec<_>>());
    let url = |id: &str| fixture["representations"][id].as_str().unwrap().to_string();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let hidden = strings(&case["hidden"]);
        let rows: Vec<BlockRepresentation> = strings(&case["representations"]).into_iter().map(|row| BlockRepresentation { id: row.clone(), name: row.clone(), mesh_url: Some(url(&row)).filter(|url| !url.is_empty()), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() }).collect();
        let visible: Vec<_> = rows.iter().filter(|row| !hidden.contains(&row.id)).map(|row| (row, [0.0; 3])).collect();
        let shown = shown_meshes(&visible, &strings(&case["selected"]), case["active"].as_str());
        if shown.iter().any(|mesh| mesh.representation.mesh_url.as_deref().is_some_and(|url| url.starts_with("semio-blob:"))) {
            assert!(matches!(mesh_parts(&shown, case["format"].as_str().unwrap()), Err(MeshRefusal::Unreadable(_))), "{id}");
        }
        match mesh_parts_at_revision(&shown, case["format"].as_str().unwrap(), Some([0xab; 32])) {
            Ok(text) => {
                let plan: serde_json::Value = serde_json::from_str(&text).unwrap();
                assert_eq!(plan["format"], case["format"], "{id}");
                assert_eq!(plan["revision"], "ab".repeat(32));
                let parts = plan["parts"].as_array().unwrap();
                assert_eq!(parts.iter().map(|part| part["name"].as_str().unwrap().to_string()).collect::<Vec<_>>(), strings(&case["parts"]), "{id}");
                for part in parts {
                    assert_eq!(part["url"].as_str().unwrap(), url(part["name"].as_str().unwrap()), "{id}");
                }
            }
            Err(refusal) => {
                let (kind, names) = match &refusal {
                    MeshRefusal::NothingShown => ("NothingShown", Vec::new()),
                    MeshRefusal::Unreadable(names) => ("Unreadable", names.clone()),
                };
                assert_eq!(Some(kind), case["refusal"].as_str(), "{id}");
                assert_eq!(names, strings(&case["names"]), "{id}");
            }
        }
    }
}
