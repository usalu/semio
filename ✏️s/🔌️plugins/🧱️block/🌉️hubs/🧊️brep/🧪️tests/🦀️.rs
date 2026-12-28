use super::*;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepEdge, BrepFace, BrepLoop, BrepLoopEdge, BrepVertex};

#[test]
fn inline_source_and_encoded_event_obey_neutral_budget_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🧊️brep-inline/🔣️.json")).unwrap();
    assert_eq!(INLINE_SOURCE_MAX_DECODED_BYTES, fixture["maxDecodedBytes"].as_u64().unwrap() as usize);
    let limit = fixture["eventLimitBytes"].as_u64().unwrap() as usize;
    for case in fixture["cases"].as_array().unwrap() {
        let event = vec![0; case["eventBytes"].as_u64().unwrap() as usize];
        let result = admit_inline_source_and_event(case["base64"].as_str().unwrap(), &event, limit);
        match case["result"].as_str().unwrap() {
            "ok" => assert_eq!(result, Ok(case["decodedBytes"].as_u64().unwrap() as usize)),
            "source" => assert_eq!(result, Err(InlineAdmissionRefusal::Source)),
            "event" => assert_eq!(result, Err(InlineAdmissionRefusal::Event)),
            _ => panic!("unknown fixture result"),
        }
    }
}

fn polygon(key: &str) -> SemioBrepSnapshot {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    let points: Vec<SemioPoint3> = fixture[key].as_array().unwrap().iter().map(|value| SemioPoint3 { x: value[0].as_f64().unwrap(), y: value[1].as_f64().unwrap(), z: value[2].as_f64().unwrap() }).collect();
    let count = points.len();
    let mut snapshot = SemioBrepSnapshot::default();
    snapshot.vertices = points.iter().enumerate().map(|(index, point)| BrepVertex { id: format!("v{index}"), point: point.clone(), tol: 1e-6 }).collect();
    snapshot.edges = (0..count).map(|index| {
        let a = &points[index];
        let b = &points[(index + 1) % count];
        BrepEdge { id: format!("e{index}"), start_vertex: format!("v{index}"), end_vertex: format!("v{}", (index + 1) % count), curve: BrepCurve::Line { origin: a.clone(), direction: SemioPoint3 { x: b.x - a.x, y: b.y - a.y, z: b.z - a.z } }, tol: 1e-6 }
    }).collect();
    snapshot.loops = vec![BrepLoop { id: "loop".into(), edges: (0..count).map(|index| BrepLoopEdge { edge: format!("e{index}"), orientation: true }).collect() }];
    snapshot.faces = vec![BrepFace { id: "face".into(), outer_loop: "loop".into(), inner_loops: Vec::new(), surface: BrepSurface::Plane { origin: points[0].clone(), normal: SemioPoint3 { x: 0.0, y: 0.0, z: 1.0 } }, orientation: true, tol: 1e-6 }];
    snapshot
}

fn triangle() -> SemioBrepSnapshot { polygon("positions") }

#[test]
fn retains_source_and_explicit_metadata() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    let source = triangle();
    let admitted = admit(fixture["sourceId"].as_str().unwrap(), fixture["unit"].as_str().unwrap(), fixture["frame"].as_str().unwrap(), source.clone()).unwrap();
    assert_eq!(admitted.snapshot, source);
    assert_eq!((admitted.unit, admitted.frame), (Unit::Millimetre, Frame::ZUp));
}

#[test]
fn refuses_unknown_metadata_and_unsupported_or_broken_topology() {
    let source = triangle();
    assert_eq!(admit("   ", "m", "right-handed-z-up", source.clone()), Err(Refusal::SourceId));
    assert_eq!(admit("id", "inch", "right-handed-z-up", source.clone()), Err(Refusal::Unit));
    assert_eq!(admit("id", "m", "left-handed", source.clone()), Err(Refusal::Frame));
    assert_eq!(admit("id", "m", "right-handed-z-up", SemioBrepSnapshot::default()), Err(Refusal::Topology));
    let mut broken = source.clone();
    broken.edges[0].end_vertex = "missing".into();
    assert_eq!(admit("id", "m", "right-handed-z-up", broken), Err(Refusal::Topology));
    let mut off_line = source.clone();
    if let BrepCurve::Line { origin, .. } = &mut off_line.edges[0].curve { origin.z = 5.0; }
    assert_eq!(admit("id", "m", "right-handed-z-up", off_line), Err(Refusal::Topology));
    let mut curved = source;
    curved.edges[0].curve = BrepCurve::Circle { center: SemioPoint3 { x: 0.0, y: 0.0, z: 0.0 }, axis: SemioPoint3 { x: 0.0, y: 0.0, z: 1.0 }, radius: 1.0 };
    assert_eq!(admit("id", "m", "right-handed-z-up", curved), Err(Refusal::Topology));
}

#[test]
fn preview_is_budgeted_retains_source_and_converts_units_and_frame() {
    let source = triangle();
    let admitted = admit("triangle", "mm", "right-handed-z-up", source.clone()).unwrap();
    let mut job = PreviewJob::start(admitted).unwrap();
    let mut previous = 0;
    for _ in 0..1000 {
        let progress = job.step(1).unwrap();
        assert!(progress.done >= previous);
        previous = progress.done;
        if progress.phase == Phase::Complete { break; }
    }
    let preview = job.finish().unwrap();
    assert_eq!(preview.source.snapshot(), &source);
    assert_eq!(preview.approximation.unit, Unit::Millimetre);
    assert_eq!(preview.approximation.requested_deflection, 0.01);
    assert_eq!(preview.indices.len(), 3);
    for expected in [[0.0, 0.0, 0.0], [0.002, 0.0, 0.0], [0.0, 0.0, -0.001]] {
        assert!(preview.positions.iter().any(|point| point.iter().zip(expected).all(|(a,b)| (a-b).abs() < 1e-8)));
    }
}

#[test]
fn cancelling_prevents_preview_publication() {
    let admitted = admit("triangle", "m", "right-handed-z-up", triangle()).unwrap();
    let mut job = PreviewJob::start(admitted).unwrap();
    job.cancel();
    assert_eq!(job.step(1).unwrap().phase, Phase::Cancelled);
    assert_eq!(job.finish(), Err(Refusal::Cancelled));
}

#[test]
fn convex_quadrilateral_previews_and_concave_face_is_refused() {
    let source = polygon("squarePositions");
    let mut job = PreviewJob::start(admit("square", "m", "right-handed-z-up", source.clone()).unwrap()).unwrap();
    for _ in 0..1000 { if job.step(1).unwrap().phase == Phase::Complete { break; } }
    let preview = job.finish().unwrap();
    assert_eq!(preview.source.snapshot(), &source);
    assert_eq!(preview.indices.len(), 6);
    assert_eq!(admit("concave", "m", "right-handed-z-up", polygon("concavePositions")), Err(Refusal::Topology));
}

#[test]
fn admitted_semio_source_survives_its_native_pack_roundtrip() {
    use crate::pack::snapshot::ArtifactPack;
    let source = triangle();
    let bytes = source.encode_pack();
    let restored = SemioBrepSnapshot::decode_pack(&bytes).expect("source pack");
    let admitted = admit("triangle-source", "mm", "right-handed-z-up", restored).expect("admit restored source");
    assert_eq!(admitted.snapshot(), &source);
    assert_eq!((admitted.source_id(), admitted.unit(), admitted.frame()), ("triangle-source", Unit::Millimetre, Frame::ZUp));
}

#[cfg(feature = "mesh")]
#[test]
fn preview_glb_matches_the_fixture_in_an_independent_reader() {
    let source = triangle();
    let mut job = PreviewJob::start(admit("triangle", "mm", "right-handed-z-up", source.clone()).unwrap()).unwrap();
    for _ in 0..1000 { if job.step(1).unwrap().phase == Phase::Complete { break; } }
    let encoded = preview_glb(job.finish().unwrap()).expect("GLB");
    assert_eq!(encoded.source.snapshot(), &source);
    assert_eq!(encoded.approximation.unit, Unit::Millimetre);
    let document = gltf::Gltf::from_slice(&encoded.bytes).expect("independent GLB reader");
    let primitive = document.meshes().next().unwrap().primitives().next().unwrap();
    let positions: Vec<_> = primitive.reader(|buffer| match buffer.source() {
        gltf::buffer::Source::Bin => document.blob.as_deref(),
        gltf::buffer::Source::Uri(_) => None,
    }).read_positions().unwrap().collect();
    for expected in [[0.0, 0.0, 0.0], [0.002, 0.0, 0.0], [0.0, 0.0, -0.001]] {
        assert!(positions.iter().any(|point| point.iter().zip(expected).all(|(a,b)| (f64::from(*a)-b).abs() < 1e-8)));
    }
}

#[test]
fn disconnected_faces_preview_with_source_identity() {
    let mut source = triangle();
    let mut second = polygon("secondFacePositions");
    for vertex in &mut second.vertices { vertex.id = format!("second-{}", vertex.id); }
    for edge in &mut second.edges {
        edge.id = format!("second-{}", edge.id);
        edge.start_vertex = format!("second-{}", edge.start_vertex);
        edge.end_vertex = format!("second-{}", edge.end_vertex);
    }
    for ring in &mut second.loops {
        ring.id = format!("second-{}", ring.id);
        for edge in &mut ring.edges { edge.edge = format!("second-{}", edge.edge); }
    }
    for face in &mut second.faces { face.id = format!("second-{}", face.id); face.outer_loop = format!("second-{}", face.outer_loop); }
    source.vertices.extend(second.vertices);
    source.edges.extend(second.edges);
    source.loops.extend(second.loops);
    source.faces.extend(second.faces);
    let mut job = PreviewJob::start(admit("two-faces", "m", "right-handed-z-up", source.clone()).unwrap()).unwrap();
    let mut seen = Vec::new();
    for _ in 0..2000 {
        let progress = job.step(1).unwrap();
        if !seen.contains(&progress.face_index) { seen.push(progress.face_index); }
        if progress.phase == Phase::Complete { break; }
    }
    let preview = job.finish().unwrap();
    assert_eq!(preview.source.snapshot(), &source);
    assert_eq!(seen, vec![0, 1]);
    assert_eq!(preview.indices.len(), 6);
    assert!(preview.indices.iter().all(|index| (*index as usize) < preview.positions.len()));
    assert!(preview.positions.iter().any(|point| point[0] == 7.0 && point[1] == 1.0 && point[2] == -2.0));
    #[cfg(feature = "mesh")]
    {
        let encoded = preview_glb(preview).unwrap();
        let (document, buffers, _) = gltf::import_slice(&encoded.bytes).unwrap();
        let primitive = document.meshes().next().unwrap().primitives().next().unwrap();
        let points: Vec<_> = primitive.reader(|buffer| Some(&buffers[buffer.index()])).read_positions().unwrap().collect();
        assert!(points.iter().any(|point| point == &[7.0, 1.0, -2.0]));
    }
    let mut cancelled = PreviewJob::start(admit("two-faces", "m", "right-handed-z-up", source).unwrap()).unwrap();
    for _ in 0..2000 { if cancelled.step(1).unwrap().face_index == 1 { break; } }
    assert_eq!(cancelled.source_face_id(1), Some("second-face"));
    cancelled.cancel();
    assert_eq!(cancelled.step(1).unwrap().phase, Phase::Cancelled);
    assert_eq!(cancelled.finish(), Err(Refusal::Cancelled));
}

#[test]
fn kernel_failure_is_terminal_and_survives_finish() {
    let admitted = admit("triangle", "m", "right-handed-z-up", triangle()).unwrap();
    let mut job = PreviewJob::start(admitted).unwrap();
    job.body = semio_framework_3d_brep_representation::topology::Body::new();
    let error = (0..100).find_map(|_| job.step(1).err()).expect("missing native face is refused");
    assert_eq!(error, Refusal::Face { source_id: "face".into(), kind: FaceFailure::Kernel });
    assert_eq!(job.step(1), Err(error.clone()));
    job.cancel();
    assert_eq!(job.finish(), Err(error));
}

#[test]
fn cumulative_mesh_limits_reject_indices_and_overflow() {
    assert!(within_mesh_limits(MAX_PREVIEW_VERTICES - 1, 1, MAX_PREVIEW_INDICES - 3, 3));
    assert!(!within_mesh_limits(1, 1, MAX_PREVIEW_INDICES, 1));
    assert!(!within_mesh_limits(usize::MAX, 1, 0, 0));
    assert!(!within_mesh_limits(0, 0, usize::MAX, 1));
}

#[test]
fn adjacent_faces_keep_one_shared_source_edge() {
    let mut source = triangle();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    let point = &fixture["adjacent"]["vertices"][3];
    source.vertices.push(BrepVertex { id: "v3".into(), point: SemioPoint3 { x: point[0].as_f64().unwrap(), y: point[1].as_f64().unwrap(), z: point[2].as_f64().unwrap() }, tol: 1e-6 });
    for (id, from, to) in [("e3", 1, 3), ("e4", 3, 2)] {
        let a = &source.vertices[from].point;
        let b = &source.vertices[to].point;
        source.edges.push(BrepEdge { id: id.into(), start_vertex: format!("v{from}"), end_vertex: format!("v{to}"), curve: BrepCurve::Line { origin: a.clone(), direction: SemioPoint3 { x: b.x-a.x, y: b.y-a.y, z: b.z-a.z } }, tol: 1e-6 });
    }
    source.loops.push(BrepLoop { id: "adjacent-loop".into(), edges: vec![BrepLoopEdge { edge: "e3".into(), orientation: true }, BrepLoopEdge { edge: "e4".into(), orientation: true }, BrepLoopEdge { edge: "e1".into(), orientation: false }] });
    let mut face = source.faces[0].clone();
    face.id = "adjacent-face".into();
    face.outer_loop = "adjacent-loop".into();
    source.faces.push(face);
    let original = source.clone();
    let mut job = PreviewJob::start(admit("shared", "m", "right-handed-z-up", source.clone()).unwrap()).unwrap();
    assert_eq!(job.source_face_id(1), Some("adjacent-face"));
    for _ in 0..2000 { if job.step(1).unwrap().phase == Phase::Complete { break; } }
    let preview = job.finish().unwrap();
    assert_eq!(preview.source.snapshot(), &original);
    assert_eq!(preview.indices.len(), 6);
    assert_eq!(original.edges.iter().filter(|edge| edge.id == "e1").count(), 1);
    let mut reversed_face = source.clone();
    reversed_face.faces[1].orientation = false;
    assert_eq!(admit("bad-incidence", "m", "right-handed-z-up", reversed_face), Err(Refusal::Topology));
    let mut extra_face = source.faces[1].clone();
    extra_face.id = "third-face".into();
    extra_face.outer_loop = "third-loop".into();
    let mut extra_loop = source.loops[1].clone();
    extra_loop.id = "third-loop".into();
    source.faces.push(extra_face);
    source.loops.push(extra_loop);
    assert_eq!(admit("nonmanifold", "m", "right-handed-z-up", source), Err(Refusal::Topology));
}

#[test]
fn exact_source_pack_keeps_metadata_and_rejects_damaged_content() {
    let source = triangle();
    let admitted = admit("triangle-source", "mm", "right-handed-z-up", source.clone()).unwrap();
    let packed = pack_source(&admitted).unwrap();
    assert_eq!((packed.source_id.as_str(), packed.unit.as_str(), packed.frame.as_str()), ("triangle-source", "mm", "right-handed-z-up"));
    let value = semio_framework_value::ToValue::to_value(&packed);
    let decoded = <PackedBrepSource as semio_framework_value::FromValue>::from_value(value).unwrap();
    assert_eq!(decoded, packed);
    let wire_fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧊️brep-source-wire.json")).unwrap();
    let binary = source_to_binary(&admitted).unwrap();
    let prefix: Vec<u8> = wire_fixture["prefix"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    assert_eq!(&binary.bytes[..prefix.len()], prefix.as_slice());
    assert_eq!(&binary.bytes[13..13 + packed.source_id.len()], wire_fixture["sourceId"].as_str().unwrap().as_bytes());
    let reopened = source_from_binary(&binary, "triangle-source").unwrap();
    assert_eq!(reopened.snapshot(), &source);
    assert_eq!((reopened.unit(), reopened.frame()), (Unit::Millimetre, Frame::ZUp));
    assert_eq!(source_from_binary(&binary, "other"), Err(Refusal::SourceId));
    let mut broken_binary = binary.clone();
    broken_binary.bytes.push(0);
    assert_eq!(source_from_binary(&broken_binary, "triangle-source"), Err(Refusal::Encoding));
    broken_binary = binary.clone();
    broken_binary.bytes[6] = 0;
    assert_eq!(source_from_binary(&broken_binary, "triangle-source"), Err(Refusal::Frame));
    let restored = unpack_source(&decoded).unwrap();
    assert_eq!(restored.snapshot(), &source);
    assert_eq!((restored.unit(), restored.frame()), (Unit::Millimetre, Frame::ZUp));
    let mut wrong_frame = packed.clone();
    wrong_frame.frame = "unknown".into();
    assert_eq!(unpack_source(&wrong_frame), Err(Refusal::Frame));
    let mut broken = packed;
    broken.snapshot_pack.clear();
    assert_eq!(unpack_source(&broken), Err(Refusal::Encoding));
    broken.snapshot_pack = vec![0; MAX_SOURCE_PACK_BYTES + 1];
    assert_eq!(unpack_source(&broken), Err(Refusal::Encoding));
}

#[semio_framework_async_macros::async_test]
async fn owned_source_survives_archive_reopen_with_exact_identity() {
    use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef};
    let source = triangle();
    let admitted = admit("triangle-source", "mm", "right-handed-z-up", source.clone()).unwrap();
    let parent = ArtifactRef { artifact_id: "block-document".into(), dialect: ArtifactDialect { artifact_kind: "s.block".into(), standard: "1".into(), subset: "3d".into() } };
    let child = ArtifactRef { artifact_id: "triangle-source-artifact".into(), dialect: ArtifactDialect { artifact_kind: "s.stdio.binary".into(), standard: "raw".into(), subset: "*".into() } };
    let owner = BrepSourceOwner { parent: parent.clone(), slot: "representation-sources".into(), child_id: "triangle-source".into() };
    let envelope = write_source_member(&admitted, &child, &owner).await.unwrap();
    let archived = |value: &ArtifactRef| semio_os_channel::DocumentArchiveArtifactRef { artifact_id: value.artifact_id.clone(), artifact_kind: value.dialect.artifact_kind.clone(), standard: value.dialect.standard.clone(), subset: value.dialect.subset.clone() };
    let member = semio_os_channel::OwnedDocumentMemberPackEntry { ordinal: 0, reference: archived(&child), owner: semio_os_channel::DocumentArchiveOwnerRef { parent: archived(&parent), slot: owner.slot.clone(), child_id: owner.child_id.clone() }, envelope_pack: envelope };
    let archive = semio_os_channel::DocumentArchivePack { parent_pack: vec![1], parent_spr: Vec::new(), members: vec![member] };
    let wire = semio_os_channel::encode_document_archive_bytes(&archive).unwrap();
    let reopened = semio_os_channel::decode_document_archive_bytes(&wire).await.unwrap();
    let retained = reopen_archived_source(&reopened.members[0], &child, &owner, "triangle-source").await.unwrap();
    assert_eq!(retained.snapshot(), &source);
    assert_eq!((retained.unit(), retained.frame()), (Unit::Millimetre, Frame::ZUp));
    let mut wrong_outer = reopened.members[0].clone();
    wrong_outer.reference.standard = "wrong".into();
    assert_eq!(reopen_archived_source(&wrong_outer, &child, &owner, "triangle-source").await, Err(Refusal::Encoding));
    let mut wrong_owner = owner.clone();
    wrong_owner.child_id = "other".into();
    assert_eq!(reopen_source_member(&reopened.members[0].envelope_pack, &child, &wrong_owner, "triangle-source").await, Err(Refusal::Encoding));
    assert_eq!(reopen_source_member(&reopened.members[0].envelope_pack, &child, &owner, "other").await, Err(Refusal::SourceId));
}

fn planar_solid_fixture(vertex_field: &str) -> (serde_json::Value, SemioBrepSnapshot) {
    use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepCoedge, BrepShell, BrepShellFace, BrepSolid, BrepSolidShell};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json")).unwrap();
    let topology = &fixture["topology"];
    let mut snapshot = SemioBrepSnapshot::default();
    let point = |xyz: [f64; 3]| SemioPoint3 { x: xyz[0], y: xyz[1], z: xyz[2] };
    let vertices: Vec<[f64; 3]> = serde_json::from_value(topology[vertex_field].clone()).unwrap();
    snapshot.vertices = vertices.iter().enumerate().map(|(index, xyz)| BrepVertex {
        id: format!("vertex-{index}"), point: point(*xyz), tol: 1e-6,
    }).collect();
    let mut edges = HashMap::new();
    for face in topology["faces"].as_array().unwrap() {
        let face_id = face["id"].as_str().unwrap();
        let indices: [usize; 3] = serde_json::from_value(face["vertices"].clone()).unwrap();
        let loop_id = format!("{face_id}-loop");
        let mut ring = Vec::new();
        for index in 0..indices.len() {
            let from = indices[index];
            let to = indices[(index + 1) % indices.len()];
            let start = from.min(to);
            let end = from.max(to);
            let edge = edges.entry((start, end)).or_insert_with(|| {
                let id = format!("edge-{start}-{end}");
                snapshot.edges.push(BrepEdge {
                    id: id.clone(), start_vertex: format!("vertex-{start}"), end_vertex: format!("vertex-{end}"),
                    curve: BrepCurve::Line { origin: point(vertices[start]), direction: point(std::array::from_fn(|axis| vertices[end][axis] - vertices[start][axis])) }, tol: 1e-6,
                });
                id
            });
            ring.push(BrepLoopEdge { edge: edge.clone(), orientation: from == start });
            let id = |offset| format!("{face_id}-coedge-{}", (index + offset) % indices.len());
            snapshot.coedges.push(BrepCoedge {
                id: id(0), edge: edge.clone(), forward: from == start, loop_id: loop_id.clone(),
                next: id(1), prev: id(indices.len() - 1), ..Default::default()
            });
        }
        snapshot.loops.push(BrepLoop { id: loop_id.clone(), edges: ring });
        let [a, b, c] = indices.map(|index| vertices[index]);
        let ab: [f64; 3] = std::array::from_fn(|axis| b[axis] - a[axis]);
        let ac: [f64; 3] = std::array::from_fn(|axis| c[axis] - a[axis]);
        let normal = std::array::from_fn(|axis| ab[(axis + 1) % 3] * ac[(axis + 2) % 3] - ab[(axis + 2) % 3] * ac[(axis + 1) % 3]);
        snapshot.faces.push(BrepFace {
            id: face_id.into(), outer_loop: loop_id, inner_loops: Vec::new(),
            surface: BrepSurface::Plane { origin: point(a), normal: point(normal) }, orientation: true, tol: 1e-6,
        });
    }
    let shell_id = topology["shellId"].as_str().unwrap();
    snapshot.shells.push(BrepShell {
        id: shell_id.into(), faces: snapshot.faces.iter().map(|face| BrepShellFace { face: face.id.clone(), orientation: true }).collect(),
    });
    snapshot.solids.push(BrepSolid {
        id: topology["solidId"].as_str().unwrap().into(), shells: vec![BrepSolidShell { shell: shell_id.into(), is_void: false }],
    });
    (fixture, snapshot)
}

#[test]
fn native_planar_producer_preserves_inline_pack_and_carrier() {
    let (fixture, snapshot) = planar_solid_fixture("vertices");
    let source_id = fixture["sourceId"].as_str().unwrap();
    let admitted = admit(source_id, "mm", "right-handed-z-up", snapshot.clone()).unwrap();
    let packed = pack_source(&admitted).unwrap();
    assert!(!packed.snapshot_pack.is_empty());
    assert!(packed.snapshot_pack.len() <= INLINE_SOURCE_MAX_DECODED_BYTES);
    let carrier = source_to_binary(&admitted).unwrap();
    assert_eq!(&carrier.bytes[..7], b"SBRP\x01\x02\x02");
    let id_len = u16::from_le_bytes([carrier.bytes[7], carrier.bytes[8]]) as usize;
    let pack_len = u32::from_le_bytes([carrier.bytes[9], carrier.bytes[10], carrier.bytes[11], carrier.bytes[12]]) as usize;
    assert_eq!(&carrier.bytes[13..13 + id_len], source_id.as_bytes());
    assert_eq!(pack_len, packed.snapshot_pack.len());
    assert_eq!(&carrier.bytes[13 + id_len..], packed.snapshot_pack.as_slice());
    assert_eq!(source_from_binary(&carrier, source_id).unwrap().snapshot(), &snapshot);
}

#[test]
fn planar_solid_preserves_native_topology_and_previews_its_frame() {
    let (fixture, source) = planar_solid_fixture("vertices");
    let source_id = fixture["sourceId"].as_str().unwrap();
    let unit = fixture["unit"].as_str().unwrap();
    let frame = fixture["frame"].as_str().unwrap();
    let admitted = admit(source_id, unit, frame, source.clone()).unwrap();
    let packed = pack_source(&admitted).unwrap();
    let reopened = unpack_source(&packed).unwrap();
    assert_eq!(reopened.snapshot(), &source);
    let mut job = PreviewJob::start(reopened).unwrap();
    for (index, id) in fixture["expected"]["faceIds"].as_array().unwrap().iter().enumerate() {
        assert_eq!(job.source_face_id(index), id.as_str());
    }
    for _ in 0..4_096 {
        if job.step(2).unwrap().phase == Phase::Complete { break; }
    }
    let preview = job.finish().unwrap();
    assert_eq!(preview.indices().len(), source.faces.len() * 3);
    let expected: Vec<[f64; 3]> = serde_json::from_value(fixture["expected"]["previewVerticesMetresYUp"].clone()).unwrap();
    assert!(preview.positions().iter().all(|point| expected.iter().any(|target| {
        point.iter().zip(target).all(|(value, target)| (value - target).abs() < 1e-8)
    })));
}

#[test]
fn planar_solid_refuses_wrong_incidence_and_partial_coedge_cycles() {
    let (_, source) = planar_solid_fixture("vertices");
    let refuse = |input| assert_eq!(admit("source", "mm", "right-handed-z-up", input), Err(Refusal::Topology));
    let mut wrong_orientation = source.clone();
    wrong_orientation.faces[0].orientation = false;
    refuse(wrong_orientation);
    let mut omitted_face = source.clone();
    omitted_face.shells[0].faces.pop();
    refuse(omitted_face);
    let mut partial_cycle = source.clone();
    partial_cycle.coedges.pop();
    refuse(partial_cycle);
    let mut wrong_next = source.clone();
    wrong_next.coedges[0].next = wrong_next.coedges[0].id.clone();
    refuse(wrong_next);
    let mut trim_off_edge = source.clone();
    let trim = &mut trim_off_edge.coedges[0];
    trim.pcurve = Some(semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::BrepCurve2::Line {
        origin: semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2 { x: 100.0, y: 200.0 },
        direction: semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2 { x: 1.0, y: 0.0 },
    });
    trim.prange = (0.0, 1.0);
    refuse(trim_off_edge);
    let (_, coplanar) = planar_solid_fixture("coplanarVertices");
    refuse(coplanar);
    let mut void_only = source;
    void_only.solids[0].shells[0].is_void = true;
    refuse(void_only);
}

#[test]
fn bounded_label_plan_matches_native_conversion_and_cancels() {
    use super::bounded_labels::{LabelPlan,LabelWork,MAX_STEP_WORK};
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedCloneProgress,RetainedWorkOutcome,RetainedWorkPoll};
    for snapshot in [triangle(),planar_solid_fixture("vertices").1] {
        let (body,_) = body_from_snapshot_with_face_ids(&snapshot).unwrap();
        let expected:Vec<u64> = body.vertices.iter().map(|(_,x)|x.label.0).chain(body.edges.iter().map(|(_,x)|x.label.0)).chain(body.faces.iter().map(|(_,x)|x.label.0)).chain(body.shells.iter().map(|(_,x)|x.label.0)).chain(body.solids.iter().map(|(_,x)|x.label.0)).collect();
        let mut job=LabelWork::start(&snapshot,7).unwrap();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:std::mem::size_of::<LabelPlan>(),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
        let mut wallet=AuthoringWallet::new(grant,1_000_000);
        let(turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=job.step(&snapshot,8,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
        assert!(turn.result.is_err());assert!(!job.ready());
        let mut turns=0;
        while !job.ready(){
            let (turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=job.step(&snapshot,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
            assert!(turn.work<=u128::from(MAX_STEP_WORK));let receipt=turn.result.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();turns+=1;assert!(turns<10_000);
        }
        let mut result=None;
        let denied=RetainedCloneGrant{maximum_copy_bytes:std::mem::size_of::<LabelPlan>()-1,..grant};
        let(turn,_)=wallet.run_settled(denied,1,|effect|{let result=job.take(&mut result,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
        assert_eq!(turn.result.unwrap(),RetainedCloneProgress::default());assert!(result.is_none());assert!(job.ready());
        let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=job.take(&mut result,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
        wallet.post(turn.result.unwrap()).unwrap();let plan=result.take().unwrap();assert!(plan.matches(&snapshot,7));assert!(!plan.matches(&snapshot,8));assert_eq!(plan.labels(),expected.as_slice());assert_eq!(plan.next_label(),body.labels.next());
        let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=job.take(&mut result,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());assert!(result.is_none());
        let mut cancelled=LabelWork::start(&snapshot,7).unwrap();cancelled.cancel();let mut absent=None;
        let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=cancelled.take(&mut absent,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
        assert!(turn.result.is_err());assert!(absent.is_none());
    }
}

#[test]
fn bounded_label_plan_refuses_pcurve_before_building_topology() {
    use super::bounded_labels::{LabelWork,MAX_STEP_WORK};
    use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::BrepCurve2;
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
    let (_,mut snapshot)=planar_solid_fixture("vertices");
    snapshot.coedges[0].pcurve=Some(BrepCurve2::Line{origin:Default::default(),direction:Default::default()});
    let mut job=LabelWork::start(&snapshot,1).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:8,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
    let mut wallet=AuthoringWallet::new(grant,MAX_STEP_WORK);
    let(turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=job.step(&snapshot,1,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
    assert!(turn.result.is_err());assert!(!job.ready());
}

#[test]
fn bounded_label_plan_preserves_numeric_and_duplicate_identities() {
    use super::bounded_labels::{LabelPlan,LabelWork,MAX_STEP_WORK};
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🏷️labels.json")).unwrap();
    let ids=fixture["ids"].as_array().unwrap();let mut snapshot=triangle();snapshot.edges.truncate(2);
    snapshot.next_label=fixture["nextLabel"].as_u64().unwrap();
    for (row,id) in snapshot.vertices.iter_mut().zip(&ids[..3]){row.id=id.as_str().unwrap().into()}
    for (row,id) in snapshot.edges.iter_mut().zip(&ids[3..5]){row.id=id.as_str().unwrap().into()}
    snapshot.faces[0].id=ids[5].as_str().unwrap().into();
    let mut job=LabelWork::start(&snapshot,1).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:std::mem::size_of::<LabelPlan>(),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
    let mut wallet=AuthoringWallet::new(grant,1_000_000);
    for _ in 0..10_000{if job.ready(){break}let(turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=job.step(&snapshot,1,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();}
    assert!(job.ready());let mut output=None;
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=job.take(&mut output,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();
    let output=output.unwrap();let expected:Vec<u64>=serde_json::from_value(fixture["labels"].clone()).unwrap();assert_eq!(output.labels(),expected.as_slice());assert_eq!(output.next_label(),fixture["next"].as_u64().unwrap());
}

#[test]
fn bounded_ring_census_preserves_source_uses_and_cancellation(){
 use super::bounded_ring_census::{RingCensus,RingPlan,CENSUS_WORK};
 use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let (_,snapshot)=planar_solid_fixture("vertices");
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:std::mem::size_of::<RingPlan>(),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
 let mut wallet=AuthoringWallet::new(grant,1<<30);let mut work=RingCensus::start(&snapshot,4).unwrap();
 let(turn,_)=wallet.run_settled(grant,0,|effect|{let result=work.step(&snapshot,4,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert_eq!(turn.result.unwrap(),Default::default());
 for _ in 0..138{let(turn,_)=wallet.run_settled(grant,CENSUS_WORK,|effect|{let result=work.step(&snapshot,4,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let receipt=turn.result.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();}assert!(work.ready());
 let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(&snapshot,4,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(plan,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let plan=plan.unwrap();
 assert!(plan.matches(&snapshot,4));assert!(!plan.matches(&snapshot,5));for (i,item) in plan.uses().iter().enumerate(){let item=item.unwrap();let row=&snapshot.coedges[i];assert_eq!(item.source as usize,i);assert_eq!(snapshot.edges[item.edge as usize].id,row.edge);assert_eq!(snapshot.loops[item.ring as usize].id,row.loop_id);assert_eq!(snapshot.coedges[item.next as usize].id,row.next);assert_eq!(snapshot.coedges[item.prev as usize].id,row.prev);let mate=&snapshot.coedges[item.mate as usize];assert_eq!(mate.edge,row.edge);assert_ne!(mate.forward,row.forward);}
 for count in [0,1,29,30,31,60,137,138]{let mut work=RingCensus::start(&snapshot,4).unwrap();for _ in 0..count{let(turn,_)=wallet.run_settled(grant,CENSUS_WORK,|effect|{let result=work.step(&snapshot,4,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();}work.cancel();let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(&snapshot,4,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());}
 let mut broken=snapshot.clone();broken.coedges[0].next="missing".into();let mut work=RingCensus::start(&broken,5).unwrap();let mut refused=false;for _ in 0..138{let(turn,_)=wallet.run_settled(grant,CENSUS_WORK,|effect|{let result=work.step(&broken,5,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();match turn.result{Ok(progress)=>wallet.post(progress).unwrap(),Err(_)=>{refused=true;break}}}assert!(refused);
}

fn direct_test_retire<T:semio_framework_value::RetireOwned>(mut owner:semio_framework_value::retirement::controlled::ControlledRetirement<T>){
 use semio_framework_value::{AuthoringWallet,RetainedCloneGrant};let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);
 for _ in 0..100_000{if owner.terminal_is_empty(){return}let body=owner.next_demand(0).unwrap().copy_bytes;let(turn,_)=wallet.run_settled(grant,1<<20,|effect|owner.step(body,effect)).unwrap().unwrap();let receipt=turn.result.unwrap();assert!(receipt.progress().fits(grant));wallet.post(receipt.progress()).unwrap()}panic!("direct owner retirement stalled")
}
fn direct_source_plans(source:&SemioBrepSnapshot,revision:u64)->(super::bounded_labels::LabelPlan,super::bounded_ring_census::RingPlan){
 use super::bounded_labels::{LabelPlan,LabelWork,MAX_STEP_WORK};use super::bounded_ring_census::{RingCensus,CENSUS_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);let mut labels=LabelWork::start(source,revision).unwrap();
 for _ in 0..10_000{if labels.ready(){break}let(turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=labels.step(source,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}assert!(labels.ready());let mut output:Option<LabelPlan>=None;
 let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=labels.take(&mut output,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();direct_test_retire(semio_framework_value::retirement::controlled::ControlledRetirement::new(labels).unwrap_or_else(|_|panic!("direct labels retirement")));let mut ring=RingCensus::start(source,revision).unwrap();
 for _ in 0..138{let(turn,_)=wallet.run_settled(grant,CENSUS_WORK,|effect|{let result=ring.step(source,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}assert!(ring.ready());
 let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=ring.take(source,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(plan,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();(output.unwrap(),plan.unwrap())
}
fn direct_triangle_plan(source:&SemioBrepSnapshot,revision:u64)->super::bounded_direct_glb::TrianglePlan{
 use super::bounded_direct_glb::{TriangleWork,PLAN_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);let(l,r)=direct_source_plans(source,revision);let(mut labels,mut ring)=(Some(l),Some(r));
 let(turn,_)=wallet.run_settled(grant,PLAN_WORK,|effect|{let result=TriangleWork::start(source,revision,Unit::Millimetre,Frame::ZUp,&mut labels,&mut ring,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.unwrap();
 for _ in 0..8{let(turn,_)=wallet.run_settled(grant,PLAN_WORK,|effect|{let result=work.step(source,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}assert!(work.ready(source,revision));
 let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(source,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(plan,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();direct_test_retire(work.detach_retirement());plan.unwrap()
}
#[test]
fn funded_direct_tetra_glb_preserves_winding_and_cancels(){
 use super::bounded_direct_glb::{DirectGlb,GLB_FRAME_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let (fixture,snapshot)=planar_solid_fixture("vertices");let original=snapshot.clone();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);
 use crate::pack::snapshot::ArtifactPack;
 let carrier = super::encode_source_carrier("original-tetra", Unit::Millimetre, Frame::ZUp, &snapshot.encode_pack()).unwrap();
 let moved = carrier.clone();
 let mut plan=Some(direct_triangle_plan(&snapshot,7));let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};let(turn,_)=wallet.run_settled(denied,GLB_FRAME_WORK,|effect|{let result=DirectGlb::start(&snapshot,7,&carrier,&mut plan,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.unwrap().0.is_none());assert!(plan.is_some());
 let(turn,_)=wallet.run_settled(grant,GLB_FRAME_WORK,|effect|{let result=DirectGlb::start(&snapshot,7,&carrier,&mut plan,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(job,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut job=job.unwrap();assert!(plan.is_none());
 assert!(job.demand(&snapshot,7,&moved).is_err());
 for _ in 0..192{if job.ready(){break}let(d,work)=job.demand(&snapshot,7,&carrier).unwrap();assert!(d.copy_bytes<=grant.maximum_copy_bytes);let(turn,_)=wallet.run_settled(grant,work.max(GLB_FRAME_WORK),|effect|{let result=job.step(&snapshot,7,&carrier,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let receipt=turn.result.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap()}assert!(job.ready());
 let(turn,_)=wallet.run_settled(grant,GLB_FRAME_WORK,|effect|{let result=job.take(&snapshot,7,&carrier,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(output,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let output=output.unwrap();let gltf=gltf::Gltf::from_slice(&output).unwrap();
 let json_len = u32::from_le_bytes(output[12..16].try_into().unwrap()) as usize;
 let json: serde_json::Value = serde_json::from_slice(&output[20..20+json_len]).unwrap();
 let view = json["extensions"]["SEMIO_brep"]["bufferView"].as_u64().unwrap() as usize;
 let start = json["bufferViews"][view]["byteOffset"].as_u64().unwrap() as usize;
 let length = json["bufferViews"][view]["byteLength"].as_u64().unwrap() as usize;
 let recovered = &gltf.blob.as_ref().unwrap()[start..start+length];
 assert_eq!(recovered, carrier);
 let restored = super::parse_source_carrier(recovered).unwrap();
 assert_eq!(restored.claimed_source_id, "original-tetra");
 assert_eq!(SemioBrepSnapshot::decode_pack(restored.pack).unwrap(), snapshot);
let primitive=gltf.meshes().next().unwrap().primitives().next().unwrap();let reader=primitive.reader(|buffer|match buffer.source(){gltf::buffer::Source::Bin=>gltf.blob.as_deref(),gltf::buffer::Source::Uri(_)=>None});
 let points:Vec<[f32;3]>=reader.read_positions().unwrap().collect();let normals:Vec<[f32;3]>=reader.read_normals().unwrap().collect();let indices:Vec<u32>=reader.read_indices().unwrap().into_u32().collect();assert_eq!((points.len(),indices.len()),(12,12));
 let expected:Vec<[f64;3]>=serde_json::from_value(fixture["expected"]["previewVerticesMetresYUp"].clone()).unwrap();for target in expected{assert!(points.iter().any(|point|(0..3).all(|axis|(f64::from(point[axis])-target[axis]).abs()<1e-8)))}
 for tri in indices.chunks_exact(3){let [a,b,c]=[tri[0],tri[1],tri[2]].map(|i|points[i as usize]);let u=[b[0]-a[0],b[1]-a[1],b[2]-a[2]];let v=[c[0]-a[0],c[1]-a[1],c[2]-a[2]];let cross=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];assert!((0..3).map(|i|cross[i]*normals[tri[0] as usize][i]).sum::<f32>()>0.0)}assert_eq!(snapshot,original);direct_test_retire(semio_framework_value::retirement::controlled::ControlledRetirement::new(output).unwrap_or_else(|_|panic!("GLB retirement")));direct_test_retire(job.detach_retirement());
 let mut plan=Some(direct_triangle_plan(&snapshot,7));let(turn,_)=wallet.run_settled(grant,GLB_FRAME_WORK,|effect|{let result=DirectGlb::start(&snapshot,7,&carrier,&mut plan,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(job,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut job=job.unwrap();for _ in 0..30{let(_,work)=job.demand(&snapshot,7,&carrier).unwrap();let(turn,_)=wallet.run_settled(grant,work,|effect|{let result=job.step(&snapshot,7,&carrier,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}job.cancel();let(turn,_)=wallet.run_settled(grant,GLB_FRAME_WORK,|effect|{let result=job.take(&snapshot,7,&carrier,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());direct_test_retire(job.detach_retirement());
}
#[test]
fn funded_direct_tetra_refuses_curved_edge(){
 use super::bounded_direct_glb::{TriangleWork,PLAN_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};let(_,mut snapshot)=planar_solid_fixture("vertices");snapshot.edges[0].curve=BrepCurve::Circle{center:SemioPoint3{x:0.0,y:0.0,z:0.0},axis:SemioPoint3{x:0.0,y:0.0,z:1.0},radius:1.0};let(l,r)=direct_source_plans(&snapshot,9);let(mut labels,mut ring)=(Some(l),Some(r));let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);
 let(turn,_)=wallet.run_settled(grant,PLAN_WORK,|effect|{let result=TriangleWork::start(&snapshot,9,Unit::Millimetre,Frame::ZUp,&mut labels,&mut ring,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.unwrap();for _ in 0..4{let(turn,_)=wallet.run_settled(grant,PLAN_WORK,|effect|{let result=work.step(&snapshot,9,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}let(turn,_)=wallet.run_settled(grant,PLAN_WORK,|effect|{let result=work.step(&snapshot,9,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());assert!(!work.ready(&snapshot,9));direct_test_retire(work.detach_retirement());
}
#[test]
fn funded_direct_tetra_refuses_trim_before_output(){
 use super::bounded_labels::{LabelWork,MAX_STEP_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};let(_,mut snapshot)=planar_solid_fixture("vertices");snapshot.coedges[0].pcurve=Some(semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::BrepCurve2::Line{origin:semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2{x:0.0,y:0.0},direction:semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2{x:1.0,y:0.0}});let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);let mut work=LabelWork::start(&snapshot,9).unwrap();
 let(turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=work.step(&snapshot,9,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());assert!(!work.ready());direct_test_retire(semio_framework_value::retirement::controlled::ControlledRetirement::new(work).unwrap_or_else(|_|panic!("trim refusal retirement")));
}

#[test]
fn inline_carrier_preserves_real_pack_and_rejects_malformed_envelopes() {
    let pack = include_bytes!("../../../../\u{1f5c4}\uFE0Fstdio/\u{1f5ff}\uFE0Fartifacts/\u{1f9ff}\uFE0Fsemio/\u{1f3c5}\uFE0Fstandards/\u{1f516}\uFE0Fv1/\u{1fa86}\uFE0Fsubsets/\u{1f9ca}\uFE0Fbrep/\u{1f5bc}\uFE0Fassets/\u{1f9ca}\uFE0Fsolid/\u{1f392}\uFE0F.pack.semio");
    let id = b"cad-source-revision-2";
    let mut carrier = b"SBRP\x01\x02\x02".to_vec();
    carrier.extend_from_slice(&(id.len() as u16).to_le_bytes());
    carrier.extend_from_slice(&(pack.len() as u32).to_le_bytes());
    carrier.extend_from_slice(id); carrier.extend_from_slice(pack);
    let parsed = parse_inline_carrier(&carrier).unwrap();
    assert_eq!(parsed.claimed_source_id, "cad-source-revision-2");
    assert_eq!(parsed.unit, Unit::Millimetre); assert_eq!(parsed.frame, Frame::ZUp); assert_eq!(parsed.pack, pack);
    assert!(parse_inline_carrier(&carrier[..carrier.len()-1]).is_err());
    let mut bad = carrier.clone(); bad.push(0); assert!(parse_inline_carrier(&bad).is_err());
    let mut bad = carrier.clone(); bad[5] = 3; assert!(parse_inline_carrier(&bad).is_err());
    let mut bad = carrier.clone(); bad[13] = 0xff; assert!(parse_inline_carrier(&bad).is_err());
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:8192,maximum_capacity_bytes:8192,maximum_release_bytes:8192,maximum_depth:8};let mut wallet=AuthoringWallet::new(grant,1<<20);
    let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};let(turn,_)=wallet.run_settled(denied,1,|effect|{let result=ClaimCapture::start(&carrier,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.unwrap().0.is_none());
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=ClaimCapture::start(&carrier,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,progress)=turn.result.unwrap();wallet.post(progress).unwrap();let mut work=work.unwrap();
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.step(&carrier,8,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());
    while !work.ready(){let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.step(&carrier,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(claim,progress)=turn.result.unwrap();wallet.post(progress).unwrap();let claim=claim.unwrap();assert_eq!(claim.source_id(),"cad-source-revision-2");assert_eq!(&carrier[claim.pack_offset..],pack);
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=ClaimCapture::start(&carrier,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,progress)=turn.result.unwrap();wallet.post(progress).unwrap();let mut cancelled=work.unwrap();cancelled.cancel();assert!(!cancelled.ready());let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=cancelled.take(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());
    let unicode="\u{1f600}".repeat(256);let mut wide=b"SBRP\x01\x02\x02".to_vec();wide.extend_from_slice(&(unicode.len() as u16).to_le_bytes());wide.extend_from_slice(&(pack.len() as u32).to_le_bytes());wide.extend_from_slice(unicode.as_bytes());wide.extend_from_slice(pack);
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=ClaimCapture::start(&wide,9,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,progress)=turn.result.unwrap();wallet.post(progress).unwrap();let mut work=work.unwrap();
    while !work.ready(){let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.step(&wide,9,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(claim,progress)=turn.result.unwrap();wallet.post(progress).unwrap();assert_eq!(claim.unwrap().source_id(),unicode);
}

#[test]
fn native_planar_producer_yields_exact_bounded_carrier() {
    let (fixture, snapshot) = planar_solid_fixture("vertices");
    let source_id = fixture["sourceId"].as_str().unwrap();
    let source = admit(source_id, "mm", "right-handed-z-up", snapshot.clone()).unwrap();
    let packed = pack_source(&source).unwrap();
    assert!(!packed.snapshot_pack.is_empty());
    assert!(packed.snapshot_pack.len() <= INLINE_SOURCE_MAX_DECODED_BYTES, "actual native Pack must fit the inline profile");
    let carrier = source_to_binary(&source).unwrap();
    let parsed = parse_inline_carrier(&carrier.bytes).unwrap();
    assert_eq!(parsed.claimed_source_id, source_id);
    assert_eq!(parsed.unit, Unit::Millimetre); assert_eq!(parsed.frame, Frame::ZUp);
    assert_eq!(parsed.pack, packed.snapshot_pack);
    assert_eq!(unpack_source(&packed).unwrap().snapshot(), &snapshot);
    assert_eq!(source_from_binary(&carrier, source_id).unwrap().snapshot(), &snapshot);
}
