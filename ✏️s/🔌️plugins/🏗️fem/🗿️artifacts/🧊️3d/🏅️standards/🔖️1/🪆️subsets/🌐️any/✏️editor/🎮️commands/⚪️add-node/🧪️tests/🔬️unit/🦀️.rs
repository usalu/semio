use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_node::*;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_frame;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_material;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_section;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_solid;
use crate::context::dispatch;
use crate::context::fem3d_empty_app;
use crate::context::Fem3dApp;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;

#[semio_framework_async_macros::async_test]
async fn add_node_action_emits_op_3d() {
    let mut app: Fem3dApp = fem3d_empty_app().await;
    dispatch(&mut app, Fem3dCommand::AddNode(AddNode { x: 1.0, y: 2.0, z: 3.0 })).await;
    let snapshot = app.snapshot().expect("snapshot");
    let node = snapshot.nodes.iter().last().expect("node added");
    assert_eq!((node.x, node.y, node.z), (1.0, 2.0, 3.0));
}

#[semio_framework_async_macros::async_test]
async fn add_material_action_emits_op_3d() {
    let mut app: Fem3dApp = fem3d_empty_app().await;
    dispatch(&mut app, Fem3dCommand::AddMaterial(add_material::AddMaterial { nu: None, rho: None, alpha: None, name: "Steel".into(), e: 2.1e11, g: 8.1e10 })).await;
    let snapshot = app.snapshot().expect("snapshot");
    assert_eq!(snapshot.materials.iter().last().expect("material added").g, 8.1e10);
}

#[semio_framework_async_macros::async_test]
async fn add_section_action_emits_op_3d() {
    let mut app: Fem3dApp = fem3d_empty_app().await;
    dispatch(&mut app, Fem3dCommand::AddSection(add_section::AddSection { name: "HEA200".into(), area: 0.00538, iy: 0.0000369, iz: 0.0000133, j: 0.0000006 })).await;
    let snapshot = app.snapshot().expect("snapshot");
    assert_eq!(snapshot.sections.last().expect("section added").j, 0.0000006);
}

#[semio_framework_async_macros::async_test]
async fn add_frame_action_emits_op_3d() {
    let mut app: Fem3dApp = fem3d_empty_app().await;
    dispatch(&mut app, Fem3dCommand::AddMaterial(add_material::AddMaterial { nu: None, rho: None, alpha: None, name: "Steel".into(), e: 2.1e11, g: 8.1e10 })).await;
    dispatch(&mut app, Fem3dCommand::AddSection(add_section::AddSection { name: "Section".into(), area: 0.01, iy: 0.001, iz: 0.001, j: 0.001 })).await;
    dispatch(&mut app, Fem3dCommand::AddNode(AddNode { x: 0.0, y: 0.0, z: 0.0 })).await;
    dispatch(&mut app, Fem3dCommand::AddNode(AddNode { x: 1.0, y: 0.0, z: 0.0 })).await;
    let snapshot = app.snapshot().expect("snapshot");
    let (start, end) = (snapshot.nodes[0].id.get().clone(), snapshot.nodes[1].id.get().clone());
    let (material_id, section_id) = (snapshot.materials[0].id.get().clone(), snapshot.sections[0].id.clone());
    dispatch(&mut app, Fem3dCommand::AddFrame(add_frame::AddFrame { start, end, material_id, section_id, roll: 0.5 })).await;
    let snapshot = app.snapshot().expect("snapshot");
    match snapshot.elements.last().expect("element added") {
        semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemElement::Frame { roll, .. } => assert_eq!(*roll, 0.5),
        _ => panic!("expected Frame"),
    }
}

#[semio_framework_async_macros::async_test]
async fn add_solid_action_emits_set_solid_3d() {
    let mut app: Fem3dApp = fem3d_empty_app().await;
    dispatch(&mut app, Fem3dCommand::AddMaterial(add_material::AddMaterial { nu: None, rho: None, alpha: None, name: "Concrete".into(), e: 3.0e10, g: 1.25e10 })).await;
    let material_id = app.snapshot().expect("snapshot").materials[0].id.get().clone();
    dispatch(&mut app, Fem3dCommand::AddSolid(add_solid::AddSolid { name: None, outline: None, holes: None, x: 0.0, y: 0.0, width: 2.0, depth: 1.0, height: 0.5, material_id, base_z: None, layers: None, mesh_size: None, axis: None })).await;
    let snapshot = app.snapshot().expect("snapshot");
    let solid = snapshot.solids.last().expect("solid added");
    assert_eq!(solid.outline, vec![[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0]]);
    assert_eq!(solid.height, 0.5);
    assert_eq!(solid.layers, 1);
}
