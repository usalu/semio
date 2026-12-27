use super::*;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepEdge, BrepFace, BrepLoop, BrepLoopEdge, BrepVertex};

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
