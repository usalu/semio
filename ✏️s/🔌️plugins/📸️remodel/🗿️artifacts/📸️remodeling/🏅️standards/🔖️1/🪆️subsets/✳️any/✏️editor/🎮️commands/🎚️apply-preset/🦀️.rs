//! 🎚️ Remodeling play app command — `apply-preset`: lays one preset over the settings as a single undoable edit.

use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::params::{apply_preset, presets};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_dense_params::update_dense_params;
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_feature_params::update_feature_params;
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_ingest_params::update_ingest_params;
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_mesh_params::update_mesh_params;
use semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_sfm_params::update_sfm_params;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "apply-preset")]
pub struct ApplyPreset {
    pub preset: String,
}

/// 🎚️ Emits one update per settings record the preset changes; an unknown preset is refused.
pub fn handle(payload: &ApplyPreset, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let current = &doc.snapshot.params;
    let preset = presets().into_iter().find(|preset| preset.id == payload.preset).ok_or_else(|| Fault::from("remodeling.preset.unknown"))?;
    let next = apply_preset(current, &preset).ok_or_else(|| Fault::from("remodeling.preset.invalid"))?;
    let mut mutations = Vec::new();
    if next.ingest != current.ingest {
        mutations.push(update_ingest_params(next.ingest));
    }
    if next.feature != current.feature {
        mutations.push(update_feature_params(next.feature));
    }
    if next.sfm != current.sfm {
        mutations.push(update_sfm_params(next.sfm));
    }
    if next.dense != current.dense {
        mutations.push(update_dense_params(next.dense));
    }
    if next.mesh != current.mesh {
        mutations.push(update_mesh_params(next.mesh));
    }
    Ok(Emit::mutations(mutations))
}
