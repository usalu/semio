//! 🧪️ 5d puzzle assembly leaves against independent readers: a language-neutral fixture and the shipped concrete forest with its
//! real meshes.

use super::*;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::{gltf::v2_0::any as gltf_export, obj::v3_0::any as obj_export, ply::v1_0::any as ply_export, stl::v_ascii::any as stl_export};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::{gltf::v2_0::any as gltf_import, zip::v2_0::any as zip_import};
use semio_s_plugin_puzzle_assembly::delivery::MESH_ASSETS;
use semio_s_plugin_puzzle_assembly::LossKind;
use std::io::Cursor;

const CASES: &str = include_str!("../🧫️fixtures/🔣️.json");
const TRIANGLE: &[u8] = include_bytes!("../../../../../../../../../../🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/🔺️triangle.gltf");
const FOREST: &str = include_str!("../../../../📚️examples/🌲️concrete-forest/🖼️assets/🌲️forest/🗣️.dsl.semio");

fn fixture() -> (serde_json::Value, Puzzle5dSnapshot) {
    let url = import_part(TRIANGLE).expect("triangle");
    let value: serde_json::Value = serde_json::from_str(&CASES.replace("@triangle", &url)).expect("fixture");
    let mut snapshot = Puzzle5dSnapshot::default();
    for row in value["parts"].as_array().expect("parts") {
        let mut part = Puzzle5dPart { id: row["id"].as_str().expect("id").into(), ..Puzzle5dPart::default() };
        part.part_3d.label = row["label"].as_str().map(str::to_string);
        part.part_3d.mesh_url = row["meshUrl"].as_str().map(str::to_string);
        part.part_3d.origin = std::array::from_fn(|axis| row["origin"][axis].as_f64().expect("number"));
        snapshot.parts.push(part);
    }
    (value, snapshot)
}

fn forest() -> Puzzle5dSnapshot {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|path| path.join("🧰️framework").is_dir()).expect("repository root").to_path_buf();
    semio_plugin::reactor::admit_package_assets_for_testing(MESH_ASSETS.iter().map(|(_, name, _, _)| ((*name).to_string(), std::fs::read(root.join(name)).expect("mesh"))).collect());
    crate::standards::v1::subsets::any::io::text::snapshot::parse_dsl(FOREST).expect("concrete forest")
}

#[test]
fn glb_holds_one_posed_node_per_part_and_names_the_unresolved_one() {
    let (value, snapshot) = fixture();
    let exported = gltf_export::serialize_bytes(&snapshot).expect("glb");
    assert_eq!(exported.losses.len(), 1);
    assert_eq!(exported.losses[0].kind, LossKind::MissingGeometry);
    assert_eq!(serde_json::json!(exported.losses[0].pieces), value["expected"]["losses"]);
    let (document, _, _) = gltf::import_slice(&exported.bytes).expect("independent reader");
    let nodes: Vec<_> = document.default_scene().expect("scene").nodes().collect();
    for (node, row) in nodes.iter().zip(value["expected"]["nodes"].as_array().expect("nodes")) {
        assert_eq!(node.name(), row[0].as_str());
        let translation = node.transform().decomposed().0;
        for axis in 0..3 {
            assert!((f64::from(translation[axis]) - row[1][axis].as_f64().expect("number")).abs() < 1e-4, "{:?} {translation:?}", node.name());
        }
    }
    assert_eq!(nodes.len(), 3);
}

#[test]
fn concrete_forest_exports_with_its_real_meshes_in_every_format() {
    let snapshot = forest();
    let count = snapshot.parts.iter().count();
    assert!(count > 0);
    let glb = gltf_export::serialize_bytes(&snapshot).expect("glb");
    assert!(glb.losses.iter().all(|loss| !matches!(loss.kind, LossKind::MissingGeometry | LossKind::UnreadableGeometry)), "{:?}", glb.losses);
    let (document, _, _) = gltf::import_slice(&glb.bytes).expect("glb");
    assert_eq!(document.default_scene().expect("scene").nodes().count(), count);
    let (document, _, _) = gltf::import_slice(&gltf_export::serialize_document(&snapshot).expect("gltf").bytes).expect("gltf");
    assert_eq!(document.default_scene().expect("scene").nodes().count(), count);
    let obj = obj_export::serialize_bytes(&snapshot).expect("obj").bytes;
    let (models, _) = tobj::load_obj_buf(&mut Cursor::new(&obj), &tobj::LoadOptions::default(), |_| Ok(Default::default())).expect("obj");
    let vertices: usize = models.iter().map(|model| model.mesh.positions.len() / 3).sum();
    assert!(vertices > 8 * count, "real meshes, not boxes: {vertices}");
    let stl = stl_io::read_stl(&mut Cursor::new(stl_export::serialize_bytes(&snapshot).expect("stl").bytes)).expect("stl");
    assert!(stl.faces.len() > 12 * count);
    let ply = ply_rs::parser::Parser::<ply_rs::ply::DefaultElement>::new().read_ply(&mut Cursor::new(ply_export::serialize_bytes(&snapshot).expect("ply").bytes)).expect("ply");
    assert!(ply.payload["vertex"].len() > 8 * count);
}

#[test]
fn a_gltf_file_becomes_one_part_that_exports_its_geometry_again() {
    let part = part_object("a", TRIANGLE, &["a"]).expect("part");
    assert_eq!(part.id, "a-2");
    let imported = gltf_import::deserialize_bytes(TRIANGLE).expect("import");
    let exported = gltf_export::serialize_bytes(&imported).expect("glb");
    assert!(exported.losses.is_empty(), "{:?}", exported.losses);
    let (document, buffers, _) = gltf::import_slice(&exported.bytes).expect("glb");
    let primitive = document.meshes().next().expect("mesh").primitives().next().expect("primitive");
    assert_eq!(primitive.reader(|buffer| Some(&buffers[buffer.index()])).read_positions().expect("positions").count(), 3);
}

#[test]
fn a_zip_archive_of_the_forest_reads_back() {
    let snapshot = forest();
    let bytes = semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_document_archive(&snapshot).expect("zip");
    assert_eq!(zip_import::deserialize_bytes(&bytes).expect("read back"), snapshot);
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("independent reader");
    assert_eq!(archive.len(), 2);
    let member: serde_json::Value = serde_json::from_reader(archive.by_name("snapshot.json").expect("json member")).expect("json");
    assert_eq!(member["parts"].as_array().expect("parts").len(), snapshot.parts.iter().count());
}

#[test]
fn selected_catalog_mesh_is_required_and_uses_supplied_bytes() {
    use crate::standards::v1::subsets::any::schema::document_records::Puzzle5dRepresentation;
    use crate::standards::v1::subsets::any::schema::kind_catalogs::{Puzzle5dCatalogPartKindExtra, Puzzle5dKindCatalogsExtra};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/selection.json")).unwrap();
    let mut snapshot = Puzzle5dSnapshot::default();
    let mut part = Puzzle5dPart { id: "p".into(), part_kind: fixture["kind"].as_str().map(str::to_string), ..Default::default() };
    part.part_3d.representation_id = fixture["selected"].as_str().map(str::to_string);
    snapshot.parts.push(part);
    let secondary = fixture["secondary"].as_str().unwrap();
    snapshot.kind_catalogs_extra = Some(Puzzle5dKindCatalogsExtra { parts: vec![Puzzle5dCatalogPartKindExtra { id: fixture["kind"].as_str().unwrap().into(), representations: vec![Puzzle5dRepresentation { id: "first".into(), url: fixture["primary"].as_str().unwrap().into(), ..Default::default() }, Puzzle5dRepresentation { id: "second".into(), url: secondary.into(), ..Default::default() }], ..Default::default() }], ..Default::default() });
    assert!(export_snapshot_assembly(&snapshot, AssemblyFormat::Glb).is_err());
    let provided = [(secondary.to_string(), TRIANGLE)].into_iter().collect();
    let exported = export_snapshot_assembly_with_bytes(&snapshot, AssemblyFormat::Glb, &provided).unwrap();
    let (document, buffers, _) = gltf::import_slice(&exported.bytes).unwrap();
    let primitive = document.meshes().next().unwrap().primitives().next().unwrap();
    assert_eq!(primitive.reader(|buffer| Some(&buffers[buffer.index()])).read_positions().unwrap().count(), 3);
    let corrupt = [(secondary.to_string(), &b"bad"[..])].into_iter().collect();
    assert!(export_snapshot_assembly_with_bytes(&snapshot, AssemblyFormat::Glb, &corrupt).is_err());
    snapshot.parts[0].part_3d.representation_id = None;
    snapshot.kind_catalogs_extra.as_mut().unwrap().parts[0].representations[0].url = secondary.into();
    assert!(export_snapshot_assembly_with_bytes(&snapshot, AssemblyFormat::Glb, &corrupt).is_err());
    snapshot.parts[0].part_3d.representation_id = Some("missing".into());
    assert!(export_snapshot_assembly_with_bytes(&snapshot, AssemblyFormat::Glb, &provided).is_err());
}
