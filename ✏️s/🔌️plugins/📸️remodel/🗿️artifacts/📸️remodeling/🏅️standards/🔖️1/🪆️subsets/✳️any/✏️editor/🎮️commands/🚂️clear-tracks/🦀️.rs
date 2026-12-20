//! 🧹️ 🧹️ Remodeling play app commands command — `clear-tracks`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::replace_tracks::replace_tracks;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "clear-tracks")]
pub struct ClearTracks {}

pub fn handle(_payload: &ClearTracks, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    if doc.snapshot.results.tracks.is_empty() { return Ok(Emit::default()); }
    Ok(Emit::mutations(vec![replace_tracks(Vec::new())]))
}
