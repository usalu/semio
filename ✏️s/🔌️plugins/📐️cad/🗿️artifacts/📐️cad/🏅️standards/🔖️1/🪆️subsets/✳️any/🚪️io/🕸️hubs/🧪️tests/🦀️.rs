//! 🧪️ The hub edges run through their registered `IoEntry` rows with an off-origin cylinder, a solid with a curved face.

use super::*;
use semio_framework_test_original_snapshot_owners::with_original_native;
use pack::snapshot::ArtifactPack;

const RADIUS: f64 = 1.5;
const HEIGHT: f64 = 4.0;

fn row(from: &str, into: &str) -> &'static IoEntry {
    io_entries().iter().find(|entry| entry.from.subset.0 == from && entry.into.subset.0 == into).expect("registered row")
}

fn run(entry: &IoEntry, bytes: Vec<u8>) -> Vec<u8> {
    match with_original_native(|control| (entry.run)(&IoPayload::Binary(bytes), control)).expect("edge runs").value {
        IoPayload::Binary(bytes) => bytes,
        IoPayload::Text(_) => panic!("binary pack expected"),
    }
}

fn cylinder() -> SemioBrepSnapshot {
    let mut kernel = Brep::new();
    let local = kernel.cylinder_prim_sync(RADIUS, HEIGHT).expect("cylinder");
    let placed = kernel.translate(&local, [2.0, 3.0, 5.0]).expect("placement");
    kernel.retain(&HashSet::from([placed.0]));
    snapshot_from_body(kernel.representation())
}

#[test]
fn a_curved_solid_survives_brep_to_cad_to_brep_and_tessellates_to_its_volume() {
    let source = cylinder();
    let document = run(row("brep", "*"), source.encode_pack());
    let back = SemioBrepSnapshot::decode_pack(&run(row("*", "brep"), document.clone())).expect("brep pack");
    assert_eq!((back.solids.len(), back.faces.len()), (source.solids.len(), source.faces.len()));
    assert_eq!(back.solids[0].id, source.solids[0].id, "the solid keeps its name");

    let mesh = SemioMeshSnapshot::decode_pack(&run(row("*", "mesh"), document)).expect("mesh pack");
    let (mut low, mut high, mut volume) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3], 0.0);
    for primitive in mesh.meshes.iter().flat_map(|mesh| mesh.primitives.iter()) {
        for point in &primitive.positions {
            for (axis, value) in [point.x, point.y, point.z].into_iter().enumerate() {
                low[axis] = low[axis].min(value);
                high[axis] = high[axis].max(value);
            }
        }
        for triangle in primitive.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|corner| primitive.positions[triangle[corner] as usize]);
            volume += (a.x * (b.y * c.z - b.z * c.y) - a.y * (b.x * c.z - b.z * c.x) + a.z * (b.x * c.y - b.y * c.x)) / 6.0;
        }
    }
    let exact = std::f64::consts::PI * RADIUS * RADIUS * HEIGHT;
    assert!((volume.abs() - exact).abs() < exact * 0.1, "volume {volume} against {exact}");
    for (axis, (minimum, maximum)) in [(0.5, 3.5), (1.5, 4.5), (5.0, 9.0)].into_iter().enumerate() {
        assert!((low[axis] - minimum).abs() <= CAD_TESSELLATION_TOLERANCE + 1e-4, "axis {axis} low {}", low[axis]);
        assert!((high[axis] - maximum).abs() <= CAD_TESSELLATION_TOLERANCE + 1e-4, "axis {axis} high {}", high[axis]);
    }
}

#[test]
fn a_drawing_round_trips_exactly_through_the_cad_document() {
    let mut source = SemioDrawingSnapshot::default();
    source.layers.push(DrawLayer {
        id: "outline".into(),
        name: "outline".into(),
        visible: true,
        root: DrawNode::Group { transform: SemioTransform::identity(), children: vec![DrawNode::Path { segments: vec![PathSegment::MoveTo { to: SemioPoint2 { x: 1.0, y: 2.0 } }, PathSegment::LineTo { to: SemioPoint2 { x: 7.0, y: 3.0 } }], style: None }] },
    });
    let document = run(row("drawing", "*"), source.encode_pack());
    assert_eq!(SemioDrawingSnapshot::decode_pack(&run(row("*", "drawing"), document)).expect("drawing pack"), source);
}

#[test]
fn io_descriptors_match_the_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/📇️descriptor-parity.json")).expect("neutral IO fixture");
    let dialect = |value: Dialect| serde_json::json!({"artifactKind": value.artifact_kind, "standard": value.standard.0, "subset": value.subset.0});
    let entries: Vec<_> = io_entries().iter().map(|entry| serde_json::json!({"from": dialect(entry.from), "into": dialect(entry.into), "fidelity": format!("{:?}", entry.fidelity), "sniffs": entry.sniff.is_some()})).collect();
    assert_eq!(serde_json::json!(entries), fixture["entries"]);
}
