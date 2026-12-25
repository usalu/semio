//! 🌉️ The conversion graph rows of Shooting and what they keep, against `🧫️fixtures/🔣️hubs.json`.
use super::semio_image_into_shooting::SemioImageIntoShooting;
use super::semio_mesh_into_shooting::SemioMeshIntoShooting;
use super::shooting_into_semio_mesh::ShootingIntoSemioMesh;
use crate::ShootingSnapshot;
use pack::snapshot::ArtifactPack;
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoPayload};
use semio_framework_artifact_reference::Dialect;
use semio_framework_test_original_snapshot_owners::{original_grant, with_decoding, with_encoding};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Deserializer, IoEntryDirection, IoRunControl, Serializer};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioImageFrame, SemioImageSnapshot};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive};

fn vectors() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️hubs.json")).expect("neutral vectors")
}

fn numbers(row: &serde_json::Value) -> Vec<f64> {
    row.as_array().expect("row").iter().map(|number| number.as_f64().expect("number")).collect()
}

fn points(rows: &serde_json::Value) -> Vec<SemioPoint3> {
    rows.as_array().expect("points").iter().map(|row| { let at = numbers(row); SemioPoint3 { x: at[0], y: at[1], z: at[2] } }).collect()
}

fn indices(row: &serde_json::Value) -> Vec<u32> {
    numbers(row).into_iter().map(|index| index as u32).collect()
}

fn texts(row: &serde_json::Value) -> Vec<&str> {
    row.as_array().expect("texts").iter().map(|text| text.as_str().expect("text")).collect()
}

fn coordinate(dialect: Dialect) -> String {
    format!("{}@{}/{}", dialect.artifact_kind, dialect.standard.0, dialect.subset.0)
}

fn codes<T>(outcome: &IoOutcome<T>) -> Vec<String> {
    outcome.diagnostics.iter().map(|diagnostic| diagnostic.code.as_str().to_string()).collect()
}

fn import<T: Deserializer<ShootingSnapshot>>(payload: &IoPayload) -> IoOutcome<ShootingSnapshot> {
    with_decoding(|owner| semio_framework_async::poll::resolve_ready(T::deserialize(payload, &mut IoRunControl::decoding(owner.native(), original_grant())))).expect("import")
}

fn export(snapshot: &ShootingSnapshot) -> (SemioMeshSnapshot, Vec<String>) {
    let outcome = with_encoding(|owner| semio_framework_async::poll::resolve_ready(ShootingIntoSemioMesh::serialize(snapshot, &ArchiveChildren::empty(), &mut IoRunControl::encoding(owner.native(), original_grant())))).expect("export");
    let IoPayload::Binary(bytes) = &outcome.value else { panic!("binary hub snapshot") };
    (SemioMeshSnapshot::decode_pack(bytes).expect("hub snapshot pack"), codes(&outcome))
}

fn triangle_scene(vectors: &serde_json::Value) -> IoOutcome<ShootingSnapshot> {
    let triangle = SemioPrimitive { id: "triangle".into(), positions: points(&vectors["triangle"]["positions"]), indices: indices(&vectors["triangle"]["indices"]), ..Default::default() };
    let hub = SemioMeshSnapshot { meshes: vec![SemioMesh { id: "roof".into(), primitives: vec![triangle] }, SemioMesh { id: "nothing".into(), primitives: Vec::new() }], ..Default::default() };
    import::<SemioMeshIntoShooting>(&IoPayload::Binary(hub.encode_pack()))
}

fn assert_places(hub: &SemioMeshSnapshot, expected: &serde_json::Value, what: &str) {
    let [mesh] = hub.meshes.as_slice() else { panic!("{what}: one mesh per asset") };
    let [primitive] = mesh.primitives.as_slice() else { panic!("{what}: one primitive") };
    let expected = points(expected);
    assert_eq!(primitive.positions.len(), expected.len(), "{what}");
    for (actual, expected) in primitive.positions.iter().zip(expected) {
        assert!([actual.x - expected.x, actual.y - expected.y, actual.z - expected.z].iter().all(|gap| gap.abs() < 1e-6), "{what}: {actual:?} is not {expected:?}");
    }
}

#[test]
fn rows_name_every_conversion_once() {
    let vectors = vectors();
    let rows = super::entries();
    for expected in vectors["entries"].as_array().expect("entries") {
        let direction = if expected["direction"] == "export" { IoEntryDirection::Export } else { IoEntryDirection::Import };
        assert_eq!(rows.iter().filter(|row| expected["from"] == coordinate(row.from) && expected["into"] == coordinate(row.into) && row.direction == direction && (row.fidelity == IoFidelity::Exact) == expected["exact"]).count(), 1, "{expected}");
    }
    assert_eq!(rows.iter().filter(|row| row.fidelity == IoFidelity::Exact).count() as u64, vectors["exactEntries"]);
}

#[test]
fn meshes_become_assets_and_empty_ones_are_reported() {
    let vectors = vectors();
    let outcome = triangle_scene(&vectors);
    assert_eq!(codes(&outcome), texts(&vectors["meshImportCodes"]));
    assert_eq!(outcome.value.assets.iter().map(|asset| asset.id.as_str()).collect::<Vec<_>>(), ["roof"]);
    assert_eq!(outcome.value.active_asset_id, "roof");
}

#[test]
fn placed_assets_export_their_world_geometry() {
    let vectors = vectors();
    for case in vectors["placements"].as_array().expect("placements") {
        let what = case["name"].as_str().expect("name");
        let mut scene = triangle_scene(&vectors).value;
        let vector = |row: &serde_json::Value| <[f64; 3]>::try_from(numbers(row)).expect("vector");
        scene.assets[0].origin = vector(&case["origin"]);
        scene.assets[0].orientation = Some(<[f64; 4]>::try_from(numbers(&case["orientation"])).expect("quaternion"));
        scene.assets[0].scale = (!case["scale"].is_null()).then(|| vector(&case["scale"]));
        let (hub, codes) = export(&scene);
        assert_eq!(codes, texts(&vectors["meshExportCodes"]), "{what}");
        assert_places(&hub, &case["positions"], what);
        assert_eq!(hub.meshes[0].primitives[0].indices, indices(&case["indices"]), "{what}");
    }
}

#[test]
fn a_model_kept_beside_the_document_is_reported() {
    let vectors = vectors();
    let mut scene = triangle_scene(&vectors).value;
    scene.assets[0].url = vectors["besideDocument"]["url"].as_str().expect("url").into();
    let (hub, codes) = export(&scene);
    assert!(hub.meshes.is_empty());
    assert_eq!(codes, texts(&vectors["besideDocument"]["codes"]));
}

#[test]
fn an_image_stands_as_a_plane_one_unit_high() {
    let vectors = vectors();
    let image = &vectors["image"];
    let side = |name: &str| image[name].as_u64().expect("side") as u32;
    let frame = SemioImageFrame { rgba8: vec![255; (side("width") * side("height") * 4) as usize], ..Default::default() };
    let hub = SemioImageSnapshot { width: side("width"), height: side("height"), frames: vec![frame.clone(), frame], ..Default::default() };
    let outcome = import::<SemioImageIntoShooting>(&IoPayload::Binary(hub.encode_pack()));
    assert_eq!(codes(&outcome), texts(&image["codes"]));
    assert_places(&export(&outcome.value).0, &image["positions"], "image");
}
