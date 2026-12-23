use semio_framework_3d_brep_construction::euler::add_shell;
use semio_framework_3d_brep_construction::primitives::{make_box, make_cylinder, make_sphere};
use semio_framework_3d_brep_construction::transform::*;
use semio_framework_3d_brep_representation::arena::{EdgeId, FaceId};
use semio_framework_3d_brep_representation::topology::history::{OpRecorder, PersistentLabel};
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_vector::matrix::Affine3;
use semio_framework_3d_brep_queries::mass_properties::solid_volume;
use semio_framework_3d_brep_vector::{Pnt3, Vec3};

#[test]
fn transform_open_shell_keeps_shared_edges_and_translates_vertices() {
    let mut body = Body::new(); let mut rec = OpRecorder::new();
    let solid = make_box(&mut body, 2.0, 3.0, 4.0, &mut rec).unwrap();
    let faces = body.solid_faces(solid);
    let vertices = |body: &Body, faces: &[FaceId]| -> Vec<Pnt3> { faces.iter().flat_map(|face| body.face_coedges(*face)).filter_map(|coedge| body.coedges.get(coedge).map(|coedge| coedge.edge)).filter_map(|edge| body.edges.get(edge).map(|edge| edge.v0)).filter_map(|vertex| body.vertices.get(vertex).map(|vertex| vertex.position)).collect() };
    let edges = |body: &Body, faces: &[FaceId]| -> std::collections::HashSet<EdgeId> { faces.iter().flat_map(|face| body.face_coedges(*face)).filter_map(|coedge| body.coedges.get(coedge).map(|coedge| coedge.edge)).collect() };
    let first_edges = edges(&body, &faces[..1]);
    let adjacent = *faces.iter().skip(1).find(|face| !first_edges.is_disjoint(&edges(&body, std::slice::from_ref(*face)))).expect("box has adjacent faces");
    let shell = add_shell(&mut body, vec![faces[0], adjacent], &mut rec);
    let source_faces = body.shells.get(shell).unwrap().faces.clone();
    let original = vertices(&body, &source_faces); let source_edges = edges(&body, &source_faces);
    let transformed = transform_shell(&mut body, shell, &Affine3::translation(Vec3::new(5.0, -2.0, 7.0)), &mut rec).unwrap();
    let transformed_faces = &body.shells.get(transformed).unwrap().faces;
    assert_eq!(transformed_faces.len(), source_faces.len());
    assert_eq!(edges(&body, transformed_faces).len(), source_edges.len());
    for (before, after) in original.iter().zip(vertices(&body, transformed_faces)) { assert!(after.distance(*before + Vec3::new(5.0, -2.0, 7.0)) < 1e-9); }
}

#[semio_framework_async_macros::async_test]
async fn transform_solid_preserves_face_and_edge_counts_for_a_box() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let box_id = make_box(&mut body, 2.0, 3.0, 4.0, &mut rec).unwrap();
    let faces_before = body.solid_faces(box_id).len();
    let edges_before: std::collections::HashSet<EdgeId> = body.solid_faces(box_id).into_iter().flat_map(|f| body.face_coedges(f)).filter_map(|c| body.coedges.get(c).map(|co| co.edge)).collect();
    let map = Affine3::rotation_about(Pnt3::new(1.0, 0.0, 0.0), Vec3::new(0.2, 1.0, 0.3), 0.7).compose(&Affine3::translation(Vec3::new(3.0, -1.0, 2.0)));
    let transformed = transform_solid(&mut body, box_id, &map, &mut rec).unwrap();
    let faces_after = body.solid_faces(transformed).len();
    let edges_after: std::collections::HashSet<EdgeId> = body.solid_faces(transformed).into_iter().flat_map(|f| body.face_coedges(f)).filter_map(|c| body.coedges.get(c).map(|co| co.edge)).collect();
    assert_eq!(faces_before, faces_after);
    assert_eq!(edges_before.len(), edges_after.len());
}

#[semio_framework_async_macros::async_test]
async fn transform_solid_keeps_analytic_surface_kinds_for_a_cylinder_under_similarity() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let cyl = make_cylinder(&mut body, 1.5, 4.0, &mut rec).unwrap();
    let map = Affine3::rotation_about(Pnt3::new(0.0, 0.0, 0.0), Vec3::Y, 0.5).compose(&Affine3::scaling(Pnt3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 2.0)));
    let transformed = transform_solid(&mut body, cyl, &map, &mut rec).unwrap();
    for f in body.solid_faces(transformed) {
        let surface_id = body.faces.get(f).unwrap().surface;
        let surface = body.surfaces.get(surface_id).unwrap();
        assert!(matches!(surface, Surface::Cylinder { .. } | Surface::Plane { .. }), "expected an analytic surface kind, got {surface:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn transform_solid_scales_volume_by_the_determinant_magnitude() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let sphere = make_sphere(&mut body, 2.0, &mut rec).unwrap();
    let volume_before = solid_volume(&body, sphere, 1e-4).unwrap();
    let map = Affine3::scaling(Pnt3::new(0.0, 0.0, 0.0), Vec3::new(3.0, 3.0, 3.0));
    let transformed = transform_solid(&mut body, sphere, &map, &mut rec).unwrap();
    let volume_after = solid_volume(&body, transformed, 1e-4).unwrap();
    let expected = volume_before * map.determinant().abs();
    assert!((volume_after - expected).abs() / expected < 1e-3, "volume {volume_after} vs expected {expected}");
}

#[semio_framework_async_macros::async_test]
async fn transform_solid_rotate_then_inverse_rotate_round_trips_vertex_positions() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let box_id = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let original_positions: Vec<Pnt3> = body
        .solid_faces(box_id)
        .into_iter()
        .flat_map(|f| body.face_coedges(f))
        .filter_map(|c| body.coedges.get(c).map(|co| co.edge))
        .filter_map(|e| body.edges.get(e).map(|edge| edge.v0))
        .filter_map(|v| body.vertices.get(v).map(|vertex| vertex.position))
        .collect();
    let map = Affine3::rotation_about(Pnt3::new(0.5, 0.5, 0.5), Vec3::new(1.0, 2.0, 3.0), 1.234);
    let inverse = map.inverse().unwrap();
    let rotated = transform_solid(&mut body, box_id, &map, &mut rec).unwrap();
    let back = transform_solid(&mut body, rotated, &inverse, &mut rec).unwrap();
    let back_positions: Vec<Pnt3> = body
        .solid_faces(back)
        .into_iter()
        .flat_map(|f| body.face_coedges(f))
        .filter_map(|c| body.coedges.get(c).map(|co| co.edge))
        .filter_map(|e| body.edges.get(e).map(|edge| edge.v0))
        .filter_map(|v| body.vertices.get(v).map(|vertex| vertex.position))
        .collect();
    assert_eq!(original_positions.len(), back_positions.len());
    for p in &back_positions {
        let closest = original_positions.iter().map(|o| o.distance(*p)).fold(f64::INFINITY, f64::min);
        assert!(closest < 1e-9, "round-tripped vertex {p:?} did not land within 1e-9 of an original vertex");
    }
}

#[semio_framework_async_macros::async_test]
async fn copy_solid_is_identical_geometry_at_a_fresh_identity() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let box_id = make_box(&mut body, 2.0, 1.0, 1.0, &mut rec).unwrap();
    let copy = copy_solid(&mut body, box_id, &mut rec).unwrap();
    assert_ne!(box_id, copy);
    let volume_original = solid_volume(&body, box_id, 1e-4).unwrap();
    let volume_copy = solid_volume(&body, copy, 1e-4).unwrap();
    assert!((volume_original - volume_copy).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn transform_solid_generated_delta_covers_every_new_face() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let box_id = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let mut transform_rec = OpRecorder::new();
    let transformed = transform_solid(&mut body, box_id, &Affine3::translation(Vec3::new(1.0, 0.0, 0.0)), &mut transform_rec).unwrap();
    let delta = transform_rec.into_delta();
    let new_labels: std::collections::HashSet<PersistentLabel> = body.solid_faces(transformed).into_iter().filter_map(|f| body.faces.get(f).map(|face| face.label)).collect();
    for label in new_labels {
        assert!(delta.generated.contains(&label), "face label {label:?} missing from generated delta");
    }
}

#[semio_framework_async_macros::async_test]
async fn transform_solid_in_place_records_modified_not_generated() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let box_id = make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap();
    let mut transform_rec = OpRecorder::new();
    transform_solid_in_place(&mut body, box_id, &Affine3::translation(Vec3::new(2.0, 0.0, 0.0)), &mut transform_rec).unwrap();
    let delta = transform_rec.into_delta();
    assert!(delta.generated.is_empty(), "in-place transform must never generate new entities");
    assert!(!delta.modified.is_empty());
}

/// 🪙 A cylinder of radius 1 and height 3 stretched along three directions by two factors. Volume scales by the determinant,
/// here the factor, also after every plane frame is rebuilt from its origin and normal as persistence does: plane frames stay
/// orthonormal and p-curves on their edges. A cap of area π becomes π·factor·|M⁻ᵀz|.
#[test]
fn a_stretched_cylinder_keeps_its_volume_when_its_planes_are_rebuilt_from_origin_and_normal() {
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let third = 1.0 / 14f64.sqrt();
    for direction in [Vec3::new(diagonal, diagonal, 0.0), Vec3::new(diagonal, 0.0, diagonal), Vec3::new(third, 2.0 * third, 3.0 * third)] {
        for factor in [2.0, 0.5] {
            let mut body = Body::new();
            let mut rec = OpRecorder::new();
            let pivot = direction.cross(Vec3::X).normalized().unwrap();
            let angle = direction.x.acos();
            let map = Affine3::rotation_axis_angle(pivot, -angle).compose(&Affine3::scaling(Pnt3::new(0.0, 0.0, 0.0), Vec3::new(factor, 1.0, 1.0))).compose(&Affine3::rotation_axis_angle(pivot, angle));
            let cylinder = make_cylinder(&mut body, 1.0, 3.0, &mut rec).unwrap();
            let stretched = transform_solid(&mut body, cylinder, &map, &mut rec).unwrap();
            let in_place = make_cylinder(&mut body, 1.0, 3.0, &mut rec).unwrap();
            transform_solid_in_place(&mut body, in_place, &map, &mut rec).unwrap();
            let along = direction * ((1.0 / factor - 1.0) * direction.z);
            let cap = std::f64::consts::PI * factor * (Vec3::Z + along).norm();
            for solid in [stretched, in_place] {
                let mut caps = 0;
                for face in body.solid_faces(solid) {
                    let surface = body.faces.get(face).unwrap().surface;
                    let Surface::Plane { frame } = body.surfaces.get(surface).unwrap().clone() else { continue };
                    assert!((frame.x.norm() - 1.0).abs() < 1e-9 && (frame.y.norm() - 1.0).abs() < 1e-9 && frame.x.dot(frame.y).abs() < 1e-9);
                    let mut ring = Vec::new();
                    for coedge in body.face_coedges(face) {
                        let coedge = body.coedges.get(coedge).unwrap();
                        let edge = body.edges.get(coedge.edge).unwrap();
                        let curve = body.curves3.get(edge.curve).unwrap();
                        let pcurve = body.curves2.get(coedge.pcurve.unwrap()).unwrap();
                        for step in 0..=256 {
                            let fraction = step as f64 / 256.0;
                            let uv = pcurve.eval(coedge.prange.0 + (coedge.prange.1 - coedge.prange.0) * fraction);
                            let on_edge = curve.eval(edge.range.0 + (edge.range.1 - edge.range.0) * fraction);
                            assert!(Surface::Plane { frame }.eval(uv.x, uv.y).distance(on_edge) < 1e-6, "p-curve leaves its edge at {fraction}");
                            ring.push(uv);
                        }
                    }
                    let area = 0.5 * (0..ring.len()).map(|i| ring[i].x * ring[(i + 1) % ring.len()].y - ring[(i + 1) % ring.len()].x * ring[i].y).sum::<f64>();
                    assert!((area.abs() - cap).abs() < 1e-2, "cap area {area}, expected {cap}");
                    let canonical = semio_framework_3d_brep_vector::matrix::Frame3::from_normal(frame.origin, frame.z).unwrap();
                    let turn = canonical.x.dot(frame.y).atan2(canonical.x.dot(frame.x));
                    let (sine, cosine) = turn.sin_cos();
                    let restored = semio_framework_3d_brep_vector::matrix::Frame3 { origin: canonical.origin, x: canonical.x * cosine - canonical.y * sine, y: canonical.x * sine + canonical.y * cosine, z: canonical.z };
                    assert!((restored.x - frame.x).norm() < 1e-9 && (restored.y - frame.y).norm() < 1e-9, "a rotation about the normal restores the frame");
                    caps += 1;
                }
                assert_eq!(caps, 2);
                let volume = solid_volume(&body, solid, 1e-4).unwrap();
                let expected = 3.0 * std::f64::consts::PI * factor;
                assert!((volume - expected).abs() < 1e-2, "volume {volume}, expected {expected}");
            }
        }
    }
}

/// 🧪️ A non-uniform scale yields the analytic volume of the language-agnostic `non-uniform-scale` fixture, and a cylinder
/// longer than the default converted extent keeps its far rim on its converted surface.
#[test]
fn non_uniform_scale_is_exact_at_any_length() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/non-uniform-scale/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let solid = make_cylinder(&mut body, case["radius"].as_f64().unwrap(), case["height"].as_f64().unwrap(), &mut rec).unwrap();
        let factor = |axis: usize| case["factors"][axis].as_f64().unwrap();
        let map = Affine3::scaling(Pnt3::new(0.0, 0.0, 0.0), Vec3::new(factor(0), factor(1), factor(2)));
        let outcome = transform_solid(&mut body, solid, &map, &mut rec);
        let scaled = outcome.unwrap_or_else(|error| panic!("{case}: {error}"));
        match case["farPoint"].as_array() {
            Some(far) => {
                let far = Pnt3::new(far[0].as_f64().unwrap(), far[1].as_f64().unwrap(), far[2].as_f64().unwrap());
                let height = case["height"].as_f64().unwrap();
                let reached = body.solid_faces(scaled).into_iter().any(|face| body.surfaces.get(body.faces.get(face).unwrap().surface).unwrap().eval(0.0, height).distance(far) <= 1e-6 * height);
                assert!(reached, "{case}");
            }
            None => {
                let volume = case["volume"].as_f64().unwrap();
                let got = solid_volume(&body, scaled, 1e-4).unwrap();
                assert!((got - volume).abs() <= fixture["tolerance"].as_f64().unwrap() * volume, "{case}: {got}");
            }
        }
    }
}
