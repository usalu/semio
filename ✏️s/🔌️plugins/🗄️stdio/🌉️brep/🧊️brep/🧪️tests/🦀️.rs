use super::*;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepEdge, BrepFace, BrepLoop, BrepLoopEdge, BrepVertex};

#[test]
fn inline_source_and_encoded_event_obey_neutral_budget_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🌉️hubs/🧪️tests/🧫️fixtures/🧊️brep-inline/🔣️.json")).unwrap();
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
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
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
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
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
fn cancelling_preview_mesh_packing_discards_partial_output() {
    let source = triangle();
    let admitted = admit("triangle", "mm", "right-handed-z-up", source).unwrap();
    let mut job = PreviewJob::start(admitted).unwrap();
    let packing = (0..1000).find_map(|_| {
        let progress = job.step(1).unwrap();
        job.pending.is_some().then_some(progress)
    }).expect("face reaches packing");
    assert_eq!(packing.phase, Phase::Packing);
    assert_eq!(job.source_face_id(packing.face_index), Some("face"));
    assert_eq!(job.step(0).unwrap(), packing);
    let next = job.step(1).unwrap();
    assert_eq!(next.phase, Phase::Packing);
    assert_eq!(next.done, packing.done + 1);
    assert_eq!(next.total, packing.total);
    assert!(job.positions.is_empty());
    job.cancel();
    assert_eq!(job.step(1).unwrap().phase, Phase::Cancelled);
    assert!(matches!(job.finish(), Err(Refusal::Cancelled)));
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
fn planar_preview_covers_simple_concave_and_convex_faces() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    for case in fixture["facePreviews"].as_array().unwrap() {
        let id = case["outline"].as_str().unwrap();
        let source = polygon(id);
        let mut job = PreviewJob::start(admit(id, "m", "right-handed-z-up", source.clone()).unwrap()).unwrap();
        for _ in 0..1000 { if job.step(1).unwrap().phase == Phase::Complete { break; } }
        let preview = job.finish().unwrap();
        assert_eq!(preview.source.snapshot(), &source);
        assert!(preview.indices.len() / 3 >= case["minimumTriangles"].as_u64().unwrap() as usize);
        assert_eq!(preview.indices.len() % 3, 0);
        let area: f64 = (0..preview.indices.len()).step_by(3).map(|start| {
            let [a, b, c] = [start, start + 1, start + 2].map(|index| preview.positions[preview.indices[index] as usize]);
            ((b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2])).abs() * 0.5
        }).sum();
        assert!((area - case["area"].as_f64().unwrap()).abs() < 1e-6, "{id} covers {area}");
    }
    for id in ["crossedPositions", "flatPositions"] {
        assert_eq!(admit(id, "m", "right-handed-z-up", polygon(id)), Err(Refusal::Topology));
    }
}

#[test]
fn inline_picker_planar_preview_embeds_exact_sources_with_concavity_and_openings() {
    assert_inline_planar_preview(polygon("concavePositions"), 5, 3, 1.5);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    let opening = &fixture["openingFaces"][0];
    assert_inline_planar_preview(opening_sheet(opening), opening["vertices"].as_u64().unwrap() as usize,
        opening["triangles"].as_u64().unwrap() as usize, opening["area"].as_f64().unwrap() as f32);
}

fn assert_inline_planar_preview(source: SemioBrepSnapshot, corner_count: usize, triangle_count: usize, expected_area: f32) {
    use crate::pack::snapshot::ArtifactPack;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    use semio_framework_value::retirement::controlled::ControlledRetirement;

    let pack = source.encode_pack();
    let original = encode_source_carrier("planar-fixture", Unit::Metre, Frame::ZUp, &pack).unwrap();
    let mut input = Some(original.clone());
    let grant = RetainedCloneGrant {
        maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20, maximum_depth: 128,
    };
    let mut wallet = AuthoringWallet::new(grant, 1 << 28);
    macro_rules! paid {
        ($work:expr) => {{
            let (turn, _) = wallet.run_settled(grant, 4096, |effect| {
                let result = ($work)(effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            }).unwrap().unwrap();
            turn.result.unwrap()
        }};
    }
    let (owner, progress) = paid!(|effect| SourceCarrierPreparation::start(&mut input, 8, effect));
    wallet.post(progress).unwrap();
    let mut owner = owner.unwrap();
    for _ in 0..96 {
        if owner.ready() { break; }
        let progress = paid!(|effect| owner.step(8, effect));
        wallet.post(progress).unwrap();
    }
    let (carrier, progress) = paid!(|effect| owner.take(8, effect));
    wallet.post(progress).unwrap();
    let carrier = carrier.unwrap();
    let (preview, progress) = paid!(|effect| InlineBrepPreview::admit(&carrier, &source, 8, effect));
    wallet.post(progress).unwrap();
    let mut preview = preview.unwrap();
    for _ in 0..256 {
        if preview.ready() { break; }
        let progress = paid!(|effect| preview.step(&carrier, &source, 8, effect));
        wallet.post(progress).unwrap();
    }
    let (output, progress) = paid!(|effect| preview.take(&carrier, &source, 8, effect));
    wallet.post(progress).unwrap();
    let output = output.expect("complete attached preview");
    assert!(output.len() <= super::bounded_direct_glb::GLB_CAP);
    let gltf = gltf::Gltf::from_slice(&output).unwrap();
    let json_len = u32::from_le_bytes(output[12..16].try_into().unwrap()) as usize;
    let json: serde_json::Value = serde_json::from_slice(&output[20..20 + json_len]).unwrap();
    assert_eq!(json["accessors"][2]["componentType"], 5121);
    let view = json["extensions"]["SEMIO_brep"]["bufferView"].as_u64().unwrap() as usize;
    let start = json["bufferViews"][view]["byteOffset"].as_u64().unwrap() as usize;
    let length = json["bufferViews"][view]["byteLength"].as_u64().unwrap() as usize;
    assert_eq!(&gltf.blob.as_ref().unwrap()[start..start + length], original);
    let mesh = gltf.meshes().next().unwrap();
    let primitive = mesh.primitives().next().unwrap();
    let reader = primitive.reader(|buffer| match buffer.source() {
        gltf::buffer::Source::Bin => gltf.blob.as_deref(),
        gltf::buffer::Source::Uri(_) => None,
    });
    let points: Vec<_> = reader.read_positions().unwrap().collect();
    let triangles: Vec<_> = reader.read_indices().unwrap().into_u32().collect();
    assert_eq!((points.len(), triangles.len()), (corner_count, triangle_count * 3));
    let area: f32 = triangles.chunks_exact(3).map(|indices| {
        let [a, b, c] = [indices[0], indices[1], indices[2]].map(|index| points[index as usize]);
        ((b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2])).abs() * 0.5
    }).sum();
    assert!((area - expected_area).abs() < 1e-6);
    direct_test_retire(ControlledRetirement::retain((owner, carrier, preview, output)));
}

fn opening_sheet(case: &serde_json::Value) -> SemioBrepSnapshot {
    let vertices: Vec<_> = case["outer"].as_array().unwrap().iter().chain(case["inner"].as_array().unwrap()).collect();
    let topology = serde_json::json!({
        "shellId": "unused-shell", "solidId": "unused-solid", "vertices": vertices,
        "faces": [{"id": "window", "vertices": [0, 1, 2, 3], "holes": [[4, 5, 6, 7]]}],
    });
    let mut snapshot = planar_solid_from_topology(&topology, "vertices");
    snapshot.shells.clear();
    snapshot.solids.clear();
    snapshot
}

#[test]
fn circular_planar_trims_preserve_authored_curves_and_bound_preview_error() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    let law = &fixture["circularTrims"];
    let vector = |key| serde_json::from_value::<[f64; 3]>(law[key].clone()).unwrap();
    let [center, axis, start] = [vector("center"), vector("axis"), vector("anchor")];
    let radius = law["radius"].as_f64().unwrap();
    let point = |[x, y, z]: [f64; 3]| SemioPoint3 { x, y, z };
    for row in law["cases"].as_array().unwrap() {
        let end: [f64; 3] = serde_json::from_value(row["end"].clone()).unwrap();
        let closed = row["closed"].as_bool().unwrap();
        let mut forward = Vec::new();
        let result = super::conic_trims::append_circle(&mut forward, center, axis, radius, 1e-6, start, end, closed, true);
        let Some(count) = row["segments"].as_u64() else {
            assert_eq!(result, Err(Refusal::Topology));
            continue;
        };
        result.unwrap();
        assert_eq!(forward.len(), count as usize);
        assert_eq!(forward[0], start);
        let mut reverse = Vec::new();
        super::conic_trims::append_circle(&mut reverse, center, axis, radius, 1e-6, start, end, closed, false).unwrap();
        assert_eq!(reverse[0], end);
        assert!(forward[1..].iter().rev().eq(&reverse[1..]));
        forward.push(end);
        for span in forward.windows(2) {
            let midpoint = ((span[0][0] + span[1][0]) * 0.5).hypot((span[0][1] + span[1][1]) * 0.5);
            assert!(radius - midpoint <= law["deflection"].as_f64().unwrap());
        }
    }

    let mut disk = triangle();
    disk.vertices.truncate(1);
    disk.vertices[0].point = point(start);
    disk.edges.truncate(1);
    disk.edges[0].end_vertex = disk.edges[0].start_vertex.clone();
    disk.edges[0].curve = BrepCurve::Circle { center: point(center), axis: point(axis), radius };
    disk.loops[0].edges.truncate(1);
    assert_eq!(admit("disk", "m", "right-handed-z-up", disk.clone()).unwrap().snapshot(), &disk);
    let count = law["cases"][0]["segments"].as_u64().unwrap() as usize;
    assert_inline_planar_preview(disk, count, count - 2, law["diskPreviewArea"].as_f64().unwrap() as f32);
}

#[test]
fn elliptic_planar_trims_preserve_authored_curves_and_bound_preview_error() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    let law = &fixture["ellipticTrims"];
    let vector = |key| serde_json::from_value::<[f64; 3]>(law[key].clone()).unwrap();
    let point = |[x, y, z]: [f64; 3]| SemioPoint3 { x, y, z };
    let start = vector("anchor");
    let curve = BrepCurve::Ellipse {
        center: point(vector("center")), axis: point(vector("axis")),
        radius_major: law["majorRadius"].as_f64().unwrap(), radius_minor: law["minorRadius"].as_f64().unwrap(),
    };
    for row in law["cases"].as_array().unwrap() {
        let end: [f64; 3] = serde_json::from_value(row["end"].clone()).unwrap();
        let closed = row["closed"].as_bool().unwrap();
        let mut forward = Vec::new();
        let result = super::conic_trims::append_ellipse(&mut forward, &curve, 1e-6, [start, end], closed, true);
        let Some(count) = row["segments"].as_u64() else {
            assert_eq!(result, Err(Refusal::Topology));
            continue;
        };
        result.unwrap();
        assert_eq!(forward.len(), count as usize);
        assert_eq!(forward[0], start);
        let mut reverse = Vec::new();
        super::conic_trims::append_ellipse(&mut reverse, &curve, 1e-6, [start, end], closed, false).unwrap();
        assert_eq!(reverse[0], end);
        assert!(forward[1..].iter().rev().eq(&reverse[1..]));
    }
    let mut disk = triangle();
    disk.vertices.truncate(1);
    disk.vertices[0].point = point(start);
    disk.edges.truncate(1);
    disk.edges[0].end_vertex = disk.edges[0].start_vertex.clone();
    disk.edges[0].curve = curve;
    disk.loops[0].edges.truncate(1);
    assert_eq!(admit("ellipse", "m", "right-handed-z-up", disk.clone()).unwrap().snapshot(), &disk);
    let count = law["cases"][0]["segments"].as_u64().unwrap() as usize;
    assert_inline_planar_preview(disk, count, count - 2, law["diskPreviewArea"].as_f64().unwrap() as f32);
}

#[test]
fn spline_planar_trim_preserves_exact_source_and_bounds_the_preview() {
    use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::body::brep_curve_to_native;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    let law = &fixture["splineTrim"];
    let coordinates: Vec<[f64; 3]> = serde_json::from_value(law["controls"].clone()).unwrap();
    let weights: Vec<f64> = serde_json::from_value(law["weights"].clone()).unwrap();
    let knots: Vec<f64> = serde_json::from_value(law["knots"].clone()).unwrap();
    let curve = BrepCurve::Nurbs {
        control_points: coordinates.iter().map(|&[x, y, z]| SemioPoint3 { x, y, z }).collect(),
        weights, degree: law["degree"].as_u64().unwrap() as u32, knots,
    };
    let deflection = law["deflection"].as_f64().unwrap();
    let budget = law["maximumPoints"].as_u64().unwrap() as usize;
    let endpoints = [coordinates[0], *coordinates.last().unwrap()];
    let full = bounded_spline_polyline(&curve, endpoints, false, 1e-6, deflection, budget).unwrap();
    assert!(full.len() > 5 && full.len() <= budget);
    assert_eq!([full[0], *full.last().unwrap()], endpoints);
    let native = brep_curve_to_native(&curve);
    let range: [f64; 2] = serde_json::from_value(law["partialRange"].clone()).unwrap();
    let trimmed_endpoints = range.map(|t| native.eval(t).to_array());
    let partial = bounded_spline_polyline(&curve, trimmed_endpoints, false, 1e-6, deflection, budget).unwrap();
    let reverse = bounded_spline_polyline(&curve, [trimmed_endpoints[1], trimmed_endpoints[0]], false, 1e-6, deflection, budget).unwrap();
    assert_eq!(partial, reverse.into_iter().rev().collect::<Vec<_>>());
    for (points, [from, to]) in [(&full, [0.0, 1.0]), (&partial, range)] {
        for step in 0..=1000 {
            let at = native.eval(from + (to - from) * f64::from(step) / 1000.0).to_array();
            let nearest = points.windows(2).map(|p| {
                let chord: [f64; 3] = std::array::from_fn(|i| p[1][i] - p[0][i]);
                let dot = (0..3).map(|i| (at[i] - p[0][i]) * chord[i]).sum::<f64>();
                let norm = chord.iter().map(|value| value * value).sum::<f64>();
                let along = if norm == 0.0 { 0.0 } else { (dot / norm).clamp(0.0, 1.0) };
                (0..3).map(|i| (at[i] - p[0][i] - along * chord[i]).powi(2)).sum::<f64>().sqrt()
            }).fold(f64::INFINITY, f64::min);
            assert!(nearest <= deflection, "{step}: {nearest}");
        }
    }
    assert!(bounded_spline_polyline(&curve, endpoints, false, 1e-6, deflection, 2).is_err());
    let mut invalid = curve.clone();
    if let BrepCurve::Nurbs { weights, .. } = &mut invalid { weights[1] = -1.0; }
    assert!(bounded_spline_polyline(&invalid, endpoints, false, 1e-6, deflection, budget).is_err());

    let mut sheet = triangle();
    sheet.edges[0].curve = curve;
    assert_eq!(admit("spline", "m", "right-handed-z-up", sheet.clone()).unwrap().snapshot(), &sheet);
    let area = full.windows(2).map(|p| p[0][0] * p[1][1] - p[0][1] * p[1][0]).sum::<f64>() * 0.5 + 1.0;
    let corners = full.len() + 1;
    assert_inline_planar_preview(sheet, corners, corners - 2, area as f32);
}

fn axial_sheet_snapshot(row: &serde_json::Value) -> SemioBrepSnapshot {
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
    use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepCoedge, BrepCurve2};

    let point = |[x, y, z]: [f64; 3]| SemioPoint3 { x, y, z };
    let origin = point([0.0, 0.0, 0.0]);
    let axis = point([0.0, 0.0, 1.0]);
    let radius = |v: f64| row["radius"].as_f64().unwrap_or_else(|| row["halfAngle"].as_f64().unwrap().tan() * v);
    let sweep = row["sweepTurns"].as_f64().unwrap() * std::f64::consts::TAU;
    let [bottom, top]: [f64; 2] = serde_json::from_value(row["height"].clone()).unwrap();
    let coordinates = [[0.0, bottom], [sweep, bottom], [sweep, top], [0.0, top]];
    let mut snapshot = SemioBrepSnapshot::default();
    snapshot.vertices = coordinates.iter().enumerate().map(|(i, &[u, v])| BrepVertex {
        id: format!("vertex-{i}"), point: point([-radius(v) * u.sin(), radius(v) * u.cos(), v]), tol: 1e-6,
    }).collect();
    let pairs = [(0, 1), (1, 2), (3, 2), (0, 3)];
    let forward = [true, true, false, false];
    snapshot.edges = pairs.into_iter().enumerate().map(|(index, (a, b))| {
        let start = snapshot.vertices[a].point;
        let end = snapshot.vertices[b].point;
        let curve = if index % 2 == 0 {
            BrepCurve::Circle { center: point([0.0, 0.0, start.z]), axis, radius: radius(start.z) }
        } else {
            BrepCurve::Line { origin: start, direction: point([end.x - start.x, end.y - start.y, end.z - start.z]) }
        };
        BrepEdge { id: format!("edge-{index}"), start_vertex: format!("vertex-{a}"), end_vertex: format!("vertex-{b}"), curve, tol: 1e-6 }
    }).collect();
    snapshot.loops = vec![BrepLoop { id: "outer".into(), edges: (0..4).map(|i| BrepLoopEdge {
        edge: format!("edge-{i}"), orientation: forward[i],
    }).collect() }];
    snapshot.coedges = pairs.into_iter().enumerate().map(|(i, (a, b))| {
        let [u, v] = coordinates[a];
        let [next_u, next_v] = coordinates[b];
        BrepCoedge { id: format!("coedge-{i}"), edge: format!("edge-{i}"), forward: forward[i], loop_id: "outer".into(),
            next: format!("coedge-{}", (i + 1) % 4), prev: format!("coedge-{}", (i + 3) % 4),
            pcurve: Some(BrepCurve2::Line { origin: SemioPoint2 { x: u, y: v }, direction: SemioPoint2 { x: next_u - u, y: next_v - v } }),
            prange: (0.0, 1.0) }
    }).collect();
    let surface = if row["kind"] == "cylinder" {
        BrepSurface::Cylinder { origin, axis, radius: radius(0.0) }
    } else {
        BrepSurface::Cone { origin, axis, radius: 0.0, half_angle: row["halfAngle"].as_f64().unwrap() }
    };
    snapshot.faces = vec![BrepFace { id: "sheet".into(), outer_loop: "outer".into(), inner_loops: vec![], surface, orientation: true, tol: 1e-6 }];
    snapshot
}

#[test]
fn axial_cylinder_and_cone_sheets_preserve_the_original_brep() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    for row in fixture["axialSheets"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let sheet = axial_sheet_snapshot(row);
        let mesh = super::axial_sheet::bounded_axial_sheet(&sheet, 64, 100).unwrap();
        assert_eq!(admit(name, "m", "right-handed-z-up", sheet.clone()).unwrap().snapshot(), &sheet);
        assert!(super::axial_sheet::bounded_axial_sheet(&sheet, 4, 100).is_err());
        for ([x, y, z], normal) in mesh.positions.iter().zip(&mesh.normals) {
            let expected = row["radius"].as_f64().unwrap_or_else(|| row["halfAngle"].as_f64().unwrap().tan() * z);
            assert!((x.hypot(*y) - expected).abs() < 1e-9);
            assert!((normal.iter().map(|component| component * component).sum::<f64>() - 1.0).abs() < 1e-9);
        }
        let mut malformed = sheet.clone();
        malformed.coedges[0].prange.1 *= 0.5;
        assert_eq!(admit(name, "m", "right-handed-z-up", malformed), Err(Refusal::Topology));
        let corners = mesh.positions.len();
        let projected_area: f64 = mesh.triangles.iter().map(|triangle| {
            let [a, b, c] = triangle.map(|index| mesh.positions[index as usize]);
            ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() * 0.5
        }).sum();
        assert_inline_planar_preview(sheet, corners, mesh.triangles.len(), projected_area as f32);
    }
}


fn spherical_sheet_snapshot(law: &serde_json::Value) -> SemioBrepSnapshot {
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
    use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepCoedge, BrepCurve2};

    let point = |[x, y, z]: [f64; 3]| SemioPoint3 { x, y, z };
    let center: [f64; 3] = serde_json::from_value(law["center"].clone()).unwrap();
    let radius = law["radius"].as_f64().unwrap();
    let [u0, u1]: [f64; 2] = serde_json::from_value(law["longitude"].clone()).unwrap();
    let [v0, v1]: [f64; 2] = serde_json::from_value(law["latitude"].clone()).unwrap();
    let uv = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    let pairs = [(0, 1), (1, 2), (3, 2), (0, 3)];
    let forward = [true, true, false, false];
    let mut snapshot = SemioBrepSnapshot::default();
    snapshot.vertices = uv.iter().enumerate().map(|(i, &[u, v])| BrepVertex {
        id: format!("vertex-{i}"), point: point([center[0] + radius * v.cos() * u.cos(), center[1] + radius * v.cos() * u.sin(), center[2] + radius * v.sin()]), tol: 1e-6,
    }).collect();
    snapshot.edges = pairs.into_iter().enumerate().map(|(i, (a, b))| {
        let [u, v] = uv[a];
        let (circle_center, axis, circle_radius) = if i % 2 == 0 {
            ([center[0], center[1], center[2] + radius * v.sin()], [0.0, 0.0, 1.0], radius * v.cos())
        } else {
            (center, [u.sin(), -u.cos(), 0.0], radius)
        };
        BrepEdge { id: format!("edge-{i}"), start_vertex: format!("vertex-{a}"), end_vertex: format!("vertex-{b}"),
            curve: BrepCurve::Circle { center: point(circle_center), axis: point(axis), radius: circle_radius }, tol: 1e-6 }
    }).collect();
    snapshot.loops = vec![BrepLoop { id: "outer".into(), edges: (0..4).map(|i| BrepLoopEdge { edge: format!("edge-{i}"), orientation: forward[i] }).collect() }];
    snapshot.coedges = pairs.into_iter().enumerate().map(|(i, (a, b))| BrepCoedge {
        id: format!("coedge-{i}"), edge: format!("edge-{i}"), forward: forward[i], loop_id: "outer".into(),
        next: format!("coedge-{}", (i + 1) % 4), prev: format!("coedge-{}", (i + 3) % 4),
        pcurve: Some(BrepCurve2::Line { origin: SemioPoint2 { x: uv[a][0], y: uv[a][1] }, direction: SemioPoint2 { x: uv[b][0] - uv[a][0], y: uv[b][1] - uv[a][1] } }), prange: (0.0, 1.0),
    }).collect();
    snapshot.faces = vec![BrepFace { id: "sheet".into(), outer_loop: "outer".into(), inner_loops: vec![], surface: BrepSurface::Sphere { center: point(center), radius }, orientation: true, tol: 1e-6 }];
    snapshot
}

#[test]
fn spherical_sheet_preserves_exact_source_and_bounds_preview() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-sphere/🔣️.json")).unwrap();
    let source = spherical_sheet_snapshot(&law);
    let name = law["name"].as_str().unwrap();
    let mesh = super::axial_sheet::bounded_axial_sheet(&source, law["maximumVertices"].as_u64().unwrap() as usize, law["maximumTriangles"].as_u64().unwrap() as usize).unwrap();
    assert_eq!(admit(name, "m", "right-handed-z-up", source.clone()).unwrap().snapshot(), &source);
    assert_eq!(mesh.positions.len(), law["expectedVertices"].as_u64().unwrap() as usize);
    assert_eq!(mesh.triangles.len(), law["expectedTriangles"].as_u64().unwrap() as usize);
    assert!(super::axial_sheet::bounded_axial_sheet(&source, 4, 2).is_err());
    let radius = law["radius"].as_f64().unwrap();
    for (point, normal) in mesh.positions.iter().zip(&mesh.normals) {
        assert!((point.iter().map(|x| x * x).sum::<f64>().sqrt() - radius).abs() < 1e-9);
        assert!((point.iter().zip(normal).map(|(a, b)| a * b).sum::<f64>() - radius).abs() < 1e-9);
    }
    let mut area = 0.0;
    let mut projected = 0.0;
    for triangle in &mesh.triangles {
        let [a, b, c] = triangle.map(|index| mesh.positions[index as usize]);
        let u: [f64; 3] = std::array::from_fn(|i| b[i] - a[i]);
        let v: [f64; 3] = std::array::from_fn(|i| c[i] - a[i]);
        let cross = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        assert!((0..3).map(|i| cross[i] * a[i]).sum::<f64>() > 0.0);
        for (p, q) in [(a, b), (b, c), (c, a)] {
            let midpoint_radius = (0..3).map(|i| ((p[i] + q[i]) * 0.5).powi(2)).sum::<f64>().sqrt();
            assert!(radius - midpoint_radius <= law["maximumChordError"].as_f64().unwrap());
        }
        area += cross.iter().map(|x| x * x).sum::<f64>().sqrt() * 0.5;
        projected += cross[2].abs() * 0.5;
    }
    assert!((area - law["analyticArea"].as_f64().unwrap()).abs() < law["maximumAreaError"].as_f64().unwrap());
    let mut bad_uv = source.clone();
    bad_uv.coedges[0].prange.1 *= 0.5;
    assert_eq!(admit(name, "m", "right-handed-z-up", bad_uv), Err(Refusal::Topology));
    let mut bad_edge = source.clone();
    if let BrepCurve::Circle { radius, .. } = &mut bad_edge.edges[1].curve { *radius *= 0.5; }
    assert_eq!(admit(name, "m", "right-handed-z-up", bad_edge), Err(Refusal::Topology));
    assert_inline_planar_preview(source, mesh.positions.len(), mesh.triangles.len(), projected as f32);
}


fn complete_sphere_snapshot(law: &serde_json::Value) -> SemioBrepSnapshot {
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
    use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepCurve2, BrepShell, BrepShellFace, BrepSolid, BrepSolidShell};

    let mut snapshot = spherical_sheet_snapshot(law);
    snapshot.vertices.retain(|vertex| vertex.id == "vertex-0" || vertex.id == "vertex-3");
    let south = snapshot.vertices[0].point;
    let north = snapshot.vertices[1].point;
    snapshot.edges[0].end_vertex = "vertex-0".into();
    snapshot.edges[0].curve = BrepCurve::Line { origin: south, direction: SemioPoint3 { x: 0.0, y: 0.0, z: 0.0 } };
    snapshot.edges[1].start_vertex = "vertex-0".into();
    snapshot.edges[1].end_vertex = "vertex-3".into();
    snapshot.edges[2].end_vertex = "vertex-3".into();
    snapshot.edges[2].curve = BrepCurve::Line { origin: north, direction: SemioPoint3 { x: 0.0, y: 0.0, z: 0.0 } };
    snapshot.edges.pop();
    snapshot.loops[0].edges[3] = BrepLoopEdge { edge: "edge-1".into(), orientation: false };
    snapshot.coedges[3].edge = "edge-1".into();
    snapshot.coedges[3].forward = false;
    snapshot.coedges[3].pcurve = Some(BrepCurve2::Line { origin: SemioPoint2 { x: 0.0, y: -std::f64::consts::FRAC_PI_2 }, direction: SemioPoint2 { x: 0.0, y: std::f64::consts::PI } });
    snapshot.shells.push(BrepShell { id: "sphere-shell".into(), faces: vec![BrepShellFace { face: "sheet".into(), orientation: true }] });
    snapshot.solids.push(BrepSolid { id: "sphere-solid".into(), shells: vec![BrepSolidShell { shell: "sphere-shell".into(), is_void: false }] });
    snapshot
}

#[test]
fn retained_spherical_preview_quotes_only_visible_triangles_and_seam() {
    use semio_framework_3d_brep_tessellation::TessellationJob;
    use semio_framework_value::RetainedCloneGrant;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-sphere/🔣️.json")).unwrap();
    let sphere = &fixture["completeSphere"];
    let source = complete_sphere_snapshot(sphere);
    let (body, faces) = body_from_snapshot_with_face_ids(&source).unwrap();
    let face = faces[0].1;
    let deflection = fixture["maximumChordError"].as_f64().unwrap();
    let mut job = TessellationJob::for_axial_face_preview(face, 1, deflection);
    let mesh = (0..256).find_map(|_| {
        let demand = job.axial_face_preview_demand(&body, face, 1).unwrap();
        let grant = RetainedCloneGrant {
            maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes,
            maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth,
        };
        let (output, receipt) = job.step_axial_face_preview(&body, face, 1, grant).unwrap();
        assert_eq!(receipt.copied_items, 1);
        assert!(receipt.fits(grant));
        assert!(job.is_axial_face_preview());
        output
    }).expect("sphere preview must complete within funded turns");
    mesh.validate_component_references().unwrap();
    let triangles = sphere["expectedTriangles"].as_u64().unwrap() as usize;
    assert_eq!(mesh.indices.len(), triangles * 3);
    assert_eq!(mesh.positions.len(), triangles * 9);
    assert_eq!(mesh.component_references["edge"].len(), 1);
    assert_eq!(mesh.component_references["vertex"].len(), 2);
    assert!(mesh.edge_positions.chunks_exact(6).all(|ends| ends[..3] != ends[3..]));
}

#[test]
fn complete_sphere_is_closed_and_retains_its_exact_source() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-sphere/🔣️.json")).unwrap();
    let law = &fixture["completeSphere"];
    let source = complete_sphere_snapshot(law);
    let mesh = super::axial_sheet::bounded_axial_sheet(&source, law["maximumVertices"].as_u64().unwrap() as usize, law["maximumTriangles"].as_u64().unwrap() as usize).unwrap();
    assert_eq!(admit(law["name"].as_str().unwrap(), "m", "right-handed-z-up", source.clone()).unwrap().snapshot(), &source);
    let mut edges = HashMap::new();
    let mut volume = 0.0;
    let mut projected = 0.0;
    for triangle in &mesh.triangles {
        let [a, b, c] = triangle.map(|index| mesh.positions[index as usize]);
        volume += (0..3).map(|i| a[i] * (b[(i + 1) % 3] * c[(i + 2) % 3] - b[(i + 2) % 3] * c[(i + 1) % 3])).sum::<f64>() / 6.0;
        projected += ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() * 0.5;
        for (a, b) in [(triangle[0], triangle[1]), (triangle[1], triangle[2]), (triangle[2], triangle[0])] {
            assert_ne!(a, b);
            *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
    }
    assert!(edges.values().all(|count| *count == 2));
    assert_eq!(mesh.positions.len(), law["expectedVertices"].as_u64().unwrap() as usize);
    assert_eq!(mesh.triangles.len(), law["expectedTriangles"].as_u64().unwrap() as usize);
    let mut reversed = source.clone();
    reversed.shells[0].faces[0].orientation = false;
    assert_eq!(admit(law["name"].as_str().unwrap(), "m", "right-handed-z-up", reversed), Err(Refusal::Topology));
    let mut malformed = source.clone();
    if let BrepCurve::Line { direction, .. } = &mut malformed.edges[0].curve {
        direction.x = 0.001;
    }
    assert_eq!(admit(law["name"].as_str().unwrap(), "m", "right-handed-z-up", malformed), Err(Refusal::Topology));
    let mut displaced_pole = source.clone();
    displaced_pole.vertices[1].point.x = 0.001;
    displaced_pole.edges.iter_mut().for_each(|edge| edge.tol = 10.0);
    assert_eq!(admit(law["name"].as_str().unwrap(), "m", "right-handed-z-up", displaced_pole), Err(Refusal::Topology));
    let mut false_meridian = source.clone();
    false_meridian.edges[1].curve = BrepCurve::Line { origin: source.vertices[0].point, direction: SemioPoint3 { x: 0.0, y: 0.0, z: 2.0 * law["radius"].as_f64().unwrap() } };
    false_meridian.edges[1].tol = 10.0;
    assert_eq!(admit(law["name"].as_str().unwrap(), "m", "right-handed-z-up", false_meridian), Err(Refusal::Topology));
    let exact = law["analyticVolume"].as_f64().unwrap();
    assert!((volume - exact).abs() < exact * law["maximumRelativeVolumeError"].as_f64().unwrap());
    if let Some(output) = std::env::var_os("SEMIO_BREP_SPHERE_CARRIER") {
        use crate::pack::snapshot::ArtifactPack;
        let pack = source.encode_pack();
        assert!(pack.len() <= INLINE_SOURCE_MAX_DECODED_BYTES);
        let carrier = encode_source_carrier("Sphere", Unit::Metre, Frame::ZUp, &pack).unwrap();
        std::fs::write(output, carrier).unwrap();
    }
    assert_inline_planar_preview(source, mesh.positions.len(), mesh.triangles.len(), projected as f32);
}

fn capped_axial_snapshot(law: &serde_json::Value) -> SemioBrepSnapshot {
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
    use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::BrepCurve2;

    let mut snapshot = planar_solid_from_topology(law, "vertices");
    let radius = law["radius"].as_f64().unwrap();
    let point = |z| SemioPoint3 { x: 0.0, y: 0.0, z };
    let axis = point(1.0);
    let mut outer_loops = HashSet::new();
    for face in snapshot.faces.iter_mut().filter(|face| face.id.starts_with("curved")) {
        let authored = law["faces"].as_array().unwrap().iter().find(|row| row["id"].as_str() == Some(face.id.as_str())).unwrap();
        face.surface = if let Some(half_angle) = authored["halfAngle"].as_f64() {
            BrepSurface::Cone { origin: point(0.0), axis, radius: 0.0, half_angle }
        } else {
            BrepSurface::Cylinder { origin: point(0.0), axis, radius }
        };
        outer_loops.insert(face.outer_loop.clone());
    }
    let curved_edges: HashSet<_> = snapshot.loops.iter().filter(|ring| outer_loops.contains(&ring.id))
        .flat_map(|ring| ring.edges.iter().map(|edge| edge.edge.clone())).collect();
    let uv: HashMap<_, _> = snapshot.vertices.iter().map(|vertex| {
        let p = vertex.point;
        (vertex.id.clone(), [(-p.x).atan2(p.y).rem_euclid(std::f64::consts::TAU), p.z])
    }).collect();
    let radii: HashMap<_, _> = snapshot.vertices.iter().map(|vertex| (vertex.id.as_str(), vertex.point.x.hypot(vertex.point.y))).collect();
    let mut flipped = HashSet::new();
    for edge in snapshot.edges.iter_mut().filter(|edge| curved_edges.contains(&edge.id)) {
        let [a, b] = [uv[&edge.start_vertex], uv[&edge.end_vertex]];
        if a[1] == b[1] {
            if a[0] > b[0] {
                std::mem::swap(&mut edge.start_vertex, &mut edge.end_vertex);
                flipped.insert(edge.id.clone());
            }
            edge.curve = BrepCurve::Circle { center: point(a[1]), axis, radius: radii[edge.start_vertex.as_str()] };
        }
    }
    let edges: HashMap<_, _> = snapshot.edges.iter().map(|edge| (edge.id.as_str(), edge)).collect();
    for link in snapshot.loops.iter_mut().flat_map(|ring| &mut ring.edges) {
        if flipped.contains(&link.edge) { link.orientation = !link.orientation; }
    }
    for coedge in &mut snapshot.coedges {
        if flipped.contains(&coedge.edge) { coedge.forward = !coedge.forward; }
        if !outer_loops.contains(&coedge.loop_id) { continue; }
        let edge = edges[coedge.edge.as_str()];
        let [[u, v], [next_u, next_v]] = [uv[&edge.start_vertex], uv[&edge.end_vertex]];
        coedge.pcurve = Some(BrepCurve2::Line { origin: SemioPoint2 { x: u, y: v }, direction: SemioPoint2 { x: next_u - u, y: next_v - v } });
        coedge.prange = (0.0, 1.0);
    }
    snapshot
}

fn periodic_cylinder_snapshot(law: &serde_json::Value) -> SemioBrepSnapshot {
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
    use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepCoedge, BrepCurve2, BrepShell, BrepShellFace, BrepSolid, BrepSolidShell};

    let mut snapshot = axial_sheet_snapshot(law);
    snapshot.vertices.retain(|vertex| vertex.id != "vertex-1" && vertex.id != "vertex-2");
    snapshot.edges.pop();
    snapshot.edges[0].end_vertex = "vertex-0".into();
    snapshot.edges[1].start_vertex = "vertex-0".into();
    snapshot.edges[1].end_vertex = "vertex-3".into();
    let bottom = snapshot.vertices[0].point;
    let top = snapshot.vertices[1].point;
    snapshot.edges[1].curve = BrepCurve::Line { origin: bottom, direction: SemioPoint3 { x: 0.0, y: 0.0, z: top.z - bottom.z } };
    snapshot.edges[2].end_vertex = "vertex-3".into();
    snapshot.loops[0].edges[3] = BrepLoopEdge { edge: "edge-1".into(), orientation: false };
    snapshot.coedges[3].edge = "edge-1".into();
    snapshot.coedges[3].forward = false;
    snapshot.coedges[3].pcurve = Some(BrepCurve2::Line {
        origin: SemioPoint2 { x: 0.0, y: bottom.z }, direction: SemioPoint2 { x: 0.0, y: top.z - bottom.z },
    });
    for (name, rim, height, normal) in [("bottom", "edge-0", bottom.z, -1.0), ("top", "edge-2", top.z, 1.0)] {
        let forward = normal > 0.0;
        snapshot.loops.push(BrepLoop { id: name.into(), edges: vec![BrepLoopEdge { edge: rim.into(), orientation: forward }] });
        let id = format!("coedge-{name}");
        snapshot.coedges.push(BrepCoedge { id: id.clone(), edge: rim.into(), forward, pcurve: None, prange: (0.0, 0.0), loop_id: name.into(), next: id.clone(), prev: id });
        snapshot.faces.push(BrepFace { id: name.into(), outer_loop: name.into(), inner_loops: vec![], surface: BrepSurface::Plane {
            origin: SemioPoint3 { x: 0.0, y: 0.0, z: height }, normal: SemioPoint3 { x: 0.0, y: 0.0, z: normal },
        }, orientation: true, tol: 1e-6 });
    }
    snapshot.shells.push(BrepShell { id: "cylinder-shell".into(), faces: snapshot.faces.iter().map(|face| BrepShellFace { face: face.id.clone(), orientation: true }).collect() });
    snapshot.solids.push(BrepSolid { id: "cylinder-solid".into(), shells: vec![BrepSolidShell { shell: "cylinder-shell".into(), is_void: false }] });
    snapshot
}

#[test]
#[ignore = "writes the browser fixture when explicitly requested"]
fn write_periodic_cylinder_browser_fixture() {
    use crate::pack::snapshot::ArtifactPack;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    let source = periodic_cylinder_snapshot(&fixture["periodicCylinder"]);
    let admitted = admit("Cylinder", "m", "right-handed-z-up", source).unwrap();
    let carrier = encode_source_carrier("Cylinder", Unit::Metre, Frame::ZUp, &admitted.snapshot().encode_pack()).unwrap();
    assert!(carrier.len() <= INLINE_SOURCE_MAX_DECODED_BYTES);
    let output = std::env::var_os("SEMIO_BREP_PERIODIC_CARRIER").expect("explicit test fixture destination");
    std::fs::write(output, carrier).unwrap();
}

#[test]
fn capped_periodic_cylinder_shares_the_seam_and_fits_the_preview_budget() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    let law = &fixture["periodicCylinder"];
    let snapshot = periodic_cylinder_snapshot(law);
    let side_count = law["sideVertices"].as_u64().unwrap() as usize;
    let vertices = law["solidVertices"].as_u64().unwrap() as usize;
    let triangles = law["solidTriangles"].as_u64().unwrap() as usize;
    let mesh = super::mixed_shell::indexed_shell(&snapshot, vertices, triangles).unwrap();
    assert_eq!((mesh.positions.len(), mesh.triangles.len()), (vertices, triangles));
    assert!(mesh.triangles.iter().take(side_count).any(|triangle| triangle.contains(&0) && triangle.iter().any(|&vertex| vertex as usize == side_count - 2)));
    assert_eq!(admit("periodic-cylinder", "m", "right-handed-z-up", snapshot.clone()).unwrap().snapshot(), &snapshot);
    let mut broken = snapshot.clone();
    broken.coedges[3].forward = true;
    assert!(super::mixed_shell::indexed_shell(&broken, vertices, triangles).is_err());
    let projected_area = mesh.triangles.iter().map(|triangle| {
        let [a, b, c] = triangle.map(|index| mesh.positions[index as usize]);
        ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() * 0.5
    }).sum::<f64>();
    assert_inline_planar_preview(snapshot, vertices, triangles, projected_area as f32);
}

#[test]
fn capped_axial_shell_uses_the_same_rim_vertices_on_both_faces() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    for law in [&fixture["cappedAxialShell"], &fixture["doubleAxialShell"], &fixture["cylinderConeShell"]] {
        assert_capped_shell(law);
    }

    let limit = &fixture["expandedAxialPreview"];
    let factor = limit["radiusFactor"].as_f64().unwrap();
    let mut expanded = fixture["cappedAxialShell"].clone();
    expanded["radius"] = (expanded["radius"].as_f64().unwrap() * factor).into();
    expanded["expectedVolume"] = (expanded["expectedVolume"].as_f64().unwrap() * factor * factor).into();
    expanded["expectedMesh"] = limit.clone();
    for vertex in expanded["vertices"].as_array_mut().unwrap() {
        for axis in 0..2 {
            vertex[axis] = (vertex[axis].as_f64().unwrap() * factor).into();
        }
    }
    assert!(super::mixed_shell::indexed_shell(&capped_axial_snapshot(&expanded), 64, 100).is_err());
    assert_capped_shell(&expanded);
}

fn assert_capped_shell(law: &serde_json::Value) {
    let snapshot = capped_axial_snapshot(law);
    let mesh = super::mixed_shell::indexed_shell(&snapshot, super::inline_planar::MAX_PREVIEW_VERTICES, super::inline_planar::MAX_INDICES / 3).unwrap();
    if let Some(vertices) = law["expectedMesh"]["vertices"].as_u64() {
        assert_eq!(mesh.positions.len(), vertices as usize);
        assert_eq!(mesh.triangles.len(), law["expectedMesh"]["triangles"].as_u64().unwrap() as usize);
    }
    assert_eq!(admit("capped-cylinder", "m", "right-handed-z-up", snapshot.clone()).unwrap().snapshot(), &snapshot);
    let mut volume = 0.0;
    let mut projected_area = 0.0;
    for triangle in &mesh.triangles {
        let [a, b, c] = triangle.map(|index| mesh.positions[index as usize]);
        volume += (0..3).map(|axis| a[axis] * (b[(axis + 1) % 3] * c[(axis + 2) % 3] - b[(axis + 2) % 3] * c[(axis + 1) % 3])).sum::<f64>() / 6.0;
        projected_area += ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() * 0.5;
    }
    let expected = law["expectedVolume"].as_f64().unwrap();
    assert!((volume - expected).abs() < expected * 0.02);
    let mut open = snapshot.clone();
    open.shells[0].faces.retain(|member| member.face != "cap");
    assert_eq!(admit("open-cap", "m", "right-handed-z-up", open), Err(Refusal::Topology));
    assert_inline_planar_preview(snapshot, mesh.positions.len(), mesh.triangles.len(), projected_area as f32);
}

#[test]
fn planar_openings_validate_and_close_through_the_inner_wall() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    for row in fixture["openingFaces"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let source = opening_sheet(row);
        let result = admit(name, "m", "right-handed-z-up", source.clone());
        if row["area"].is_null() {
            assert_eq!(result, Err(Refusal::Topology), "{name}");
        } else {
            assert_eq!(result.unwrap().snapshot(), &source);
            let mut stray = source.clone();
            let mut detached = stray.loops[0].clone();
            detached.id = "unowned-loop".into();
            stray.loops.push(detached);
            assert_eq!(admit(name, "m", "right-handed-z-up", stray), Err(Refusal::Topology));
        }
    }

    let through_hole = &fixture["throughHole"];
    let mut closed = planar_solid_from_topology(through_hole, "vertices");
    let mut volume = 0.0;
    super::validate_planar_snapshot(&closed, |_, points, triangles| {
        for triangle in triangles {
            let [a, b, c] = triangle.map(|index| points[index as usize]);
            volume += (0..3).map(|axis| a[axis] * (b[(axis + 1) % 3] * c[(axis + 2) % 3] - b[(axis + 2) % 3] * c[(axis + 1) % 3])).sum::<f64>() / 6.0;
        }
        Ok(())
    }).unwrap();
    assert!((volume - through_hole["expectedVolume"].as_f64().unwrap()).abs() < 1e-9);
    closed.shells[0].faces.retain(|member| member.face != "inner-1");
    assert_eq!(admit("open-wall", "m", "right-handed-z-up", closed), Err(Refusal::Topology));
}

#[test]
#[ignore = "writes the browser fixture when explicitly requested"]
fn write_through_hole_browser_fixture() {
    use crate::pack::snapshot::ArtifactPack;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
    let source = planar_solid_from_topology(&fixture["throughHole"], "vertices");
    super::validate_planar_snapshot(&source, |_, _, _| Ok(())).unwrap();
    let carrier = encode_source_carrier("Window", Unit::Metre, Frame::ZUp, &source.encode_pack()).unwrap();
    assert!(carrier.len() <= INLINE_SOURCE_MAX_DECODED_BYTES);
    let output = std::env::var_os("SEMIO_BREP_THROUGH_HOLE_CARRIER").expect("explicit test fixture destination");
    std::fs::write(output, carrier).unwrap();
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
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json")).unwrap();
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
    let wire_fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-source-wire.json")).unwrap();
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
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json")).unwrap();
    let snapshot = planar_solid_from_topology(&fixture["topology"], vertex_field);
    (fixture, snapshot)
}

fn planar_solid_from_topology(topology: &serde_json::Value, vertex_field: &str) -> SemioBrepSnapshot {
    use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepCoedge, BrepShell, BrepShellFace, BrepSolid, BrepSolidShell};

    let mut snapshot = SemioBrepSnapshot::default();
    let point = |xyz: [f64; 3]| SemioPoint3 { x: xyz[0], y: xyz[1], z: xyz[2] };
    let vertices: Vec<[f64; 3]> = serde_json::from_value(topology[vertex_field].clone()).unwrap();
    snapshot.vertices = vertices.iter().enumerate().map(|(index, xyz)| BrepVertex {
        id: format!("vertex-{index}"), point: point(*xyz), tol: 1e-6,
    }).collect();
    let mut edges = HashMap::new();
    for face in topology["faces"].as_array().unwrap() {
        let face_id = face["id"].as_str().unwrap();
        let outer: Vec<usize> = serde_json::from_value(face["vertices"].clone()).unwrap();
        let holes = face.get("holes").and_then(serde_json::Value::as_array).into_iter().flatten()
            .map(|ring| serde_json::from_value::<Vec<usize>>(ring.clone()).unwrap());
        let mut loop_ids = Vec::new();
        for (ring_index, indices) in std::iter::once(outer.clone()).chain(holes).enumerate() {
            let loop_id = format!("{face_id}-loop-{ring_index}");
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
                let id = |offset| format!("{loop_id}-coedge-{}", (index + offset) % indices.len());
                snapshot.coedges.push(BrepCoedge {
                    id: id(0), edge: edge.clone(), forward: from == start, loop_id: loop_id.clone(),
                    next: id(1), prev: id(indices.len() - 1), ..Default::default()
                });
            }
            snapshot.loops.push(BrepLoop { id: loop_id.clone(), edges: ring });
            loop_ids.push(loop_id);
        }
        let [a, b, c] = [outer[0], outer[1], outer[2]].map(|index| vertices[index]);
        let ab: [f64; 3] = std::array::from_fn(|axis| b[axis] - a[axis]);
        let ac: [f64; 3] = std::array::from_fn(|axis| c[axis] - a[axis]);
        let normal = std::array::from_fn(|axis| ab[(axis + 1) % 3] * ac[(axis + 2) % 3] - ab[(axis + 2) % 3] * ac[(axis + 1) % 3]);
        snapshot.faces.push(BrepFace {
            id: face_id.into(), outer_loop: loop_ids.remove(0), inner_loops: loop_ids,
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
    snapshot
}

#[test]
fn native_planar_producer_preserves_inline_pack_and_carrier() {
    let (fixture, snapshot) = planar_solid_fixture("vertices");
    let source_id = fixture["sourceId"].as_str().unwrap();
    let admitted = admit(source_id, "mm", "right-handed-z-up", snapshot.clone()).unwrap();
    let packed = pack_source(&admitted).unwrap();
    assert!(!packed.snapshot_pack.is_empty());
    assert!(packed.snapshot_pack.len() <= INLINE_SOURCE_MAX_DECODED_BYTES);
    assert_eq!(packed.snapshot_pack.as_slice(), include_bytes!("../../../../🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🎒️.pack.semio"));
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
fn canonical_source_pack_matches_complete_box_topology_only() {
    use crate::pack::snapshot::ArtifactPack;
    let snapshot = semio_s_artifact_stdio_semio_brep_schema::testkit::canonical_box_snapshot();
    let exchange = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json"));
    let encode = |snapshot: &SemioBrepSnapshot, unit, frame| encode_source_carrier("claimed", unit, frame, &snapshot.encode_pack()).unwrap();
    let source = semio_s_artifact_stdio_semio_brep_schema::testkit::canonical_box_carrier();
    assert!(canonical_box_source_matches_topology(&source, exchange));
    assert!(!canonical_box_source_matches_topology(&encode(&snapshot, Unit::Millimetre, Frame::YUp), exchange));
    assert!(!canonical_box_source_matches_topology(&encode(&snapshot, Unit::Metre, Frame::ZUp), exchange));
    let mut wrong = snapshot.clone();
    if let BrepCurve::Line { direction, .. } = &mut wrong.edges[0].curve { direction.x += 1.0; }
    assert!(!canonical_box_source_matches_topology(&encode(&wrong, Unit::Metre, Frame::YUp), exchange));
    let mut wrong = snapshot.clone();
    wrong.faces[0].orientation = false;
    assert!(!canonical_box_source_matches_topology(&encode(&wrong, Unit::Metre, Frame::YUp), exchange));
    let mut wrong = snapshot.clone();
    wrong.shells[0].faces[0].orientation = false;
    assert!(!canonical_box_source_matches_topology(&encode(&wrong, Unit::Metre, Frame::YUp), exchange));
    let mut wrong = snapshot.clone();
    wrong.schema = "incorrect.schema".into();
    assert!(!canonical_box_source_matches_topology(&encode(&wrong, Unit::Metre, Frame::YUp), exchange));
    let mut wrong = snapshot.clone();
    wrong.loops[0].edges[0].orientation = !wrong.loops[0].edges[0].orientation;
    assert!(!canonical_box_source_matches_topology(&encode(&wrong, Unit::Metre, Frame::YUp), exchange));
    let mut wrong = snapshot.clone();
    wrong.loops[0].edges.swap(0, 1);
    assert!(!canonical_box_source_matches_topology(&encode(&wrong, Unit::Metre, Frame::YUp), exchange));
    let mut wrong = snapshot.clone();
    wrong.loops[0].edges.reverse();
    for link in &mut wrong.loops[0].edges { link.orientation = !link.orientation; }
    assert!(!canonical_box_source_matches_topology(&encode(&wrong, Unit::Metre, Frame::YUp), exchange));
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut wrong = snapshot.clone();
        if let BrepSurface::Plane { origin, .. } = &mut wrong.faces[0].surface { origin.x = value; }
        assert!(!canonical_box_source_matches_topology(&encode(&wrong, Unit::Metre, Frame::YUp), exchange));
    }
    let mut signed_zero = snapshot.clone();
    signed_zero.vertices[0].point.x = -0.0;
    if let BrepSurface::Plane { normal, .. } = &mut signed_zero.faces[0].surface { normal.x = -0.0; }
    assert!(canonical_box_source_matches_topology(&encode(&signed_zero, Unit::Metre, Frame::YUp), exchange));
    for domain in 0..6 {
        let mut wrong = snapshot.clone();
        match domain {
            0 => wrong.vertices[0].id.clear(), 1 => wrong.edges[0].id.clear(),
            2 => { let id = wrong.loops[0].id.clone(); wrong.loops[0].id.clear(); wrong.faces.iter_mut().find(|face| face.outer_loop == id).unwrap().outer_loop.clear(); },
            3 => wrong.faces[0].id.clear(), 4 => wrong.shells[0].id.clear(), _ => wrong.solids[0].id.clear(),
        }
        assert!(!canonical_box_source_matches_topology(&encode(&wrong, Unit::Metre, Frame::YUp), exchange));
    }
    let mut wrong = source.clone(); *wrong.last_mut().unwrap() ^= 0xff;
    assert!(!canonical_box_source_matches_topology(&wrong, exchange));
    let mut wrong_exchange: serde_json::Value = serde_json::from_slice(exchange).unwrap();
    wrong_exchange["curves2"][0]["origin"][0] = serde_json::json!(0.25);
    assert!(!canonical_box_source_matches_topology(&source, &serde_json::to_vec(&wrong_exchange).unwrap()));
    assert!(!canonical_box_source_matches_topology(&source, b"{}"));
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
    let mut wallet=AuthoringWallet::new(grant,MAX_STEP_WORK.into());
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
 let mut funded_extent = 0;
 for _ in 0..192{if job.ready(){break}let(d,work)=job.demand(&snapshot,7,&carrier).unwrap();assert!(d.copy_bytes<=grant.maximum_copy_bytes);let(turn,_)=wallet.run_settled(grant,work.max(GLB_FRAME_WORK),|effect|{let result=job.step(&snapshot,7,&carrier,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let receipt=turn.result.unwrap();assert!(receipt.fits(grant));if d.capacity_bytes != 0 { assert_eq!(funded_extent, 0); funded_extent = d.capacity_bytes; assert_eq!(receipt.retained_capacity_bytes,funded_extent); }wallet.post(receipt).unwrap()}assert!(job.ready());
 let(turn,_)=wallet.run_settled(grant,GLB_FRAME_WORK,|effect|{let result=job.take(&snapshot,7,&carrier,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(output,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let output=output.unwrap();assert_eq!(output.len(),funded_extent);assert!(funded_extent<super::bounded_direct_glb::GLB_CAP);let gltf=gltf::Gltf::from_slice(&output).unwrap();
 let json_len = u32::from_le_bytes(output[12..16].try_into().unwrap()) as usize;
 let json: serde_json::Value = serde_json::from_slice(&output[20..20+json_len]).unwrap();
 let view = json["extensions"]["SEMIO_brep"]["bufferView"].as_u64().unwrap() as usize;
 let start = json["bufferViews"][view]["byteOffset"].as_u64().unwrap() as usize;
 let length = json["bufferViews"][view]["byteLength"].as_u64().unwrap() as usize;
 let recovered = &gltf.blob.as_ref().unwrap()[start..start+length];
 assert_eq!(recovered, carrier);
 let topology_view = json["extensions"]["SEMIO_brep_topology"]["bufferView"].as_u64().unwrap() as usize;
 assert_ne!(topology_view, view);
 let topology_start = json["bufferViews"][topology_view]["byteOffset"].as_u64().unwrap() as usize;
 let topology_length = json["bufferViews"][topology_view]["byteLength"].as_u64().unwrap() as usize;
 assert!(topology_start >= start + length && topology_start % 4 == 0);
 let topology: serde_json::Value = serde_json::from_slice(&gltf.blob.as_ref().unwrap()[topology_start..topology_start + topology_length]).unwrap();
 assert_eq!(topology["version"], 1);
 let lines = topology["edges"].as_array().unwrap();
 assert_eq!(lines.len(), 6);
 let expected: Vec<[f64; 3]> = serde_json::from_value(fixture["expected"]["previewVerticesMetresYUp"].clone()).unwrap();
 let mut pairs = std::collections::BTreeSet::new();
 for line in lines {
     let curve = &line["curve"];
     assert_eq!(curve["kind"], "line");
     assert_eq!(curve["range"], serde_json::json!([0, 1]));
     let origin: [f64; 3] = serde_json::from_value(curve["origin"].clone()).unwrap();
     let direction: [f64; 3] = serde_json::from_value(curve["direction"].clone()).unwrap();
     let end = std::array::from_fn(|axis| origin[axis] + direction[axis]);
     let locate = |point: [f64; 3]| expected.iter().position(|target| (0..3).all(|axis| (target[axis] - point[axis]).abs() < 1e-12)).unwrap();
     let (a, b) = (locate(origin), locate(end));
     assert_ne!(a, b);
     assert!(pairs.insert((a.min(b), a.max(b))));
 }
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
fn capped_direct_glb_refuses_an_oversized_preview_before_allocation() {
    use super::bounded_direct_glb::{DirectGlb, GLB_CAP, GLB_FRAME_WORK};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    let (_, snapshot) = planar_solid_fixture("vertices");
    let carrier = [0; GLB_CAP];
    let grant = RetainedCloneGrant {
        maximum_items: 1, maximum_copy_bytes: 8192, maximum_capacity_bytes: 0,
        maximum_release_bytes: 8192, maximum_depth: 8,
    };
    let mut wallet = AuthoringWallet::new(grant, 1 << 20);
    let mut plan = Some(direct_triangle_plan(&snapshot, 7));
    let (turn, _) = wallet.run_settled(grant, GLB_FRAME_WORK, |effect| {
        let result = DirectGlb::start(&snapshot, 7, &carrier, &mut plan, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    }).unwrap().unwrap();
    let (job, receipt) = turn.result.unwrap();
    wallet.post(receipt).unwrap();
    let mut job = job.unwrap();
    let mut refused = false;
    for _ in 0..64 {
        let (demand, _) = job.demand(&snapshot, 7, &carrier).unwrap();
        assert_eq!(demand.capacity_bytes, 0);
        let (turn, _) = wallet.run_settled(grant, GLB_FRAME_WORK, |effect| {
            let result = job.step(&snapshot, 7, &carrier, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        }).unwrap().unwrap();
        match turn.result {
            Ok(receipt) => {
                assert_eq!(receipt.retained_capacity_bytes, 0);
                wallet.post(receipt).unwrap();
            }
            Err(_) => {
                refused = true;
                break;
            }
        }
    }
    assert!(refused);
    assert!(!job.ready());
    direct_test_retire(job.detach_retirement());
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
    let pack = include_bytes!("../../../🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio");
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

#[test]
fn planar_linework_is_exact_source_bound_and_capped() {
    use super::bounded_direct_glb::{PreviewGeometry, GLB_CAP, PLAN_WORK};
    use super::inline_planar::PlanarPlan;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    let mut source = triangle();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 16384, maximum_capacity_bytes: 16384, maximum_release_bytes: 16384, maximum_depth: 8 };
    let mut wallet = AuthoringWallet::new(grant, 1 << 20);
    let (turn, _) = wallet.run_settled(grant, PLAN_WORK, |effect| {
        let result = PlanarPlan::prepare(&source, 7, Unit::Millimetre, Frame::ZUp, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    }).unwrap().unwrap();
    let (plan, receipt) = turn.result.unwrap();
    wallet.post(receipt).unwrap();
    let plan = plan.unwrap();
    assert!(plan.matches(&source, 7));
    assert!(!plan.matches(&source, 8));
    assert!(plan.drawing_lines(&source).is_some());
    assert!(plan.admits_drawing_lines(0));
    assert!(!plan.admits_drawing_lines(GLB_CAP));
    if let BrepCurve::Line { origin, .. } = &mut source.edges[0].curve { origin.z += 1e-8; }
    assert!(plan.drawing_lines(&source).is_none());
}

#[test]
fn tetrahedral_planar_preview_certifies_authored_linear_trim() {
    use crate::pack::snapshot::ArtifactPack;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
    use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::BrepCurve2;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️tetra-pcurve.json")).unwrap();
    let (_, mut source) = planar_solid_fixture("vertices");
    let trim = source.coedges.iter_mut().find(|row| row.id == fixture["coedgeId"].as_str().unwrap()).unwrap();
    let point = |value: &serde_json::Value| SemioPoint2 { x: value[0].as_f64().unwrap(), y: value[1].as_f64().unwrap() };
    trim.pcurve = Some(BrepCurve2::Line { origin: point(&fixture["pcurve"]["origin"]), direction: point(&fixture["pcurve"]["direction"]) });
    trim.prange = (fixture["pcurve"]["range"][0].as_f64().unwrap(), fixture["pcurve"]["range"][1].as_f64().unwrap());
    assert!(admit(fixture["sourceId"].as_str().unwrap(), "mm", "right-handed-z-up", source.clone()).is_ok());
    let mut invalid = source.clone();
    let invalid_trim = invalid.coedges.iter_mut().find(|row| row.id == fixture["coedgeId"].as_str().unwrap()).unwrap();
    if let Some(BrepCurve2::Line { origin, .. }) = &mut invalid_trim.pcurve { origin.x += fixture["invalidOffset"].as_f64().unwrap(); }
    assert!(admit("invalid-trim", "mm", "right-handed-z-up", invalid).is_err());
    let original = encode_source_carrier(fixture["sourceId"].as_str().unwrap(), Unit::Millimetre, Frame::ZUp, &source.encode_pack()).unwrap();
    let mut input = Some(original.clone());
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 128 };
    let mut wallet = AuthoringWallet::new(stock, 1 << 30);
    macro_rules! paid { ($work:expr) => {{ let (turn, _) = wallet.run_settled(grant, 4096, |effect| {
        let result = ($work)(effect); RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    }).unwrap().unwrap(); turn.result.unwrap() }}; }
    let (owner, progress) = paid!(|effect| SourceCarrierPreparation::start(&mut input, 8, effect)); wallet.post(progress).unwrap();
    let mut owner = owner.unwrap();
    for _ in 0..96 { if owner.ready() { break; } let progress = paid!(|effect| owner.step(8, effect)); wallet.post(progress).unwrap(); }
    let (carrier, progress) = paid!(|effect| owner.take(8, effect)); wallet.post(progress).unwrap(); let carrier = carrier.unwrap();
    let (preview, progress) = paid!(|effect| InlineBrepPreview::admit(&carrier, &source, 8, effect)); wallet.post(progress).unwrap(); let mut preview = preview.unwrap();
    for _ in 0..512 { if preview.ready() { break; } let progress = paid!(|effect| preview.step(&carrier, &source, 8, effect)); wallet.post(progress).unwrap(); }
    assert!(preview.ready());
    let (output, progress) = paid!(|effect| preview.take(&carrier, &source, 8, effect)); wallet.post(progress).unwrap(); let output = output.unwrap();
    assert!(output.len() <= super::bounded_direct_glb::GLB_CAP);
    let gltf = gltf::Gltf::from_slice(&output).unwrap();
    let json_len = u32::from_le_bytes(output[12..16].try_into().unwrap()) as usize;
    let json: serde_json::Value = serde_json::from_slice(&output[20..20 + json_len]).unwrap();
    let view = json["extensions"]["SEMIO_brep"]["bufferView"].as_u64().unwrap() as usize;
    let start = json["bufferViews"][view]["byteOffset"].as_u64().unwrap() as usize;
    let length = json["bufferViews"][view]["byteLength"].as_u64().unwrap() as usize;
    assert_eq!(&gltf.blob.as_ref().unwrap()[start..start + length], original);
    let mesh = gltf.meshes().next().unwrap();
    let primitive = mesh.primitives().next().unwrap();
    let reader = primitive.reader(|buffer| match buffer.source() { gltf::buffer::Source::Bin => gltf.blob.as_deref(), gltf::buffer::Source::Uri(_) => None });
    assert_eq!(reader.read_positions().unwrap().count(), fixture["expectedVertices"].as_u64().unwrap() as usize);
    assert_eq!(reader.read_indices().unwrap().into_u32().count(), fixture["expectedTriangles"].as_u64().unwrap() as usize * 3);
    if let Some(directory) = std::env::var_os("SEMIO_BREP_TETRA_PCURVE_DIR") {
        let directory = std::path::Path::new(&directory);
        std::fs::write(directory.join("tetra-pcurve.sbrep"), &original).unwrap();
        std::fs::write(directory.join("tetra-pcurve.glb"), &output).unwrap();
    }
    direct_test_retire(semio_framework_value::retirement::controlled::ControlledRetirement::retain((owner, carrier, preview, output)));
}
