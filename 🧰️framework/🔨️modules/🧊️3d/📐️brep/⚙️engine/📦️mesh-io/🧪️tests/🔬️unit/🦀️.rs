use super::*;
use semio_framework_3d_brep_construction::primitives::make_box;

#[semio_framework_async_macros::async_test]
async fn export_box_mesh_stl_nonempty() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let bytes = export_solid_stl(&body, &[solid], 0.1).unwrap();
    assert!(bytes.len() > 84, "binary STL must include header and triangles");
    let tri_count = u32::from_le_bytes(bytes[80..84].try_into().unwrap());
    assert!(tri_count > 0);
}

#[semio_framework_async_macros::async_test]
async fn import_stl_produces_faces() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let bytes = export_solid_stl(&body, &[solid], 0.1).unwrap();
    let mut imported_body = Body::new();
    let EntityRef::Solid(imported) = import_stl_to_body(&mut imported_body, &bytes, 1e-4).unwrap() else {panic!("closed STL requires solid")};
    assert!(!imported_body.solid_faces(imported).is_empty());
}

#[semio_framework_async_macros::async_test]
async fn obj_export_import_round_trip() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let text = export_solid_obj(&body, &[solid], 0.1).unwrap();
    assert!(text.contains("v "));
    let mesh = import_obj(&text).unwrap();
    assert!(mesh.indices.len() >= 3);
}

#[test]
fn indexed_obj_normals_preserve_imported_face_orientation() {
    use semio_framework_3d_brep_surface::Surface;

    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../../🏗️mesh-engine/🚪️io/📝️text/🧪️tests/🧬️ownership/🔣️obj-normals.json"
    )).unwrap();
    let row = fixture.as_array().unwrap().iter().find(|row| row["id"] == "indexed-normal").unwrap();
    let normals: Vec<f64> = serde_json::from_value(row["normals"].clone()).unwrap();
    let expected = Vec3::new(normals[0], normals[1], normals[2]);
    let mut body = Body::new();
    let EntityRef::Shell(shell) = import_obj_to_body(&mut body, row["text"].as_str().unwrap(), 1e-6).unwrap() else {
        panic!("one open OBJ triangle requires a shell");
    };
    let faces = &body.shells.get(shell).unwrap().faces;
    assert_eq!(faces.len(), 1);
    let face = body.faces.get(faces[0]).unwrap();
    let Surface::Plane { frame } = body.surfaces.get(face.surface).unwrap() else {
        panic!("an imported triangle has a planar face");
    };
    let normal = if face.flipped { -frame.z } else { frame.z };
    assert!(normal.dot(expected) > 0.999999);
}

#[semio_framework_async_macros::async_test]
async fn glb_export_import_round_trip() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let bytes = export_solid_glb(&body, &[solid], 0.1).unwrap();
    assert!(!bytes.is_empty());
    let mesh = import_glb(&bytes).unwrap();
    assert!(mesh.triangle_count() >= 1);
}

#[semio_framework_async_macros::async_test]
async fn import_glb_to_body_has_faces() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let bytes = export_solid_glb(&body, &[solid], 0.1).unwrap();
    let mut imported = Body::new();
    let EntityRef::Solid(imported_solid) = import_glb_to_body(&mut imported, &bytes, 1e-4).unwrap() else {panic!("closed GLB requires solid")};
    assert!(!imported.solid_faces(imported_solid).is_empty());
}

#[test]
fn synchronous_import_publishes_the_open_shell_after_retirement() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️import-rollback.json")).unwrap();
    let positions: Vec<[f64; 3]> = serde_json::from_value(fixture["points"].clone()).unwrap();
    let triangles: Vec<[u32; 3]> = serde_json::from_value(fixture["triangles"].clone()).unwrap();
    let mesh = TriangleMesh {
        positions: positions.into_iter().map(|[x, y, z]| Pnt3::new(x, y, z)).collect(),
        normals: Vec::new(),
        indices: triangles.into_iter().flatten().collect(),
    };
    let mut body = Body::new();
    let EntityRef::Shell(shell) = import_triangle_mesh_to_body(&mut body, &mesh, 1e-6).unwrap() else {
        panic!("open mesh requires a shell");
    };
    let expected = &fixture["openShell"];
    let count = |name| expected[name].as_u64().unwrap() as usize;
    let mut uses = std::collections::HashMap::new();
    for (_, coedge) in body.coedges.iter() {
        *uses.entry(coedge.edge).or_insert(0) += 1;
    }
    assert_eq!(body.shells.get(shell).unwrap().faces.len(), count("faces"));
    assert_eq!(body.edges.len(), count("edges"));
    assert_eq!(uses.values().filter(|&&uses| uses == 1).count(), count("boundaryEdges"));
    assert!(body.solids.is_empty());
}

#[test]
fn synchronous_import_rollback_preserves_the_callers_live_geometry() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️import-rollback.json")).unwrap();
    let positions: Vec<[f64; 3]> = serde_json::from_value(fixture["points"].clone()).unwrap();
    let first: [u32; 3] = serde_json::from_value(fixture["triangles"][0].clone()).unwrap();
    let second: [u32; 3] = serde_json::from_value(fixture["lateRefusal"]["triangle"].clone()).unwrap();
    let mesh = TriangleMesh {
        positions: positions.into_iter().map(|[x, y, z]| Pnt3::new(x, y, z)).collect(),
        normals: Vec::new(),
        indices: first.into_iter().chain(second).collect(),
    };
    let mut body = Body::new();
    let solid = make_box(&mut body, 1.0, 2.0, 3.0, &mut OpRecorder::new()).unwrap();
    let entity_counts = body.entity_counts();
    let faces = body.solid_faces(solid);
    let obj = export_solid_obj(&body, &[solid], 0.1).unwrap();

    assert_eq!(
        import_triangle_mesh_to_body(&mut body, &mesh, 1e-6),
        Err(KernelError::InvalidInput(fixture["lateRefusal"]["message"].as_str().unwrap().into())),
    );
    assert_eq!(body.entity_counts(), entity_counts);
    assert_eq!(body.solid_faces(solid), faces);
    assert_eq!(export_solid_obj(&body, &[solid], 0.1).unwrap(), obj);
}

#[test]
fn original_import_rollback_debits_each_caller_funded_body_turn() {
    use semio_framework_value::AuthoringWallet;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️import-rollback.json")).unwrap();
    let positions: Vec<f32> = fixture["points"].as_array().unwrap().iter().flat_map(|p| p.as_array().unwrap()).map(|value| value.as_f64().unwrap() as f32).collect();
    let indices: Vec<u32> = fixture["triangles"].as_array().unwrap().iter().flat_map(|triangle| triangle.as_array().unwrap()).map(|value| value.as_u64().unwrap() as u32).collect();
    let before = fixture["facesBeforeCancellation"].as_u64().unwrap() as usize;
    let work = fixture["workPerTurn"].as_u64().unwrap();
    let mut cursor = MeshImportCursor::new(positions, Vec::new(), indices, 1e-6).unwrap();
    let mut pending = PendingMutations::default();
    cursor.activate(&mut pending);
    let other = pending.open();
    assert_eq!(pending.count(), fixture["pendingDuringInterleaving"].as_u64().unwrap() as usize);
    let mut body = Body::new();
    for _ in 0..200 {
        if body.faces.len() == before { break; }
        assert!(matches!(cursor.step(&mut body, 1).unwrap(), MeshImportStep::Working));
    }
    assert_eq!(body.faces.len(), before);
    let points: Vec<_> = body.vertices.iter().map(|(_, vertex)| vertex.position).collect();
    assert_eq!(points.len(), 3);
    let normal = (points[1] - points[0]).cross(points[2] - points[0]);
    assert_eq!(normal.dot(normal).sqrt() * 0.5, fixture["firstTriangleArea"].as_f64().unwrap());
    cursor.cancel();

    let mut removed_faces = 0;
    for _ in 0..1000 {
        if cursor.retirement_complete() { break; }
        let copy = cursor.next_close_copy_byte_demand(&body).unwrap();
        let grant = RetainedCloneGrant {
            maximum_items: 1, maximum_copy_bytes: copy,
            maximum_capacity_bytes: cursor.next_close_capacity_byte_demand(&body, copy).unwrap(),
            maximum_release_bytes: cursor.next_close_release_byte_demand(&body).unwrap(),
            maximum_depth: cursor.next_close_depth_demand(&body).unwrap(),
        };
        let start = body.faces.len();
        let mut wallet = AuthoringWallet::new(grant, u128::from(work));
        let turn = wallet.run_invoked(grant, work, |effect| {
            let mut effect = effect.reborrow(grant, work).unwrap();
            let result = cursor.close_original_step(&mut body, &mut effect);
            assert_eq!(result.work, effect.performed_work());
            result.result
        }).unwrap().unwrap();
        turn.output.unwrap();
        let removed = start - body.faces.len();
        assert!(removed <= 1);
        removed_faces += removed;
    }
    cursor.release();
    assert_eq!(pending.count(), fixture["pendingAfterCancellation"].as_u64().unwrap() as usize);
    drop(other);
    assert_eq!(pending.count(), 0);
    assert!(cursor.retirement_complete());
    assert_eq!(removed_faces, fixture["rollbackFaceDelta"].as_u64().unwrap() as usize);
    assert!(body.vertices.is_empty() && body.edges.is_empty() && body.faces.is_empty());
}

fn weld_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️weld.json")).unwrap()
}

fn weld_points(value: &serde_json::Value) -> Vec<Pnt3> {
    serde_json::from_value::<Vec<[f64; 3]>>(value.clone()).unwrap().into_iter().map(|[x, y, z]| Pnt3::new(x, y, z)).collect()
}

fn jittered_cube(fixture: &serde_json::Value) -> TriangleMesh {
    let corners = weld_points(&fixture["corners"]);
    let offsets = weld_points(&fixture["offsets"]);
    let triangles: Vec<[usize; 3]> = serde_json::from_value(fixture["triangles"].clone()).unwrap();
    let mut positions: Vec<Pnt3> = triangles.into_iter().flatten().enumerate().map(|(i, corner)| corners[corner] + offsets[i % offsets.len()].to_vec()).collect();
    positions.extend(weld_points(&fixture["collapsedTriangle"]));
    let indices = (0..positions.len() as u32).collect();
    TriangleMesh { positions, normals: Vec::new(), indices }
}

#[test]
fn the_weld_tolerance_closes_a_jittered_cube() {
    let fixture = weld_fixture();
    let mesh = jittered_cube(&fixture);
    let coarse = &fixture["coarse"];
    let mut body = Body::new();
    let EntityRef::Solid(solid) = import_triangle_mesh_to_body(&mut body, &mesh, coarse["tolerance"].as_f64().unwrap()).unwrap() else {
        panic!("a welded cube is closed");
    };
    let count = |name: &str| coarse[name].as_u64().unwrap() as usize;
    assert_eq!(body.vertices.len(), count("vertices"));
    assert_eq!(body.edges.len(), count("edges"));
    assert_eq!(body.solid_faces(solid).len(), count("faces"));
    let welded = triangle_mesh_from_transfer(&semio_framework_3d_brep_tessellation::tessellate_solid(&body, solid, 0.1).unwrap());
    let volume: f64 = welded.indices.chunks_exact(3).map(|t| {
        let [a, b, c] = [welded.positions[t[0] as usize], welded.positions[t[1] as usize], welded.positions[t[2] as usize]];
        a.to_vec().dot(b.to_vec().cross(c.to_vec())) / 6.0
    }).sum();
    assert!((volume - coarse["volume"].as_f64().unwrap()).abs() < 0.005, "volume {volume}");
}

fn enclosed_volume(body: &Body, solid: SolidId) -> f64 {
    let mesh = triangle_mesh_from_transfer(&semio_framework_3d_brep_tessellation::tessellate_solid(body, solid, 0.1).unwrap());
    mesh.indices.chunks_exact(3).map(|t| {
        let [a, b, c] = [mesh.positions[t[0] as usize], mesh.positions[t[1] as usize], mesh.positions[t[2] as usize]];
        a.to_vec().dot(b.to_vec().cross(c.to_vec())) / 6.0
    }).sum()
}

#[test]
fn the_automatic_tolerance_closes_a_finely_jittered_cube() {
    let mut fixture = weld_fixture();
    let expected = fixture["automatic"].clone();
    let scale = expected["jitterScale"].as_f64().unwrap();
    for offset in fixture["offsets"].as_array_mut().unwrap() {
        for axis in offset.as_array_mut().unwrap() {
            *axis = (axis.as_f64().unwrap() * scale).into();
        }
    }
    let mesh = jittered_cube(&fixture);
    let mut body = Body::new();
    let (EntityRef::Solid(solid), report) = import_triangle_mesh_welded(&mut body, &mesh, AUTOMATIC_WELD).unwrap() else {
        panic!("a welded cube is closed");
    };
    assert_eq!(body.vertices.len() as u64, expected["vertices"].as_u64().unwrap());
    assert_eq!(body.solid_faces(solid).len() as u64, expected["faces"].as_u64().unwrap());
    assert_eq!(report.dropped as u64, expected["dropped"].as_u64().unwrap());
    assert_eq!(report.unwelded, 0);
    assert!((enclosed_volume(&body, solid) - expected["volume"].as_f64().unwrap()).abs() < 1e-5);
}

#[test]
fn welding_never_tears_or_collapses_a_mesh() {
    for case in weld_fixture()["protected"].as_array().unwrap() {
        let indices: Vec<[u32; 3]> = serde_json::from_value(case["triangles"].clone()).unwrap();
        let mesh = TriangleMesh { positions: weld_points(&case["points"]), normals: Vec::new(), indices: indices.into_iter().flatten().collect() };
        let mut body = Body::new();
        let (EntityRef::Solid(solid), report) = import_triangle_mesh_welded(&mut body, &mesh, case["tolerance"].as_f64().unwrap()).unwrap() else {
            panic!("{}: the mesh stays closed", case["name"]);
        };
        assert_eq!(body.vertices.len() as u64, case["vertices"].as_u64().unwrap(), "{}", case["name"]);
        assert_eq!(body.solid_faces(solid).len() as u64, case["faces"].as_u64().unwrap(), "{}", case["name"]);
        assert_eq!(report.unwelded as u64, case["unwelded"].as_u64().unwrap(), "{}", case["name"]);
        let volume = case["volume"].as_f64().unwrap();
        assert!((enclosed_volume(&body, solid) - volume).abs() < volume * 1e-3, "{}", case["name"]);
    }
}

#[test]
fn a_finer_tolerance_keeps_the_jittered_cube_open() {
    let fixture = weld_fixture();
    let mut mesh = jittered_cube(&fixture);
    mesh.positions.truncate(36);
    mesh.indices.truncate(36);
    let mut body = Body::new();
    let EntityRef::Shell(shell) = import_triangle_mesh_to_body(&mut body, &mesh, fixture["fine"]["tolerance"].as_f64().unwrap()).unwrap() else {
        panic!("unwelded jitter leaves an open shell");
    };
    assert_eq!(body.shells.get(shell).unwrap().faces.len(), fixture["fine"]["faces"].as_u64().unwrap() as usize);
}

#[test]
fn a_third_face_on_one_edge_is_refused_in_both_languages() {
    let fixture = weld_fixture();
    let fin = &fixture["fin"];
    let indices: Vec<[u32; 3]> = serde_json::from_value(fin["triangles"].clone()).unwrap();
    let mesh = TriangleMesh { positions: weld_points(&fin["points"]), normals: Vec::new(), indices: indices.into_iter().flatten().collect() };
    let mut body = Body::new();
    let message = import_triangle_mesh_to_body(&mut body, &mesh, 1e-6).unwrap_err().to_string();
    for language in ["english", "german"] {
        assert!(message.contains(fin[language].as_str().unwrap()), "{message}");
    }
    assert!(body.faces.is_empty() && body.vertices.is_empty());
}

#[test]
fn every_listed_solid_is_exported() {
    let fixture = weld_fixture();
    let export = &fixture["export"];
    let boxes: Vec<[f64; 3]> = serde_json::from_value(export["boxes"].clone()).unwrap();
    let mut body = Body::new();
    let solids: Vec<_> = boxes.into_iter().map(|[w, d, h]| make_box(&mut body, w, d, h, &mut OpRecorder::new()).unwrap()).collect();
    let bytes = export_solid_stl(&body, &solids, 0.1).unwrap();
    assert_eq!(u64::from(u32::from_le_bytes(bytes[80..84].try_into().unwrap())), export["triangles"].as_u64().unwrap());
}

#[test]
fn stl_admission_preserves_geometry_for_prefixed_ascii_and_exact_binary() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️stl-prefix.json")).unwrap();
    let triangle = TriangleMesh { positions: vec![Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(2.0, 0.0, 0.0), Pnt3::new(0.0, 3.0, 0.0)], normals: vec![Vec3::Z; 3], indices: vec![0, 1, 2] };
    for row in rows.as_array().unwrap() {
        let prefix = row["prefixHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect::<Vec<_>>();
        let encoding = row["encoding"].as_str().unwrap();
        let bytes = if encoding == "binary" {
            let mut bytes = export_stl(&triangle).unwrap();
            bytes[..prefix.len()].copy_from_slice(&prefix);
            bytes
        } else {
            let mut bytes = prefix;
            bytes.extend_from_slice(if encoding == "ascii-upper" { b"SOLID test\n" } else { b"solid test\n" });
            bytes.extend_from_slice(b"facet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 2 0 0\nvertex 0 3 0\nendloop\nendfacet\nendsolid test\n");
            bytes
        };
        let imported = import_stl(&bytes).unwrap_or_else(|error| panic!("{}: {error:?}", row["id"]));
        assert_eq!(imported.indices, triangle.indices, "{}", row["id"]);
        assert_eq!(imported.positions, triangle.positions, "{}", row["id"]);
    }
}

#[test]
fn exact_empty_binary_precedes_ascii_but_mismatched_count_does_not() {
    let mut bytes = [0u8; 84];
    bytes[..5].copy_from_slice(b"solid");
    assert!(!is_ascii_stl(&bytes));
    assert!(import_stl(&bytes).unwrap().indices.is_empty());
    bytes[80..84].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(is_ascii_stl(&bytes));
    assert!(import_stl(&bytes).is_err());
}
