use crate::context::{dispatch, dispatch_refused, fem2d_app, history_verb};
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_support::AddSupport;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::patch_support::PatchSupport;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemDof, FemSupportSpring};

fn spring(node: &str, fixed: Vec<FemDof>, tx: Option<f64>, rz: Option<f64>) -> AddSupport {
    AddSupport { node_id: node.into(), fixed, spring_tx: tx, spring_ty: None, spring_rz: rz }
}

#[semio_framework_async_macros::async_test]
async fn add_support_adds_an_elastic_support_and_undo_removes_it_2d() {
    let mut app = fem2d_app();
    let count = app.snapshot_ref().supports.len();
    dispatch(&mut app, Fem2dCommand::AddSupport(spring("p8_l1", vec![FemDof::Ty], Some(5.0e6), Some(2.0e4)))).await;
    let added = app.snapshot_ref().supports.last().expect("added").clone();
    assert_eq!((added.node_id.as_str(), added.fixed.clone(), added.spring), ("p8_l1", vec![FemDof::Ty], FemSupportSpring { tx: 5.0e6, ty: 0.0, rz: 2.0e4 }));
    history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot_ref().supports.len(), count);
}

#[semio_framework_async_macros::async_test]
async fn add_support_refuses_a_spring_on_a_restrained_dof_and_a_negative_stiffness_2d() {
    let mut app = fem2d_app();
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddSupport(spring("p8_l1", vec![FemDof::Tx], Some(5.0e6), None))).await, "fem2d.support.invalid");
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::AddSupport(spring("p8_l1", vec![], Some(-1.0), None))).await, "fem2d.support.invalid");
}

#[semio_framework_async_macros::async_test]
async fn patch_support_sets_and_undoes_a_spring_stiffness_and_refuses_an_overlap_2d() {
    let mut app = fem2d_app();
    dispatch(&mut app, Fem2dCommand::PatchSupport(PatchSupport { id: "s2".into(), field: "springTx".into(), value: "750000".into() })).await;
    let read = |app: &crate::context::Fem2dApp| app.snapshot_ref().supports.iter().find(|support| support.id == "s2").expect("s2").spring;
    assert_eq!(read(&app).tx, 750000.0);
    history_verb(&mut app, "undo").await;
    assert_eq!(read(&app).tx, 0.0);
    assert_eq!(dispatch_refused(&mut app, Fem2dCommand::PatchSupport(PatchSupport { id: "s2".into(), field: "springTy".into(), value: "1".into() })).await, "fem2d.support.invalid", "s2 restrains Ty");
}
