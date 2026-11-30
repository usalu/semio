//! 🔺️ Sparse diff builder for `ReplaceReferenceMedia`.
use super::ReplaceReferenceMedia;
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadReferencesDelta};
use semio_s_artifact_cad_cad_model_diff::{CadOpacitySet, CadOrientationSet, CadReferencePatch, CadScaleSet};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use std::collections::BTreeMap;

//#region 🔖️Diff
pub fn diff(payload: &ReplaceReferenceMedia, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
    let Some(existing) = base.references_by_model_definition_id.get(&payload.model_definition_id).and_then(|references| references.iter().find(|reference| reference.id == payload.reference_id)) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Reference \"{}\" does not exist.", payload.reference_id), [payload.model_definition_id.clone(), payload.reference_id.clone()]);
    };
    if existing.source_url == payload.new_source_url && existing.media_kind == payload.new_media_kind && existing.orientation == payload.new_orientation && existing.scale == payload.new_scale && existing.opacity == payload.new_opacity {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Reference \"{}\" media is already up to date.", payload.reference_id));
    }
    let patch = CadReferencePatch {
        source_url: (existing.source_url != payload.new_source_url).then(|| payload.new_source_url.clone()),
        media_kind: (existing.media_kind != payload.new_media_kind).then(|| payload.new_media_kind.clone()),
        orientation: (existing.orientation != payload.new_orientation).then_some(CadOrientationSet { value: payload.new_orientation }),
        scale: (existing.scale != payload.new_scale).then_some(CadScaleSet { value: payload.new_scale }),
        opacity: (existing.opacity != payload.new_opacity).then_some(CadOpacitySet { value: payload.new_opacity }),
        ..Default::default()
    };
    protocol::MutationOutcome::new(CadDiff {
        references_by_model_definition_id: Some(BTreeMap::from([(payload.model_definition_id.clone(), CadReferencesDelta::modification(payload.reference_id.clone(), patch))])),
        ..Default::default()
    })
}
//#endregion 🔖️Diff
