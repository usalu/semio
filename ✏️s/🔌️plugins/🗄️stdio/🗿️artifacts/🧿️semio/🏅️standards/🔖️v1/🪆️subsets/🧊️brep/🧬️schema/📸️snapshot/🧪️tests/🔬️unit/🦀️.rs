use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use crate::schema::snapshot::*;

/// 🧱️ A small but fully-populated, self-referentially-consistent b-rep: one triangular face
/// bounding one shell bounding one solid. Reused by the codec_retention_law test below.
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn populated_snapshot() -> SemioBrepSnapshot {
    let mut s = SemioBrepSnapshot::default();
    s.vertices = vec![
        BrepVertex { id: "v1".into(), point: SemioPoint3 { x: 0.0, y: 0.0, z: 0.0 }, tol: 1e-7 },
        BrepVertex { id: "v2".into(), point: SemioPoint3 { x: 4.0, y: 0.0, z: 0.0 }, tol: 1e-7 },
        BrepVertex { id: "v3".into(), point: SemioPoint3 { x: 4.0, y: 3.0, z: 0.0 }, tol: 1e-7 },
    ];
    s.edges = vec![
        BrepEdge { id: "e1".into(), start_vertex: "v1".into(), end_vertex: "v2".into(), curve: BrepCurve::Line { origin: s.vertices[0].point, direction: SemioPoint3 { x: 1.0, y: 0.0, z: 0.0 } }, tol: 1e-7 },
        BrepEdge { id: "e2".into(), start_vertex: "v2".into(), end_vertex: "v3".into(), curve: BrepCurve::Line { origin: s.vertices[1].point, direction: SemioPoint3 { x: 0.0, y: 1.0, z: 0.0 } }, tol: 1e-7 },
        BrepEdge {
            id: "e3".into(),
            start_vertex: "v3".into(),
            end_vertex: "v1".into(),
            curve: BrepCurve::Nurbs { control_points: vec![s.vertices[2].point, s.vertices[0].point], weights: vec![1.0, 1.0], degree: 1, knots: vec![0.0, 0.0, 1.0, 1.0] },
            tol: 1e-7,
        },
    ];
    s.loops = vec![BrepLoop { id: "l1".into(), edges: vec![BrepLoopEdge { edge: "e1".into(), orientation: true }, BrepLoopEdge { edge: "e2".into(), orientation: true }, BrepLoopEdge { edge: "e3".into(), orientation: true }] }];
    s.coedges = vec![
        BrepCoedge { id: "co1".into(), edge: "e1".into(), forward: true, pcurve: None, prange: (0.0, 1.0), loop_id: "l1".into(), next: "co2".into(), prev: "co3".into() },
        BrepCoedge { id: "co2".into(), edge: "e2".into(), forward: true, pcurve: None, prange: (0.0, 1.0), loop_id: "l1".into(), next: "co3".into(), prev: "co1".into() },
        BrepCoedge { id: "co3".into(), edge: "e3".into(), forward: true, pcurve: None, prange: (0.0, 1.0), loop_id: "l1".into(), next: "co1".into(), prev: "co2".into() },
    ];
    s.faces = vec![BrepFace { id: "f1".into(), outer_loop: "l1".into(), inner_loops: vec![], surface: BrepSurface::Plane { origin: SemioPoint3::default(), normal: SemioPoint3 { x: 0.0, y: 0.0, z: 1.0 } }, orientation: true, tol: 1e-7 }];
    s.shells = vec![BrepShell { id: "s1".into(), faces: vec![BrepShellFace { face: "f1".into(), orientation: true }] }];
    s.solids = vec![BrepSolid { id: "so1".into(), shells: vec![BrepSolidShell { shell: "s1".into(), is_void: false }] }];
    s.next_label = 42;
    s
}

#[test]
fn native_pack_source_borrows_the_exact_authored_brep() {
    use semio_os_kernel::os_store::serialization::{ArtifactStoreSnapshot, BorrowedDslRecord};

    let snapshot = populated_snapshot();
    let view = snapshot.native_pack_source().expect("BRep declares its original Pack source");
    assert!(std::ptr::addr_eq(view.source, &snapshot));
    let authored = <SemioBrepSnapshot as BorrowedDslRecord>::RECORD;
    assert_eq!(view.spec.keyword, authored.keyword);
    assert!(view.spec.fields.iter().map(|field| field.key).eq(authored.fields.iter().map(|field| field.key)));
    assert_eq!(view.envelope, <SemioBrepSnapshot as pack::snapshot::ArtifactDsl>::envelope_id());
}

#[semio_framework_async_macros::async_test]
async fn json_pack_round_trips() {
    let snap = SemioBrepSnapshot::default();
    let bytes = <SemioBrepSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&snap);
    let back = <SemioBrepSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("decode");
    assert_eq!(snap, back);
}

#[semio_framework_async_macros::async_test]
async fn dsl_text_round_trips() {
    let snap = SemioBrepSnapshot::default();
    let text = <SemioBrepSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&snap);
    let back = <SemioBrepSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).expect("parse");
    assert_eq!(snap, back);
}

/// 🧪️ codec_retention_law: a fully-populated snapshot (every collection non-empty, every
/// `BrepSurface`/`BrepCurve` variant represented at least once) survives a pack AND a dsl
/// round trip byte-for-byte (structurally — every field, incl. every `Nurbs` variant's
/// `Vec<SemioPoint3>`/`Vec<f64>` runs, round-trips exactly).
#[semio_framework_async_macros::async_test]
async fn codec_retention_law_populated_snapshot_round_trips_pack_and_dsl() {
    let snap = populated_snapshot();
    let packed = <SemioBrepSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&snap);
    assert_eq!(<SemioBrepSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&packed).expect("decode"), snap);
    let text = <SemioBrepSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&snap);
    assert_eq!(<SemioBrepSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).expect("parse"), snap);
}

/// 🧪️ Every `BrepCurve`/`BrepSurface` variant (incl. both `Nurbs` shapes) round-trips through
/// both the pack binary and the dsl text codec — the demo fixture used by the fixture-honesty
/// conformance law.
#[semio_framework_async_macros::async_test]
async fn demo_snapshot_round_trips_pack_and_dsl() {
    let demo = demo_brep_snapshot();
    let packed = <SemioBrepSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&demo);
    assert_eq!(<SemioBrepSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&packed).expect("decode"), demo);
    let text = <SemioBrepSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&demo);
    assert_eq!(<SemioBrepSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).expect("parse"), demo);
}

#[test]
fn source_face_ids_map_to_exact_native_faces() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪪️face-map.json")).unwrap();
    let mut snapshot = SemioBrepSnapshot::default();
    snapshot.faces = fixture["faces"].as_array().unwrap().iter().map(|row| BrepFace { id: row["id"].as_str().unwrap().into(), orientation: row["orientation"].as_bool().unwrap(), surface: BrepSurface::Plane { origin: SemioPoint3::default(), normal: SemioPoint3 { x: 0.0, y: 0.0, z: 1.0 } }, ..BrepFace::default() }).collect();
    let (body, faces) = crate::schema::snapshot::body::body_from_snapshot_with_face_ids(&snapshot).unwrap();
    assert_eq!(faces.len(), snapshot.faces.len());
    for (row, (source_id, native_id)) in snapshot.faces.iter().zip(&faces) {
        assert_eq!(source_id, &row.id);
        assert_eq!(body.faces.get(*native_id).unwrap().flipped, !row.orientation);
    }
    assert_ne!(faces[0].1, faces[1].1);
    snapshot.faces[1].id = snapshot.faces[0].id.clone();
    assert!(crate::schema::snapshot::body::body_from_snapshot_with_face_ids(&snapshot).is_err());
}

#[test]
fn indexed_snapshot_rings_preserve_authored_order_and_face_local_seams() {
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪢️ring-index.json")).unwrap();
    let mut snapshot = populated_snapshot();
    let ring = fixture["ring"].as_str().unwrap();
    snapshot.loops = vec![BrepLoop { id: ring.into(), edges: vec![BrepLoopEdge { edge: "e1".into(), orientation: true }, BrepLoopEdge { edge: "e1".into(), orientation: false }] }];
    let second_ring = format!("{ring}-second");
    snapshot.loops.push(BrepLoop { id: second_ring.clone(), edges: snapshot.loops[0].edges.clone() });
    let curve = BrepCurve2::Line { origin: SemioPoint2::default(), direction: SemioPoint2 { x: 1.0, y: 0.0 } };
    snapshot.coedges = fixture["ranges"].as_array().unwrap().iter().enumerate().map(|(i, range)| BrepCoedge { id: format!("co{i}"), edge: "e1".into(), forward: i == 0, pcurve: Some(curve.clone()), prange: (range[0].as_f64().unwrap(), range[1].as_f64().unwrap()), loop_id: ring.into(), next: String::new(), prev: String::new() }).collect();
    let mut second_coedges = snapshot.coedges.clone();
    for coedge in &mut second_coedges { coedge.loop_id = second_ring.clone(); }
    snapshot.coedges.insert(1, second_coedges.remove(0));
    snapshot.coedges.push(second_coedges.remove(0));
    snapshot.faces = fixture["faces"].as_array().unwrap().iter().enumerate().map(|(i, id)| BrepFace { id: id.as_str().unwrap().into(), outer_loop: fixture["missing_outer"].as_str().unwrap().into(), inner_loops: vec![if i == 0 { ring.into() } else { second_ring.clone() }], ..snapshot.faces[0].clone() }).collect();
    snapshot.shells.clear();
    snapshot.solids.clear();
    let (body, faces) = crate::schema::snapshot::body::body_from_snapshot_with_face_ids(&snapshot).unwrap();
    let mut face_curves = Vec::new();
    for (_, face) in faces {
        let loops = body.face_loops(face);
        assert_eq!(loops.len(), 1);
        let coedges = body.loop_coedges(loops[0]);
        assert_eq!(coedges.len(), 2);
        let first = body.coedges.get(coedges[0]).unwrap();
        let second = body.coedges.get(coedges[1]).unwrap();
        assert_eq!(first.prange, (0.0, 1.0));
        assert_eq!(second.prange, (2.0, 3.0));
        assert_eq!(first.pcurve, second.pcurve);
        face_curves.push(first.pcurve.unwrap());
    }
    assert_ne!(face_curves[0], face_curves[1]);
}

#[test]
fn body_conversion_rejects_dangling_topology_references() {
    use crate::schema::snapshot::body::{body_from_snapshot, body_from_snapshot_with_face_ids};
    use semio_framework_3d_brep_representation::error::KernelError;

    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🕸️topology-references.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let reference = case["reference"].as_str().unwrap();
        let target = case["target"].as_str().unwrap();
        let mut snapshot = populated_snapshot();
        match reference {
            "valid" => {}
            "untrimmedSphere" => {
                let face = &mut snapshot.faces[0];
                face.outer_loop.clear();
                face.surface = BrepSurface::Sphere {
                    center: SemioPoint3::default(),
                    radius: 2.0,
                };
            }
            "edgeVertex" => snapshot.edges[0].start_vertex = target.into(),
            "faceOuter" => snapshot.faces[0].outer_loop = target.into(),
            "faceInner" => snapshot.faces[0].inner_loops.push(target.into()),
            "loopEdge" => snapshot.loops[0].edges[0].edge = target.into(),
            "shellFace" => snapshot.shells[0].faces[0].face = target.into(),
            "solidOuter" => snapshot.solids[0].shells[0].shell = target.into(),
            "solidInner" | "solidAdditionalOuter" => snapshot.solids[0].shells.push(BrepSolidShell {
                shell: target.into(),
                is_void: reference == "solidInner",
            }),
            _ => panic!("unknown topology reference case {reference}"),
        }
        let plain = body_from_snapshot(&snapshot);
        let mapped = body_from_snapshot_with_face_ids(&snapshot);
        if matches!(reference, "valid" | "untrimmedSphere") {
            assert!(plain.is_ok(), "{reference}");
            let (body, faces) = mapped.unwrap();
            assert_eq!(faces.len(), 1);
            assert_eq!(faces[0].0, "f1");
            assert_eq!(body.face_loops(faces[0].1).len(), usize::from(reference == "valid"));
        } else {
            assert!(matches!(plain, Err(KernelError::MissingEntity(id)) if id == target), "{case}");
            assert!(matches!(mapped, Err(KernelError::MissingEntity(id)) if id == target), "{case}");
        }
    }
}
