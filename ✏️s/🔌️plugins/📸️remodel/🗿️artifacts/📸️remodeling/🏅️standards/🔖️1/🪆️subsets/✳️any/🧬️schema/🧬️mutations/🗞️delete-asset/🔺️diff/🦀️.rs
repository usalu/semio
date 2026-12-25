//! 🔺️ Sparse diff builder for `DeleteAsset`. A missing key ⇒ Error `mutation.target-missing`; an
//! asset any stream frame, the mesh texture, a geo product or a frame prior (frame, depth, confidence or mask) still names ⇒ Error
//! `mutation.target-referenced` — the same ownership rule `delete-stream` and `delete-camera-calibration`
//! follow. Removing the last asset binding also releases the durable leaf.
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingContentDelta;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingContentRow;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingRow;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingRows;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifact;

pub(crate) fn unshared_asset_content<'a>(base: &'a RemodelingSnapshot, key: &str, content_id: &str) -> Option<&'a RemodelingDurableArtifact> {
    base.durable_artifacts.get(content_id).filter(|_| !base.assets.iter().any(|(other, handle)| other != key && handle.child_id == content_id))
}

//#region 🔖️Diff
pub fn diff(payload: &crate::standards::v1::subsets::any::schema::mutations::delete_asset::component::DeleteAsset, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
    let Some(handle) = base.assets.get(&payload.key) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Asset \"{}\" does not exist.", payload.key), [payload.key.clone()]);
    };
    let mut referencing: Vec<String> = base.streams.iter().filter(|stream| stream.frames.iter().any(|frame| frame.asset_id == payload.key)).map(|stream| stream.id.clone()).collect();
    if base.results.mesh.texture_asset_id.as_deref() == Some(payload.key.as_str()) {
        referencing.push("results.mesh.textureAssetId".to_string());
    }
    if let Some(geo) = &base.results.geo {
        for (lane, asset_id) in [("dsm", &geo.dsm_asset_id), ("dtm", &geo.dtm_asset_id), ("ortho", &geo.ortho_asset_id)] {
            if asset_id.as_deref() == Some(payload.key.as_str()) {
                referencing.push(format!("results.geo.{lane}AssetId"));
            }
        }
    }
    referencing.extend(base.frame_priors.iter().filter(|prior| prior.referenced_assets().any(|asset_id| *asset_id == payload.key)).map(|prior| format!("framePriors/{}", prior.asset_id)));
    if !referencing.is_empty() {
        return protocol::MutationOutcome::error("mutation.target-referenced", format!("Asset \"{}\" is still referenced by {} place(s) in the document.", payload.key, referencing.len()), referencing);
    }
    let content = unshared_asset_content(base, &payload.key, &handle.child_id).map(|_| vec![RemodelingContentRow::Truncate { id: handle.child_id.clone(), from: 0 }]);
    protocol::MutationOutcome::new(RemodelingDiff {
        assets: Some(RemodelingRows { rows: vec![RemodelingRow::Remove { key: payload.key.clone() }] }),
        durable_artifacts: content.map(|rows| RemodelingContentDelta { rows }),
        ..Default::default()
    })
}
//#endregion 🔖️Diff
