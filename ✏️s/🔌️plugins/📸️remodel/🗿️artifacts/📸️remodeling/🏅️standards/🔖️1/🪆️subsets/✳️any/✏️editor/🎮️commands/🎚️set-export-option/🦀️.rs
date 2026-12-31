//! 🎚️ Remodeling play app command — `set-export-option`: one of the unit, up axis and texture size every row of the
//! Export panel exports with. The editor keeps the choice; nothing about it is stored.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-export-option")]
pub struct SetExportOption {
    pub option: String,
    pub value: String,
}

/// 🫧️ The document is untouched; the editor applies the choice to its transient state.
pub fn handle(_payload: &SetExportOption, _doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    Ok(Emit::default())
}
