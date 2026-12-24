//! 🧪️ The registered io rows, run as the host runs them, over `🧫️fixtures/mesh-hub.json`: an asymmetric box of quads with a transform and a painted skew tetrahedron.
//! `gltf`, `tobj` and `ply-rs` read what leaves as a file.

use super::entries;
use crate::scene::{export_objects, snapshot_from_scene, triangles_of, Corner, ExportOptions, Face, Scene, SceneObject, Texture};
use semio_os_kernel::io::io_schema::{IoOutcome, IoPayload};
use semio_framework_artifact_reference::Dialect;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolySnapshot, LowpolyTransform, LOWPOLY_DIALECT};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/mesh-hub.json")).unwrap()
}

fn read<T: serde::de::DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).unwrap()
}

fn document() -> LowpolySnapshot {
    let objects = fixture()["objects"].as_array().unwrap().iter().map(|spec| {
        let loops: Vec<Vec<u32>> = read(&spec["faces"]);
        let color: Option<[u8; 4]> = spec.get("color").map(read);
        let faces = loops.iter().map(|ids| Face { corners: ids.iter().enumerate().map(|(at, &vertex)| Corner { vertex, uv: color.map(|_| [[0.1, 0.2], [0.6, 0.2], [0.6, 0.9], [0.1, 0.9]][at]), ..Corner::default() }).collect(), smooth: false }).collect();
        SceneObject { name: read(&spec["name"]), transform: LowpolyTransform { position: read(&spec["position"]), ..LowpolyTransform::default() }, positions: read(&spec["positions"]), faces, texture: color.map(|color| Texture { width: 1, height: 1, pixels: color.to_vec() }) }
    }).collect();
    snapshot_from_scene(Scene { objects }).expect("fixture document")
}

fn run(from: Dialect, into: Dialect, payload: IoPayload) -> Result<IoOutcome<IoPayload>, semio_os_kernel::io::io_schema::IoError> {
    let entry = entries().iter().find(|entry| entry.from == from && entry.into == into).expect("registered row");
    semio_framework_test_original_snapshot_owners::with_original_native(|control| (entry.run)(&payload, control))
}

fn foreign(artifact_kind: &str) -> Dialect {
    entries().iter().map(|entry| entry.into).find(|dialect| dialect.artifact_kind == artifact_kind).expect("registered format")
}

fn native() -> IoPayload {
    IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&document()))
}

fn bytes(payload: &IoPayload) -> &[u8] {
    super::payload_bytes(payload)
}

fn lowpoly(payload: &IoPayload) -> LowpolySnapshot {
    <LowpolySnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes(payload)).expect("lowpoly pack")
}

fn bounds(points: impl IntoIterator<Item = [f32; 3]>) -> [[f32; 3]; 2] {
    points.into_iter().fold([[f32::MAX; 3], [f32::MIN; 3]], |[low, high], p| [std::array::from_fn(|i| low[i].min(p[i])), std::array::from_fn(|i| high[i].max(p[i]))])
}

fn parts(snapshot: &LowpolySnapshot) -> Vec<SceneObject> {
    export_objects(snapshot, &ExportOptions { apply_transforms: true, ..ExportOptions::default() }).unwrap()
}

fn triangles(part: &SceneObject) -> usize {
    part.faces.iter().map(|face| triangles_of(&part.positions, face).len()).sum()
}

fn mesh() -> (SemioMeshSnapshot, Vec<String>) {
    let out = run(LOWPOLY_DIALECT, foreign("s.stdio.semio"), native()).expect("to mesh");
    let codes = out.diagnostics.iter().map(|diagnostic| diagnostic.code.as_str().to_string()).collect();
    (<SemioMeshSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes(&out.value)).expect("mesh pack"), codes)
}

#[test]
fn rows_match_the_parity_fixture() {
    let parity: Value = serde_json::from_str(include_str!("../🧫️fixtures/📇️descriptor-parity.json")).unwrap();
    let dialect = |d: Dialect| serde_json::json!({ "artifactKind": d.artifact_kind, "standard": d.standard.0, "subset": d.subset.0 });
    let rows: Vec<Value> = entries().iter().map(|e| serde_json::json!({ "from": dialect(e.from), "into": dialect(e.into), "fidelity": format!("{:?}", e.fidelity), "sniffs": e.sniff.is_some() })).collect();
    assert_eq!(Value::Array(rows), parity["entries"]);
}

#[test]
fn the_mesh_edge_keeps_names_bounds_triangles_uvs_and_paint_and_names_what_it_drops() {
    let expected = fixture()["expected"].clone();
    let (mesh, codes) = mesh();
    assert_eq!(codes, read::<Vec<String>>(&expected["exportLosses"]));
    assert_eq!(mesh.meshes.iter().map(|m| m.id.clone()).collect::<Vec<_>>(), read::<Vec<String>>(&expected["names"]));
    for (index, m) in mesh.meshes.iter().enumerate() {
        let primitive = &m.primitives[0];
        assert_eq!(primitive.indices.len() / 3, read::<Vec<usize>>(&expected["triangles"])[index]);
        assert_eq!(bounds(primitive.positions.iter().map(|p| [p.x as f32, p.y as f32, p.z as f32])), read::<Vec<[[f32; 3]; 2]>>(&expected["bounds"])[index]);
    }
    assert!(mesh.meshes[0].primitives[0].uvs.iter().any(|uv| (uv.u - 0.1).abs() < 1e-6 && (uv.v - 0.8).abs() < 1e-6), "v counts from the top");
    assert_eq!(mesh.textures.len(), 1);
}

#[test]
fn a_mesh_comes_back_with_the_same_surface_uvs_and_paint() {
    let expected = fixture()["expected"].clone();
    let (mesh, _) = mesh();
    let back = run(foreign("s.stdio.semio"), LOWPOLY_DIALECT, IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&mesh))).expect("from mesh");
    let back = lowpoly(&back.value);
    assert_eq!(back.objects.iter().map(|o| o.name.clone()).collect::<Vec<_>>(), read::<Vec<String>>(&expected["names"]));
    let (before, after) = (parts(&document()), parts(&back));
    for (index, (before, after)) in before.iter().zip(&after).enumerate() {
        assert_eq!(after.faces.len(), read::<Vec<usize>>(&expected["triangles"])[index]);
        assert_eq!(bounds(after.positions.iter().copied()), bounds(before.positions.iter().copied()));
        assert_eq!(after.positions.len(), before.positions.len(), "split corners are welded again");
    }
    assert!(after[0].faces.iter().flat_map(|f| &f.corners).any(|c| c.uv.is_some_and(|uv| (uv[0] - 0.1).abs() < 1e-6 && (uv[1] - 0.2).abs() < 1e-6)));
    assert_eq!(after[0].texture.as_ref().map(|t| t.pixels[..4].to_vec()), Some(vec![200, 40, 30, 255]));
}

#[test]
fn the_gltf_crate_reads_the_mesh_the_hub_writes_out() {
    let (mesh, _) = mesh();
    let gltf = semio_framework_async::poll::resolve_ready(<semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf as semio_plugin::ArtifactSerializer>::serialize(&mesh));
    let glb = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb(&gltf.expect("hub gltf")).expect("glb");
    let (document, buffers, _) = gltf::import_slice(glb).expect("third-party read");
    let triangles: Vec<usize> = document.meshes().map(|m| m.primitives().map(|p| p.indices().expect("indexed").count() / 3).sum()).collect();
    assert_eq!(triangles, read::<Vec<usize>>(&fixture()["expected"]["triangles"]));
    let first = document.meshes().next().unwrap().primitives().next().unwrap();
    let positions: Vec<[f32; 3]> = first.reader(|b| Some(&buffers[b.index()])).read_positions().unwrap().collect();
    assert_eq!(bounds(positions), read::<Vec<[[f32; 3]; 2]>>(&fixture()["expected"]["bounds"])[0]);
}

#[test]
fn a_mesh_without_triangles_is_refused() {
    let empty = IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&SemioMeshSnapshot::default()));
    assert!(run(foreign("s.stdio.semio"), LOWPOLY_DIALECT, empty).is_err());
}

#[test]
fn file_rows_are_read_by_third_party_readers_and_come_back() {
    let total: usize = read::<Vec<usize>>(&fixture()["expected"]["triangles"]).iter().sum();
    let out = |format: &str| run(LOWPOLY_DIALECT, foreign(format), native()).unwrap_or_else(|error| panic!("{format}: {error:?}")).value;

    let (read_back, _, _) = gltf::import_slice(bytes(&out("s.stdio.gltf"))).expect("gltf");
    assert_eq!(read_back.meshes().flat_map(|m| m.primitives()).map(|p| p.indices().map_or_else(|| p.get(&gltf::Semantic::Positions).unwrap().count(), |i| i.count()) / 3).sum::<usize>(), total);

    let obj = out("s.stdio.obj");
    let (models, _) = tobj::load_obj_buf(&mut std::io::Cursor::new(bytes(&obj)), &tobj::LoadOptions { triangulate: true, ..Default::default() }, |_| Err(tobj::LoadError::OpenFileFailed)).expect("tobj");
    assert_eq!(models.iter().map(|m| m.mesh.indices.len() / 3).sum::<usize>(), total);

    let ply = out("s.stdio.ply");
    let parsed = ply_rs::parser::Parser::<ply_rs::ply::DefaultElement>::new().read_ply(&mut std::io::Cursor::new(bytes(&ply))).expect("ply-rs");
    assert_eq!(parsed.payload["face"].len(), read::<Vec<usize>>(&fixture()["expected"]["polygons"]).iter().sum::<usize>());

    let whole = |parts: &[SceneObject]| bounds(parts.iter().flat_map(|p| p.positions.iter().copied()));
    for format in ["s.stdio.gltf", "s.stdio.obj", "s.stdio.ply", "s.stdio.dwg", "s.stdio.json", "s.stdio.txt"] {
        let back = run(foreign(format), LOWPOLY_DIALECT, out(format)).unwrap_or_else(|error| panic!("{format}: {error:?}"));
        let back = lowpoly(&back.value);
        assert_eq!(whole(&parts(&back)), whole(&parts(&document())), "{format}");
        assert_eq!(parts(&back).iter().map(triangles).sum::<usize>(), total, "{format}");
    }
}
