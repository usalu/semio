use crate::context::{dispatch, dispatch_refused, fem3d_demo_app, history_verb};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_support::AddSupport;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_support::PatchSupport;

fn spring(node: &str, fixed: &[FemDof]) -> AddSupport {
    AddSupport { node_id: node.into(), fixed: fixed.to_vec(), spring_tx: None, spring_ty: None, spring_tz: Some(2.0e6), spring_rx: None, spring_ry: Some(3.0e5), spring_rz: None }
}

#[semio_framework_async_macros::async_test]
async fn add_support_with_springs_stores_them_and_undo_removes_the_support_3d() {
    let mut app = fem3d_demo_app().await;
    let before = app.snapshot().expect("snapshot").supports.len();
    dispatch(&mut app, Fem3dCommand::AddSupport(spring("n20_l1", &[FemDof::Tx, FemDof::Ty]))).await;
    let added = app.snapshot().expect("snapshot").supports.last().expect("added support").clone();
    assert_eq!(added.node_id, "n20_l1");
    assert_eq!((added.spring.tz, added.spring.ry, added.spring.tx), (2.0e6, 3.0e5, 0.0));
    history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot().expect("snapshot").supports.len(), before);
}

#[semio_framework_async_macros::async_test]
async fn add_support_refuses_a_spring_on_a_restrained_dof_and_a_negative_stiffness_3d() {
    let mut app = fem3d_demo_app().await;
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddSupport(spring("n20_l1", &[FemDof::Tz]))).await.contains("fem3d.support.invalid"));
    assert!(dispatch_refused(&mut app, Fem3dCommand::AddSupport(AddSupport { spring_tz: Some(-1.0), ..spring("n20_l1", &[FemDof::Tx]) })).await.contains("fem3d.support.invalid"));
}

#[semio_framework_async_macros::async_test]
async fn patch_support_sets_a_spring_undoes_it_and_refuses_an_overlap_3d() {
    let mut app = fem3d_demo_app().await;
    dispatch(&mut app, Fem3dCommand::AddSupport(AddSupport { spring_tz: None, spring_ry: None, ..spring("n20_l1", &[FemDof::Tx, FemDof::Ty]) })).await;
    let id = app.snapshot().expect("snapshot").supports.last().expect("support").id.clone();
    dispatch(&mut app, Fem3dCommand::PatchSupport(PatchSupport { id: id.clone(), field: "springTz".into(), value: "5000".into() })).await;
    let read = |app: &crate::context::Fem3dApp| app.snapshot().expect("snapshot").supports.iter().find(|row| row.id == id).expect("support").spring.tz;
    assert_eq!(read(&app), 5000.0);
    history_verb(&mut app, "undo").await;
    assert_eq!(read(&app), 0.0);
    dispatch(&mut app, Fem3dCommand::PatchSupport(PatchSupport { id: id.clone(), field: "springRz".into(), value: "100".into() })).await;
    assert!(dispatch_refused(&mut app, Fem3dCommand::PatchSupport(PatchSupport { id, field: "rz".into(), value: "true".into() })).await.contains("fem3d.support.invalid"));
}
