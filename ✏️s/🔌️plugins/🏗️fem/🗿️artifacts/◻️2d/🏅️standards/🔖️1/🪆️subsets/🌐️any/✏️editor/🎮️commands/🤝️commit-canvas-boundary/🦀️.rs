//! 🤝️ Fem2d play app command — `commit-canvas-boundary`: publishes a released boundary drag against the exact revision it started from.

pub use semio_s_artifact_fem_2d_editor_interaction::editor::fem2d::interaction::canvas_gesture::CanvasBoundaryCommit;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

pub fn handle(payload: &CanvasBoundaryCommit, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let operation = doc.operation()?;
    let revision: String = operation.canonical_base_revision.iter().map(|byte| format!("{byte:02x}")).collect();
    if payload.document_id != operation.parent_document_id || payload.revision != revision || !doc.snapshot.regions.iter().any(|region| region.id == payload.change.id) {
        return Err(Fault::from("fem2d.boundary.stale"));
    }
    Ok(Emit::mutations(vec![Fem2dMutation::ChangeRegion(payload.change.clone())]))
}
