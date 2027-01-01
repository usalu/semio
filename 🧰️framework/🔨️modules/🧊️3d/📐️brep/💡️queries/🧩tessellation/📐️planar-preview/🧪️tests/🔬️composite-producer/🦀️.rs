//! 🧪️ Each composite face producer yields under one-turn grants.

use semio_framework_3d_brep_axial_face_preview::{CompositeFaceEvent, CompositeFaceKind, CompositeFaceWalk};
use semio_framework_3d_brep_construction::primitives::make_cylinder;
use semio_framework_3d_brep_planar_preview::{CompositeFaceProducer, CompositeFaceProducerStep, CompositeSolidPreview};
use semio_framework_3d_brep_representation::topology::{Body, history::OpRecorder};
use semio_framework_value::{RetainedCloneGrant, RetirementDemand};

fn grant(d: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }
}

#[test]
fn cylinder_parts_are_produced_with_paid_turns() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🪟️axial-face-preview/🧪️tests/🧫️fixtures/composite-face-walk.json")).unwrap();
    let shape = &fixture["cylinder"];
    let mut body = Body::new();
    let solid = make_cylinder(&mut body, shape["radius"].as_f64().unwrap(), shape["height"].as_f64().unwrap(), &mut OpRecorder::new()).unwrap();
    let mut walk = CompositeFaceWalk::new(solid, 7);
    let mut counts = [0usize; 2];
    for _ in 0..32 {
        let d = walk.demand(&body).unwrap();
        match walk.step(&body, solid, 7, grant(d)).unwrap().0 {
            CompositeFaceEvent::Face(face, kind) => {
                let mut producer = CompositeFaceProducer::new(face, kind, 7, 0.01).unwrap();
                let mut completed = false;
                for _ in 0..100_000 {
                    let d = producer.demand(&body, face, 7).unwrap();
                    let zero = producer.step(&body, face, 7, RetainedCloneGrant::default()).unwrap();
                    assert_eq!(zero.1.copied_items, 0);
                    assert!(producer.step(&body, face, 8, grant(d)).is_err());
                    let (step, receipt) = producer.step(&body, face, 7, grant(d)).unwrap();
                    assert!(receipt.fits(grant(d)));
                    match step {
                        CompositeFaceProducerStep::Working => {},
                        CompositeFaceProducerStep::Unsupported => panic!("cylinder face was unsupported"),
                        CompositeFaceProducerStep::Ready(mesh) => {
                            mesh.validate_component_references().unwrap();
                            assert!(!mesh.indices.is_empty());
                            counts[match kind { CompositeFaceKind::Planar => 0, CompositeFaceKind::Axial => 1 }] += 1;
                            completed = true;
                            break;
                        }
                    }
                }
                assert!(completed);
            },
            CompositeFaceEvent::Pending => {},
            CompositeFaceEvent::End => break,
            CompositeFaceEvent::Unsupported(_) => panic!("cylinder traversal unsupported"),
        }
    }
    assert_eq!(counts, [shape["faceKinds"]["planar"].as_u64().unwrap() as usize, shape["faceKinds"]["axial"].as_u64().unwrap() as usize]);
}

#[test]
fn cylinder_composite_is_bounded_and_keeps_face_picks() {
    let mut body = Body::new();
    let solid = make_cylinder(&mut body, 1.0, 2.0, &mut OpRecorder::new()).unwrap();
    let mut preview = CompositeSolidPreview::new(solid, 11, 0.01).unwrap();
    for _ in 0..300_000 {
        let d = preview.demand(&body, solid, 11).unwrap();
        assert_eq!(preview.step(&body, solid, 11, RetainedCloneGrant::default()).unwrap().1.copied_items, 0);
        assert!(preview.step(&body, solid, 12, grant(d)).is_err());
        let (output, receipt) = preview.step(&body, solid, 11, grant(d)).unwrap();
        assert!(receipt.fits(grant(d)));
        if let Some(mesh) = output {
            mesh.validate_component_references().unwrap();
            assert_eq!(mesh.component_references["face"].len(), 3);
            assert!(!mesh.indices.is_empty());
            assert!(preview.is_done());
            return;
        }
    }
    panic!("composite preview stalled");
}
