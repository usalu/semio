//! 🔺️ Diff for `RemoveContent`. A missing entry ⇒ Error `mutation.target-missing`; `from` past the stored
//! leaf count ⇒ Error `mutation.target-mismatch`; an assembly reference blocks a real truncation.
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingContentRow;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &crate::standards::v1::subsets::any::schema::mutations::remove_content::component::RemoveContent, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
    let target = [payload.content_id.clone()];
    let Some(artifact) = base.durable_artifacts.get(&payload.content_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Content \"{}\" does not exist.", payload.content_id), target);
    };
    let stored = artifact.chunks.len() as u64;
    if payload.from > stored {
        return protocol::MutationOutcome::error("mutation.target-mismatch", format!("Content \"{}\" stores only {stored} leaves.", payload.content_id), target);
    }
    if payload.from == stored {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Content \"{}\" stores no leaf from {stored} on.", payload.content_id));
    }
    if base.component_assembly.as_ref().is_some_and(|assembly| assembly.references_mesh_content(&payload.content_id)) {
        return protocol::MutationOutcome::error("mutation.target-referenced", "A component definition still references this mesh content.", target);
    }
    protocol::MutationOutcome::new(RemodelingDiff::content_rows(vec![RemodelingContentRow::Truncate { id: payload.content_id.clone(), from: payload.from }]))
}
//#endregion 🔖️Diff
