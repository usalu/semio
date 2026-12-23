//! 🪓️ Laws of [`split_planar_face_by_line`] on faces the primitives build.

use semio_framework_3d_brep_construction::euler::split_planar_face_by_line;
use semio_framework_3d_brep_construction::primitives::{make_planar_face_from_wire, make_rectangle_wire};
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_validation::validate_body;
use semio_framework_3d_brep_vector::{Pnt3, Vec3};

#[semio_framework_async_macros::async_test]
async fn split_rectangle_face_into_two() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let wire = make_rectangle_wire(&mut body, 2.0, 2.0, &mut rec).unwrap();
    let face = make_planar_face_from_wire(&mut body, &wire, Pnt3::new(0.0, 0.0, 0.0), Vec3::Z, &mut rec).unwrap();
    let (f0, f1) = split_planar_face_by_line(&mut body, face, Pnt3::new(1.0, -1.0, 0.0), Pnt3::new(1.0, 3.0, 0.0)).unwrap();
    assert_ne!(f0, f1);
    assert!(body.faces.contains(f0));
    assert!(body.faces.contains(f1));
    let loop0 = body.faces.get(f0).unwrap().outer.unwrap();
    let loop1 = body.faces.get(f1).unwrap().outer.unwrap();
    assert_eq!(body.loop_coedges(loop0).len(), 4);
    assert_eq!(body.loop_coedges(loop1).len(), 4);
    assert_eq!(body.faces.len(), 2);
    assert_eq!(body.edges.len(), 7);
    let issues = validate_body(&body);
    assert!(issues.is_empty(), "validate_body issues: {:?}", issues.iter().map(|i| format!("{}:{}:{}", i.entity, i.code, i.message)).collect::<Vec<_>>());
}

#[semio_framework_async_macros::async_test]
async fn split_rejects_non_cutting_line() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let wire = make_rectangle_wire(&mut body, 2.0, 2.0, &mut rec).unwrap();
    let face = make_planar_face_from_wire(&mut body, &wire, Pnt3::new(0.0, 0.0, 0.0), Vec3::Z, &mut rec).unwrap();
    let err = split_planar_face_by_line(&mut body, face, Pnt3::new(3.0, 0.0, 0.0), Pnt3::new(3.0, 2.0, 0.0)).unwrap_err();
    assert!(matches!(err, KernelError::Operation(_)));
}
