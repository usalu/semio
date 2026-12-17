use crate::context::{dispatch, dispatch_refused, fem3d_demo_app, history_verb};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_face_support::AddFaceSupport;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_support::PatchSupport;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemSupport, FemSupportFace, FemSupportSpring};

fn clamp(solid: &str, face: u32, fixed: Vec<FemDof>) -> AddFaceSupport {
    AddFaceSupport { solid_id: solid.into(), face, fixed, ..Default::default() }
}

fn supports(app: &crate::context::Fem3dApp) -> Vec<FemSupport> {
    app.snapshot().expect("snapshot").supports.clone()
}

#[semio_framework_async_macros::async_test]
async fn add_face_support_clamps_a_face_with_a_spring_and_undo_removes_it_3d() {
    let mut app = fem3d_demo_app().await;
    let count = supports(&app).len();
    dispatch(&mut app, Fem3dCommand::AddFaceSupport(AddFaceSupport { spring_tz: Some(3.0e7), ..clamp("sol1", 2, vec![FemDof::Tx, FemDof::Ty]) })).await;
    let added = supports(&app).last().expect("added").clone();
    assert_eq!((added.node_id.as_str(), added.fixed.clone(), added.face.clone(), added.spring), ("", vec![FemDof::Tx, FemDof::Ty], FemSupportFace { solid_id: "sol1".into(), index: 2 }, FemSupportSpring { tz: 3.0e7, ..Default::default() }));
    history_verb(&mut app, "undo").await;
    assert_eq!(supports(&app).len(), count);
}

#[semio_framework_async_macros::async_test]
async fn add_face_support_refuses_an_unknown_solid_face_a_rotation_and_a_spring_on_a_restrained_dof_3d() {
    let mut app = fem3d_demo_app().await;
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddFaceSupport(clamp("nowhere", 0, vec![FemDof::Tx]))).await.contains("fem3d.reference.solid-unknown"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddFaceSupport(clamp("sol1", 99, vec![FemDof::Tx]))).await.contains("fem3d.face-load.face-unknown"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddFaceSupport(clamp("sol1", 0, vec![FemDof::Rx]))).await.contains("fem3d.support.invalid"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddFaceSupport(AddFaceSupport { spring_tx: Some(1.0), ..clamp("sol1", 0, vec![FemDof::Tx]) })).await.contains("fem3d.support.invalid"));
}

#[semio_framework_async_macros::async_test]
async fn patch_support_moves_a_face_support_to_another_face_and_back_3d() {
    let mut app = fem3d_demo_app().await;
    dispatch(&mut app, Fem3dCommand::AddFaceSupport(clamp("sol1", 2, vec![FemDof::Tz]))).await;
    let id = supports(&app).last().expect("added").id.clone();
    dispatch(&mut app, Fem3dCommand::PatchSupport(PatchSupport { id: id.clone(), field: "faceIndex".into(), value: "0".into() })).await;
    assert_eq!(supports(&app).last().expect("patched").face.index, 0);
    assert!(dispatch_refused(&mut app, Fem3dCommand::PatchSupport(PatchSupport { id: id.clone(), field: "faceIndex".into(), value: "99".into() })).await.contains("fem3d.face-load.face-unknown"));
    history_verb(&mut app, "undo").await;
    assert_eq!(supports(&app).last().expect("undone").face.index, 2);
}
