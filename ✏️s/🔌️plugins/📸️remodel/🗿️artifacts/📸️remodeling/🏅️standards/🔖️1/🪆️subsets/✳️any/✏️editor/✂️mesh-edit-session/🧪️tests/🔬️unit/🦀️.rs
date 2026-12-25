//! 🧪️ Laws of the mesh edit pipeline over the language-neutral fixture.

use super::*;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{remodeling_display_faces, REMODELING_VIEW_TRIANGLES_MAX};
use protocol::ColdMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{resolve_bounded_remodeling_mesh, MeshSource};
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::model::windows::model::config::RemodelingMeshEditSettings;

fn apply(scene: &mut RemodelingSnapshot, op: &RemodelingMutation) {
    *scene = protocol::apply_diff_cold(op.diff(scene).diff(), scene).expect("fixture op applies");
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture")
}

fn stored_scene(fixture: &serde_json::Value) -> RemodelingSnapshot {
    let numbers = |value: &serde_json::Value| value.as_array().expect("row").iter().flat_map(|row| row.as_array().expect("triple").iter()).map(|number| number.as_f64().expect("number")).collect::<Vec<_>>();
    let positions: Vec<f32> = numbers(&fixture["positions"]).into_iter().map(|value| value as f32).collect();
    let color: Vec<f32> = fixture["colors"].as_array().expect("colour").iter().map(|value| value.as_f64().expect("channel") as f32).collect();
    let mesh = MeshData { colors: color.repeat(positions.len() / 3), indices: numbers(&fixture["triangles"]).into_iter().map(|value| value as u32).collect(), positions, ..MeshData::default() };
    let mut leaves = MeshLeaves::new(mesh).expect("storable");
    while leaves.step() {}
    let (content_id, count, ops) = leaves.finish().expect("within envelope");
    let mut scene = RemodelingSnapshot::default();
    for op in &ops {
        apply(&mut scene, op);
    }
    apply(&mut scene, &replace_mesh_result(Box::new(RemodelingMesh { mesh: remodeling_mesh_content_handle(&content_id, count), source: MeshSource::Reconstructed, texture_asset_id: Some("texture".into()), watertight: None })));
    scene
}

fn settings(case: &serde_json::Value) -> RemodelingMeshEditSettings {
    ["operation", "minTriangles", "maxRimVertices"].into_iter().fold(RemodelingMeshEditSettings::default(), |settings, field| match &case[field] {
        serde_json::Value::Null => settings,
        serde_json::Value::String(value) => settings.with(field, value).expect("fixture setting"),
        value => settings.with(field, &value.to_string()).expect("fixture setting"),
    })
}

fn run(scene: &mut RemodelingSnapshot, plan: impl Into<MeshEditPlan>) -> Option<EditReport> {
    let mut pipeline = MeshEditPipeline::new(Arc::new(scene.clone()), plan).expect("admitted");
    let mut report = None;
    loop {
        match pipeline.advance().expect("unit") {
            MeshEditYield::Edited(edited) => report = Some(edited),
            MeshEditYield::Op(op) => apply(scene, &op),
            MeshEditYield::Done | MeshEditYield::Unchanged => return report,
            MeshEditYield::Working | MeshEditYield::Loaded { .. } => {}
        }
    }
}

#[test]
fn every_fixture_case_stores_the_expected_mesh_and_keeps_the_texture() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().expect("cases") {
        let mut scene = stored_scene(&fixture);
        let report = run(&mut scene, settings(case).operation(None).expect("operation")).expect("edit report");
        assert_eq!(report.triangles_after as u64, case["trianglesAfter"].as_u64().unwrap(), "{case}");
        assert_eq!(report.holes_filled as u64, case["holesFilled"].as_u64().unwrap(), "{case}");
        assert_eq!(report.components_removed as u64, case["componentsRemoved"].as_u64().unwrap(), "{case}");
        let mesh = resolve_bounded_remodeling_mesh(&scene.durable_artifacts, &scene.results.mesh.mesh).expect("stored result");
        assert_eq!(mesh.indices.len() as u64 / 3, case["trianglesAfter"].as_u64().unwrap(), "{case}");
        assert_eq!(mesh.colors.len(), mesh.positions.len(), "{case}");
        assert_eq!(scene.results.mesh.texture_asset_id.as_deref(), Some("texture"), "{case}");
        assert!(scene.results.mesh.watertight.is_none());
    }
}

#[test]
fn a_document_without_a_stored_mesh_and_a_bad_setting_are_refused() {
    assert_eq!(MeshEditPipeline::new(Arc::new(RemodelingSnapshot::default()), MeshEditOperation::FlipNormals).err(), Some(MeshEditRunReason::NoMesh));
    let settings = RemodelingMeshEditSettings::default();
    assert!(settings.with("iterations", "0").is_none());
    assert!(settings.with("operation", "deleteFaces").is_none());
    assert!(settings.with("mu", "0.2").is_none());
}

#[test]
fn abandoning_a_run_changes_nothing() {
    let scene = stored_scene(&fixture());
    let before = scene.clone();
    let mut pipeline = MeshEditPipeline::new(Arc::new(scene.clone()), MeshEditOperation::FlipNormals).expect("admitted");
    pipeline.advance().expect("first unit");
    drop(pipeline);
    assert_eq!(scene, before);
}

#[test]
fn faces_picked_on_the_display_copy_delete_their_stored_triangles_only_on_the_same_mesh() {
    let fixture = fixture();
    let mut scene = stored_scene(&fixture);
    let before = resolve_bounded_remodeling_mesh(&scene.durable_artifacts, &scene.results.mesh.mesh).expect("stored mesh").indices.len() / 3;
    let key = mesh_key(&scene.results.mesh.mesh.child_id);
    let foreign = MeshEditPlan::DeleteFaces { mesh: mesh_key("other"), faces: vec![0] };
    let mut pipeline = MeshEditPipeline::new(Arc::new(scene.clone()), foreign).expect("admitted");
    let refusal = loop {
        if let Err(reason) = pipeline.advance() {
            break reason;
        }
    };
    assert_eq!(refusal, MeshEditRunReason::InvalidSettings);
    let report = run(&mut scene, MeshEditPlan::DeleteFaces { mesh: key, faces: vec![0, 1] }).expect("edit report");
    assert_eq!((report.triangles_before, report.triangles_after), (before, before - 2));
}

#[test]
fn every_triangle_of_a_reduced_display_copy_has_a_face_and_every_face_a_triangle() {
    let side = 221u32;
    let positions = (0..side * side).flat_map(|at| [(at % side) as f32, (at / side) as f32, 0.0]).collect();
    let indices: Vec<u32> = (0..side - 1).flat_map(|row| (0..side - 1).map(move |column| row * side + column)).flat_map(|at| [at, at + 1, at + side, at + 1, at + side + 1, at + side]).collect();
    let mesh = MeshData { positions, indices, ..MeshData::default() };
    let display = remodeling_display_faces(&mesh);
    let faces = display.indices.len() / 3;
    assert!(faces > 0 && faces <= REMODELING_VIEW_TRIANGLES_MAX && faces < mesh.indices.len() / 3);
    assert_eq!(display.owners.len(), mesh.indices.len() / 3);
    let owned: std::collections::BTreeSet<u32> = display.owners.iter().copied().collect();
    assert_eq!(owned.into_iter().collect::<Vec<_>>(), (0..faces as u32).collect::<Vec<_>>());
}
