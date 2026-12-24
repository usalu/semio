//! 🧪️ Every registered hop, exercised end to end. The four `🧫️fixtures/` files are authored by
//! `🐍️w6-io-fixtures.py` (Python stdlib `struct`/`zlib` and hand-written text only, never by this
//! repo's own encoders), so reading one back is a genuine cross-implementation check rather than a
//! self-round-trip. The two formats without such a fixture (`las`, `gltf`) are covered by an
//! encode→decode pass through stdio's real codecs — see `📓️w6-io.md` for the third-party oracle
//! rows (`las` 0.11, `ply-rs`, `tobj`, `stl_io`) that belong in this subset's `🔮️oracles/🔣️.json`.

use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, ByteBuffer, Float32Buffer, ImageAsset, MediaKind, MeshSource, RemodelingMesh, RemodelingSnapshot, SparseCloud};
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{image_asset_from_semio_image_snapshot, mesh_to_las_bytes, mesh_to_ply_bytes, remodeling_png_export, scene_from_semio_mesh, scene_mesh_data, scene_mesh_semio, seed_remodeling_mesh, semio_image_snapshot_from_image_asset};
use semio_framework_artifact_reference::Dialect;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_plugin::MeshData;
use semio_s_artifact_remodel_remodeling_write::standards::v1::subsets::any::io::export::serializers::artifacts as export;
use semio_s_artifact_remodel_remodeling_read::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
use semio_os_kernel::io::io_mechanism::{Deserializer, Serializer};
use semio_framework::io_schema::IoPayload;
use semio_plugin::mesh_from_kind;

fn block_on_io<F: std::future::Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let waker = std::task::Waker::noop();
    let mut context = std::task::Context::from_waker(waker);
    loop {
        match future.as_mut().poll(&mut context) {
            std::task::Poll::Ready(value) => return value,
            std::task::Poll::Pending => std::thread::yield_now(),
        }
    }
}

const PLY_FIXTURE: &[u8] = include_bytes!("../🧫️fixtures/🧱️four-points.ply");
const OBJ_FIXTURE: &str = include_str!("../🧫️fixtures/🗿️unit-cube.obj");
const STL_FIXTURE: &str = include_str!("../🧫️fixtures/🔺️unit-tetra.stl");
const PNG_FIXTURE: &[u8] = include_bytes!("../🧫️fixtures/📷️two-by-two.png");

/// 🔺️ Triangle count under EITHER `SemioPrimitive` convention: stdio's obj/stl/gltf import leaves
/// flatten face corners into a non-indexed soup ("empty `indices` means sequential"), while its ply
/// leaf keeps the source's shared index list. Both are legal inputs here.
fn triangle_count(mesh: &MeshData) -> usize {
    if mesh.indices.is_empty() {
        mesh.positions.len() / 9
    } else {
        mesh.indices.len() / 3
    }
}

/// ☁️ A cloud-only scene: `results.mesh` is reset to the EMPTY handle so `scene_mesh_or_cloud_semio`
/// falls through to the cloud (`default_remodeling_scene` ships a placeholder box that would
/// otherwise win the mesh-first precedence).
fn scene_with_a_sparse_cloud() -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene();
    scene.results.mesh = RemodelingMesh::default();
    scene.results.sparse = Some(SparseCloud { points: Float32Buffer::from_f32_slice(&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]), colors: Some(ByteBuffer::from_u8_slice(&[255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255])) });
    scene
}

#[semio_framework_async_macros::async_test]
async fn ply_fixture_seeds_four_sparse_points_with_colors() {
    let outcome = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(import::ply::v1_0::any::PlyIntoRemodeling::deserialize(&IoPayload::Binary(PLY_FIXTURE.to_vec()), control))).expect("ply fixture imports");
    let sparse = outcome.value.results.sparse.expect("the fixture's points land in results.sparse");
    assert_eq!(sparse.points.to_f32_vec(), vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    assert_eq!(sparse.colors.expect("the fixture carries red/green/blue").to_u8_vec(), vec![255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255]);
    assert_eq!(outcome.value.results.mesh.source, MeshSource::Placeholder, "a face-less ply must not fabricate a mesh");
}

#[semio_framework_async_macros::async_test]
async fn ply_export_then_import_recovers_the_sparse_cloud() {
    let scene = scene_with_a_sparse_cloud();
    let exported = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(export::ply::v1_0::any::RemodelingIntoPly::serialize(&scene, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), control))).expect("ply export");
    let IoPayload::Binary(bytes) = exported.value else { panic!("ply is a binary payload") };
    assert!(bytes.starts_with(b"ply"), "the export must be a real ply file");
    let back = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(import::ply::v1_0::any::PlyIntoRemodeling::deserialize(&IoPayload::Binary(bytes), control))).expect("ply re-import");
    assert_eq!(back.value.results.sparse.expect("sparse survives").points.to_f32_vec(), scene.results.sparse.expect("sparse").points.to_f32_vec());
}

#[semio_framework_async_macros::async_test]
async fn las_export_then_import_recovers_the_sparse_positions() {
    let scene = scene_with_a_sparse_cloud();
    let exported = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(export::las::v1_0::any::RemodelingIntoLas::serialize(&scene, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), control))).expect("las export");
    let IoPayload::Binary(bytes) = exported.value else { panic!("las is a binary payload") };
    assert_eq!(&bytes[0..4], b"LASF");
    let back = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(import::las::v1_0::any::LasIntoRemodeling::deserialize(&IoPayload::Binary(bytes), control))).expect("las re-import");
    let recovered = back.value.results.sparse.expect("sparse survives").points.to_f32_vec();
    assert_eq!(recovered.len(), 12);
    for (left, right) in recovered.iter().zip(scene.results.sparse.expect("sparse").points.to_f32_vec()) {
        assert!((left - right).abs() < 1e-3, "{left} vs {right} within LAS scale quantization");
    }
}

#[semio_framework_async_macros::async_test]
async fn las_export_refuses_a_scene_with_no_cloud() {
    let error = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(export::las::v1_0::any::RemodelingIntoLas::serialize(&default_remodeling_scene(), &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), control))).expect_err("a cloud-less scene has nothing to write as las");
    assert!(error.cause.message().contains("results.sparse and results.dense are both absent or empty"), "{}", error.cause.message());
}

#[semio_framework_async_macros::async_test]
async fn obj_fixture_seeds_a_durable_mesh_that_replays() {
    let outcome = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(import::obj::v3_0::any::ObjIntoRemodeling::deserialize(&IoPayload::Text(OBJ_FIXTURE.to_string()), control))).expect("obj fixture imports");
    let scene = outcome.value;
    assert_eq!(scene.results.mesh.source, MeshSource::Imported);
    let mesh = scene_mesh_data(&scene).expect("the seeded durable mesh replays");
    assert_eq!(triangle_count(&mesh), 12, "the cube's 12 triangles survive");
}

/// 📦️ A document holding the unit box as an imported mesh.
fn scene_with_a_box() -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene();
    seed_remodeling_mesh(&mut scene, &mesh_from_kind("box")).expect("seed box");
    scene
}

#[semio_framework_async_macros::async_test]
async fn obj_export_writes_the_scene_mesh_as_real_obj_text() {
    let scene = scene_with_a_box();
    let exported = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(export::obj::v3_0::any::RemodelingIntoObj::serialize(&scene, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), control))).expect("obj export of the box");
    let IoPayload::Text(text) = exported.value else { panic!("obj is a text payload") };
    assert_eq!(text.lines().filter(|line| line.starts_with("v ")).count(), mesh_from_kind("box").vertex_count());
    assert!(text.lines().any(|line| line.starts_with("f ")), "{text}");
}

#[semio_framework_async_macros::async_test]
async fn stl_fixture_seeds_a_four_facet_triangle_soup() {
    let outcome = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(import::stl::v_ascii::any::StlIntoRemodeling::deserialize(&IoPayload::Text(STL_FIXTURE.to_string()), control))).expect("stl fixture imports");
    let mesh = scene_mesh_data(&outcome.value).expect("the seeded durable mesh replays");
    assert_eq!(triangle_count(&mesh), 4, "the fixture's 4 facets survive");
}

fn imported<D: Deserializer<RemodelingSnapshot>>(payload: IoPayload) -> RemodelingSnapshot {
    semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(D::deserialize(&payload, control))).expect("imports").value
}

fn exported<S: Serializer<RemodelingSnapshot>>(scene: &RemodelingSnapshot) -> IoPayload {
    semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(S::serialize(scene, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), control))).expect("exports").value
}

/// 🔁️ Each mesh format imports, survives a save and reload of the document, and exports to all four again.
#[semio_framework_async_macros::async_test]
async fn an_imported_mesh_is_saved_reloaded_and_exported() {
    let box_scene = scene_with_a_box();
    let sources = [
        ("obj", imported::<import::obj::v3_0::any::ObjIntoRemodeling>(IoPayload::Text(OBJ_FIXTURE.to_string())), 12),
        ("stl", imported::<import::stl::v_ascii::any::StlIntoRemodeling>(IoPayload::Text(STL_FIXTURE.to_string())), 4),
        ("ply", imported::<import::ply::v1_0::any::PlyIntoRemodeling>(exported::<export::ply::v1_0::any::RemodelingIntoPly>(&box_scene)), 12),
        ("glb", imported::<import::gltf::v2_0::any::GltfIntoRemodeling>(exported::<export::gltf::v2_0::any::RemodelingIntoGltf>(&box_scene)), 12),
    ];
    for (format, scene, triangles) in sources {
        let saved = semio_framework_pack_json::to_json_string(&semio_framework_value::ToValue::to_value(&scene));
        let reloaded: RemodelingSnapshot = semio_framework_pack_json::from_json_str(&saved, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("reloads");
        assert_eq!(scene_mesh_data(&reloaded).expect(format).indices.len(), triangles * 3, "{format}");
        let IoPayload::Text(obj) = exported::<export::obj::v3_0::any::RemodelingIntoObj>(&reloaded) else { panic!("obj is text") };
        assert_eq!(obj.lines().filter(|line| line.starts_with("f ")).count(), triangles, "{format} to obj");
        let IoPayload::Text(stl) = exported::<export::stl::v_ascii::any::RemodelingIntoStl>(&reloaded) else { panic!("ascii stl is text") };
        assert_eq!(stl.matches("facet normal").count(), triangles, "{format} to stl");
        let IoPayload::Binary(ply) = exported::<export::ply::v1_0::any::RemodelingIntoPly>(&reloaded) else { panic!("ply is binary") };
        assert!(String::from_utf8_lossy(&ply).contains(&format!("element face {triangles}\n")), "{format} to ply");
        let IoPayload::Binary(glb) = exported::<export::gltf::v2_0::any::RemodelingIntoGltf>(&reloaded) else { panic!("glb is binary") };
        let glb = gltf::Gltf::from_slice(&glb).expect("independent glTF reader accepts the file");
        let indices = glb.meshes().next().and_then(|mesh| mesh.primitives().next()).and_then(|primitive| primitive.indices()).map_or(0, |accessor| accessor.count());
        assert_eq!(indices, triangles * 3, "{format} to glb");
    }
}

#[semio_framework_async_macros::async_test]
async fn stl_export_writes_an_ascii_solid() {
    let exported = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(export::stl::v_ascii::any::RemodelingIntoStl::serialize(&scene_with_a_box(), &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), control))).expect("stl export");
    let IoPayload::Text(text) = exported.value else { panic!("ascii stl is a text payload") };
    assert!(text.trim_start().starts_with("solid"), "{text}");
    assert_eq!(text.matches("facet normal").count(), mesh_from_kind("box").triangle_count());
}

#[semio_framework_async_macros::async_test]
async fn gltf_export_then_import_recovers_the_mesh() {
    let exported = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(export::gltf::v2_0::any::RemodelingIntoGltf::serialize(&scene_with_a_box(), &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), control))).expect("gltf export");
    let IoPayload::Binary(bytes) = exported.value else { panic!("glb is a binary payload") };
    assert!(bytes.starts_with(b"glTF"), "the export must be a real glb container");
    let back = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(import::gltf::v2_0::any::GltfIntoRemodeling::deserialize(&IoPayload::Binary(bytes), control))).expect("glb re-import");
    let mesh = scene_mesh_data(&back.value).expect("the seeded durable mesh replays");
    assert_eq!(triangle_count(&mesh), mesh_from_kind("box").triangle_count());
}

#[semio_framework_async_macros::async_test]
async fn png_fixture_becomes_a_single_frame_image_sequence() {
    let outcome = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(import::png::v1_2::any::PngIntoRemodeling::deserialize(&IoPayload::Binary(PNG_FIXTURE.to_vec()), control))).expect("png fixture imports");
    let scene = outcome.value;
    assert_eq!(scene.streams.len(), 1);
    assert_eq!(scene.streams[0].kind, MediaKind::ImageSequence);
    assert_eq!(scene.streams[0].frames.len(), 1);
    let asset_id = scene.streams[0].frames[0].asset_id.clone();
    assert!(scene.assets.contains_key(&asset_id), "the frame points at a real registered asset handle");
    let decoded = semio_image_snapshot_from_image_asset(&ImageAsset { mime: "image/png".into(), data: base64_codec::base64_standard_encode(PNG_FIXTURE), width: 2, height: 2 }).expect("the python-authored fixture is a real png");
    assert_eq!((decoded.width, decoded.height), (2, 2));
}

#[semio_framework_async_macros::async_test]
async fn png_export_refuses_a_scene_with_no_raster_or_texture() {
    let error = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(export::png::v1_2::any::RemodelingIntoPng::serialize(&{ let mut scene = default_remodeling_scene(); scene.results.mesh = RemodelingMesh::default(); scene }, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), control))).expect_err("a raster-less scene has nothing to write as png");
    assert!(error.cause.message().contains("no raster or texture asset is available"), "{}", error.cause.message());
}

#[semio_framework_async_macros::async_test]
async fn json_round_trips_the_scene_exactly() {
    let scene = scene_with_a_sparse_cloud();
    let exported = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(export::json::v_rfc8259::any::RemodelingIntoJson::serialize(&scene, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), control))).expect("json export");
    let IoPayload::Text(text) = exported.value else { panic!("json is a text payload") };
    let back = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(import::json::v_rfc8259::any::JsonIntoRemodeling::deserialize(&IoPayload::Text(text), control))).expect("json import");
    assert_eq!(back.value, scene);
}

#[semio_framework_async_macros::async_test]
async fn txt_round_trips_the_scene_exactly_through_this_subsets_own_dsl() {
    let scene = scene_with_a_sparse_cloud();
    let exported = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(export::txt::v_utf_8::any::RemodelingIntoTxt::serialize(&scene, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), control))).expect("dsl export");
    let IoPayload::Text(text) = exported.value else { panic!("txt is a text payload") };
    let back = semio_framework_test_original_snapshot_owners::with_original_native(|control| block_on_io(import::txt::v_utf_8::any::TxtIntoRemodeling::deserialize(&IoPayload::Text(text), control))).expect("dsl import");
    assert_eq!(back.value, scene);
}

#[semio_framework_async_macros::async_test]
async fn every_declared_hop_is_a_distinct_directed_pair() {
    let entries = io().entries;
    assert_eq!(entries.len(), 20, "8 formats and 2 hubs, each x 2 directions");
    let coordinate = |dialect: Dialect| format!("{}@{}/{}", dialect.artifact_kind, dialect.standard.0, dialect.subset.0);
    let mut pairs: Vec<(String, String)> = entries.iter().map(|entry| (coordinate(entry.from), coordinate(entry.into))).collect();
    pairs.sort();
    let before = pairs.len();
    pairs.dedup();
    assert_eq!(pairs.len(), before, "preflight_io_entries rejects a duplicate (from, into) at a different fidelity");
}

#[semio_framework_async_macros::async_test]
async fn mesh_to_ply_bytes_writes_a_well_formed_ascii_file_via_stdio() {
    let mesh = mesh_from_kind("box");
    let bytes = mesh_to_ply_bytes(&mesh).expect("ply export");
    let text = String::from_utf8(bytes).expect("ply is ascii");
    assert!(text.starts_with("ply\nformat ascii 1.0\n"));
    assert!(text.contains(&format!("element vertex {}\n", mesh.vertex_count())));
    assert!(text.contains(&format!("element face {}\n", mesh.triangle_count())));
    assert!(text.contains("end_header\n"));
}

#[semio_framework_async_macros::async_test]
async fn mesh_to_las_bytes_writes_a_227_byte_header_plus_20_bytes_per_point_via_stdio() {
    let mesh = mesh_from_kind("box");
    let bytes = mesh_to_las_bytes(&mesh).expect("las export");
    assert_eq!(&bytes[0..4], b"LASF");
    assert_eq!(bytes.len(), 227 + mesh.vertex_count() * 20);
    assert_eq!(u16::from_le_bytes([bytes[94], bytes[95]]), 227);
    assert_eq!(u32::from_le_bytes([bytes[107], bytes[108], bytes[109], bytes[110]]) as usize, mesh.vertex_count());
}

#[semio_framework_async_macros::async_test]
async fn semio_mesh_to_mesh_data_recovers_the_representable_buffers() {
    let mesh = mesh_from_kind("box");
    let mut scene = default_remodeling_scene();
    seed_remodeling_mesh(&mut scene, &mesh).expect("seed mesh");
    let semio = scene_mesh_semio(&scene).expect("export mesh");
    let recovered = scene_mesh_data(&scene_from_semio_mesh(&semio).expect("import mesh")).expect("replay mesh");
    assert_eq!(recovered.positions, mesh.positions);
    assert_eq!(recovered.normals, mesh.normals);
    assert_eq!(recovered.uvs, mesh.uvs);
    assert_eq!(recovered.indices, mesh.indices);
    assert!(recovered.face_ids.is_empty(), "face_ids has no SemioMeshSnapshot slot, honestly absent");
    assert!(scene_from_semio_mesh(&Default::default()).is_err(), "no primitive is rejected");
}

#[semio_framework_async_macros::async_test]
async fn png_export_round_trips_a_stored_texture_asset() {
    use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame};
    let scene = default_remodeling_scene();
    let pixels: Vec<u8> = (0..4 * 4 * 4).map(|i| (i % 256) as u8).collect();
    let image = SemioImageSnapshot { width: 4, height: 4, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8: pixels.clone() }], ..SemioImageSnapshot::default() };
    let asset = image_asset_from_semio_image_snapshot(&image).expect("real png bridge encode");
    let create = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation::CreateAsset(semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::create_asset::CreateAsset { key: "tex-1".into(), asset });
    let outcome = <semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation as protocol::ColdMutation<RemodelingSnapshot>>::diff(&create, &scene);
    assert!(!outcome.messages().iter().any(|message| matches!(message.level, semio_framework_diagnostic::Severity::Error | semio_framework_diagnostic::Severity::Fatal)), "create-asset tex-1 rejected: {:?}", outcome.messages());
    let mut scene = protocol::apply_diff_cold(outcome.diff(), &scene).expect("create-asset tex-1 applies");
    scene.results.mesh.texture_asset_id = Some("tex-1".into());
    let result = remodeling_png_export(&scene).expect("png export");
    assert_eq!(result.mime_type, "image/png");
    assert_eq!(result.encoding.as_deref(), Some("base64"));
    let redecoded = semio_image_snapshot_from_image_asset(&ImageAsset { mime: "image/png".into(), data: result.data.clone(), width: 4, height: 4 }).expect("exported bytes are real PNG");
    assert_eq!((redecoded.width, redecoded.height), (4, 4));
    assert_eq!(redecoded.frames.first().map(|frame| frame.rgba8.clone()), Some(pixels));
}

/// 🗂️ Every advertised format list (artifact kind, io kinds, composer claims) equals the registered hops, per direction.
#[test]
fn advertised_formats_are_exactly_the_registered_hops() {
    use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{export_stdio_kinds, import_stdio_kinds};
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::REMODELING_DIALECT;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️formats.json")).expect("format vectors");
    let text = |dialect: &Dialect| format!("{}@{}/{}", dialect.artifact_kind, dialect.standard.0, dialect.subset.0);
    let entries = io().entries;
    let kind = semio_s_artifact_remodel_remodeling_schema::standards::v1::subsets::any::schema::artifact_kind();
    let mut claims = std::collections::BTreeSet::new();
    for (direction, io_kinds, declared) in [("import", import_stdio_kinds(), kind.import_stdio_kinds), ("export", export_stdio_kinds(), kind.export_stdio_kinds)] {
        let expected: Vec<&str> = fixture[direction].as_array().expect("direction").iter().map(|row| row.as_str().expect("kind")).collect();
        assert_eq!(declared, expected, "{direction}: artifact kind");
        assert_eq!(io_kinds, expected, "{direction}: io kinds");
        let registered: std::collections::BTreeSet<String> = entries
            .iter()
            .filter(|entry| entry.from.artifact_kind != "s.stdio.semio" && entry.into.artifact_kind != "s.stdio.semio")
            .filter_map(|entry| match direction {
                "import" => (entry.into == REMODELING_DIALECT).then(|| text(&entry.from)),
                _ => (entry.from == REMODELING_DIALECT).then(|| text(&entry.into)),
            })
            .collect();
        let hops: std::collections::BTreeSet<String> = expected.iter().map(|kind| fixture["dialects"][kind]["hop"].as_str().expect("hop").to_string()).collect();
        assert_eq!(registered, hops, "{direction}: registered hops");
        claims.extend(expected.iter().map(|kind| fixture["dialects"][kind]["composer"].as_str().expect("composer").to_string()));
    }
    let definition = crate::definition().expect("definition");
    let rows: Vec<(String, String)> = definition
        .capabilities()
        .filter(|capability| capability.identity().as_str().starts_with("s.remodel.remodeling.composer.format-"))
        .map(|capability| (capability.identity().as_str().to_string(), String::from_utf8(capability.descriptor_bytes().to_vec()).expect("descriptor")))
        .collect();
    assert_eq!(rows.iter().map(|(_, dialect)| dialect.clone()).collect::<std::collections::BTreeSet<_>>(), claims, "composer claims");
    let mut identities: Vec<String> = rows.into_iter().map(|(identity, _)| identity).collect();
    identities.sort();
    assert_eq!(identities, (1..=claims.len()).map(|index| format!("s.remodel.remodeling.composer.format-{index}")).collect::<Vec<_>>(), "composer rows are numbered consecutively");
}
