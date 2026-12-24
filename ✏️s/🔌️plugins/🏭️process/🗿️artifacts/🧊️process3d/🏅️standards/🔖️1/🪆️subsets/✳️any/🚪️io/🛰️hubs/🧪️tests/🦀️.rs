//! 🛰️ The `brep`, `mesh` and `flow` hub hops, run through their registered `IoEntry` rows on the neutral vectors of
//! `🧫️fixtures/🔣️.json`. The expected volumes and boxes are checked against `manifold-3d` by `🔬️oracle/🟦️.ts`.

use super::*;
use pack::snapshot::ArtifactPack;
use semio_s_artifact_process_process3d_model::snapshot::{Pose, ProcessStep};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use serde_json::Value;

const OWN: &str = "s.process.process3d@1/*";
const BREP: &str = "s.stdio.semio@v1/brep";
const MESH: &str = "s.stdio.semio@v1/mesh";
const FLOW: &str = "s.stdio.semio@v1/flow";

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("hub vectors")
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn triple(value: &Value) -> [f64; 3] {
    std::array::from_fn(|axis| number(&value[axis]))
}

fn coordinate(dialect: Dialect) -> String {
    format!("{}@{}/{}", dialect.artifact_kind, dialect.standard.0, dialect.subset.0)
}

fn hop(from: &str, into: &str, pack: Vec<u8>) -> Result<(Vec<u8>, Vec<String>), String> {
    let entry = entries().iter().find(|entry| coordinate(entry.from) == from && coordinate(entry.into) == into).expect("registered hop");
    let outcome = semio_framework_test_original_snapshot_owners::with_original_native(|control| (entry.run)(&IoPayload::Binary(pack), control)).map_err(|error| error.cause.message().to_string())?;
    let IoPayload::Binary(bytes) = outcome.value else { panic!("a snapshot pack is binary") };
    Ok((bytes, outcome.diagnostics.iter().map(|diagnostic| diagnostic.code.0.clone()).collect()))
}

fn drilled_cylinder() -> Process3dSnapshot {
    let case = &fixture()["drilledCylinder"];
    let (stock, drill) = (&case["stock"], &case["drill"]);
    let solid = WorkingSolid::Cylinder { radius: number(&stock["radius"]), height: number(&stock["height"]) };
    let pose = |value: &Value| Pose { position: triple(value), ..Pose::default() };
    let step = ProcessStep { id: drill["id"].as_str().unwrap().into(), label: drill["label"].as_str().unwrap().into(), input: "stock".into(), enabled: true, origin: None, measure: ProcessMeasure::Drill { radius: number(&drill["radius"]), depth: number(&drill["depth"]), pose: pose(&drill["position"]) } };
    let stock = Stock { solid, pose: pose(&stock["position"]), ..Stock::default() };
    snapshot::process_working_scene_to_snapshot(&ProcessWorkingScene { stock, steps: vec![step] }, Workshop::default())
}

fn mesh_of(pack: &[u8]) -> SemioMeshSnapshot {
    SemioMeshSnapshot::decode_pack(pack).expect("mesh pack")
}

/// 📐️ Volume by the divergence theorem and the axis-aligned box of every triangle of the mesh.
fn measure(mesh: &SemioMeshSnapshot) -> (f64, [f64; 3], [f64; 3]) {
    let (mut volume, mut min, mut max) = (0.0, [f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for primitive in mesh.meshes.iter().flat_map(|mesh| &mesh.primitives) {
        for triangle in primitive.indices.chunks_exact(3) {
            let [a, b, c] = std::array::from_fn(|corner| {
                let p = primitive.positions[triangle[corner] as usize];
                [p.x, p.y, p.z]
            });
            for point in [a, b, c] {
                min = std::array::from_fn(|axis| min[axis].min(point[axis]));
                max = std::array::from_fn(|axis| max[axis].max(point[axis]));
            }
            volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
        }
    }
    (volume, min, max)
}

fn kernel_volume(brep: &SemioBrepSnapshot) -> f64 {
    let WorkingSolid::ImportedSolid { brep_pack } = snapshot::pack_imported_brep(brep).expect("within budget") else { panic!("imported solid") };
    let mut kernel = Brep::new();
    let solid = snapshot::restore_imported_brep(&mut kernel, &brep_pack).expect("solid rebuilds");
    kernel.volume_sync(&solid).expect("volume")
}

#[track_caller]
fn assert_close(actual: [f64; 3], expected: [f64; 3], tolerance: f64) {
    assert!((0..3).all(|axis| (actual[axis] - expected[axis]).abs() <= tolerance), "{actual:?} != {expected:?}");
}

#[track_caller]
fn assert_drilled_cylinder_mesh(pack: &[u8]) {
    let case = &fixture()["drilledCylinder"];
    let (volume, min, max) = measure(&mesh_of(pack));
    let expected = number(&case["volume"]);
    assert!((volume - expected).abs() <= expected * 0.01, "{volume} != {expected}");
    assert_close(min, triple(&case["boundingBox"]["min"]), 2.0 * MESH_DEFLECTION);
    assert_close(max, triple(&case["boundingBox"]["max"]), 2.0 * MESH_DEFLECTION);
}

fn box_mesh(triangles: impl Fn([u32; 3]) -> [u32; 3], keep: usize) -> Vec<u8> {
    let case = &fixture()["box"];
    let (min, max) = (triple(&case["min"]), triple(&case["max"]));
    let corner = |x: usize, y: usize, z: usize| SemioPoint3 { x: [min[0], max[0]][x], y: [min[1], max[1]][y], z: [min[2], max[2]][z] };
    let positions = vec![corner(0, 0, 0), corner(1, 0, 0), corner(1, 1, 0), corner(0, 1, 0), corner(0, 0, 1), corner(1, 0, 1), corner(1, 1, 1), corner(0, 1, 1)];
    let indices = case["triangles"].as_array().unwrap().iter().take(keep).flat_map(|t| triangles(std::array::from_fn(|i| t[i].as_u64().unwrap() as u32))).collect();
    let primitive = SemioPrimitive { id: "p".into(), positions, indices, ..SemioPrimitive::default() };
    SemioMeshSnapshot { meshes: vec![SemioMesh { id: "m".into(), primitives: vec![primitive] }], ..SemioMeshSnapshot::default() }.encode_pack()
}

#[test]
fn drilled_cylinder_exports_exact_solid_with_volume_and_timeline_loss() {
    let (pack, codes) = hop(OWN, BREP, drilled_cylinder().encode_pack()).expect("export");
    assert_eq!(codes, ["process3d.hub.stock-identity", "process3d.hub.timeline"]);
    let brep = SemioBrepSnapshot::decode_pack(&pack).expect("brep pack");
    assert_eq!(brep.solids.len(), 1);
    let expected = number(&fixture()["drilledCylinder"]["volume"]);
    assert!((kernel_volume(&brep) - expected).abs() <= expected * 0.005, "{} != {expected}", kernel_volume(&brep));
}

#[test]
fn drilled_cylinder_exports_mesh_with_volume_and_bounding_box() {
    let (pack, codes) = hop(OWN, MESH, drilled_cylinder().encode_pack()).expect("export");
    assert_eq!(codes, ["process3d.hub.stock-identity", "process3d.hub.timeline", "process3d.hub.tessellation"]);
    assert_drilled_cylinder_mesh(&pack);
}

#[test]
fn brep_import_keeps_the_solid_as_stock() {
    let (brep, _) = hop(OWN, BREP, drilled_cylinder().encode_pack()).expect("export");
    let (document, codes) = hop(BREP, OWN, brep).expect("import");
    assert_eq!(codes, ["process3d.hub.no-process"]);
    let snapshot = Process3dSnapshot::decode_pack(&document).expect("document pack");
    assert!(matches!(snapshot.stock_payload.solid, WorkingSolid::ImportedSolid { .. }) && snapshot.step_payloads.is_empty());
    assert_drilled_cylinder_mesh(&hop(OWN, MESH, document).expect("mesh").0);
}

#[test]
fn mesh_import_round_trips_an_off_centre_box_and_turns_an_inward_surface() {
    let case = &fixture()["box"];
    for (mesh, expected_codes) in [
        (box_mesh(|t| t, 12), vec!["process3d.hub.faceted", "process3d.hub.no-process"]),
        (box_mesh(|[a, b, c]| [a, c, b], 12), vec!["process3d.hub.orientation", "process3d.hub.faceted", "process3d.hub.no-process"]),
    ] {
        let (document, codes) = hop(MESH, OWN, mesh).expect("import");
        assert_eq!(codes, expected_codes);
        let (volume, min, max) = measure(&mesh_of(&hop(OWN, MESH, document).expect("mesh").0));
        assert!((volume - number(&case["volume"])).abs() < 1.0e-6, "{volume}");
        assert_close(min, triple(&case["min"]), 1.0e-6);
        assert_close(max, triple(&case["max"]), 1.0e-6);
    }
}

#[test]
fn open_and_separate_surfaces_and_several_solids_are_refused() {
    assert!(hop(MESH, OWN, box_mesh(|t| t, 11)).unwrap_err().contains("not a closed"));
    let mut two = mesh_of(&box_mesh(|t| t, 12));
    let mut other = two.meshes[0].clone();
    other.primitives[0].positions.iter_mut().for_each(|p| p.x += 10.0);
    two.meshes.push(other);
    assert!(hop(MESH, OWN, two.encode_pack()).unwrap_err().contains("several separate bodies"));
    let mut solids = SemioBrepSnapshot::decode_pack(&hop(OWN, BREP, drilled_cylinder().encode_pack()).expect("export").0).expect("brep");
    let second = solids.solids[0].clone();
    solids.solids.push(second);
    assert!(hop(BREP, OWN, solids.encode_pack()).unwrap_err().contains("2 solids"));
}

#[test]
fn steps_export_as_flow_nodes_and_the_stock_loss_is_named() {
    let (pack, codes) = hop(OWN, FLOW, drilled_cylinder().encode_pack()).expect("export");
    assert_eq!(codes, ["process3d.hub.stock-identity", "process3d.hub.stock-geometry"]);
    let flow = SemioFlowSnapshot::decode_pack(&pack).expect("flow pack");
    assert_eq!(flow.nodes.iter().map(|node| (node.id.as_str(), node.kind.as_str(), node.label.as_str())).collect::<Vec<_>>(), [("bore", "drill", "Bore")]);
    assert!(flow.edges.is_empty());
    let param = |key: &str| flow.nodes[0].params.iter().find(|param| param.key == key).map(|param| param.value.clone());
    assert_eq!((param("radius"), param("depth"), param("posePositionX")), (Some("0.1".into()), Some("0.8".into()), Some("0.6".into())));
}

#[test]
fn entries_match_the_neutral_descriptor_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/📇️descriptor-parity.json")).expect("descriptor fixture");
    let split = |dialect: &Value| format!("{}@{}/{}", dialect["artifactKind"].as_str().unwrap(), dialect["standard"].as_str().unwrap(), dialect["subset"].as_str().unwrap());
    let expected: Vec<_> = fixture["entries"].as_array().unwrap().iter().map(|entry| (split(&entry["from"]), split(&entry["into"]), entry["fidelity"].as_str().unwrap().to_string(), entry["sniffs"].as_bool().unwrap())).collect();
    let actual: Vec<_> = entries().iter().map(|entry| (coordinate(entry.from), coordinate(entry.into), format!("{:?}", entry.fidelity), entry.sniff.is_some())).collect();
    assert_eq!(actual, expected);
}
