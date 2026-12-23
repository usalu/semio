//! ⏯️ `play-frames`: play or pause the Frames window's cursor. Without `playback` it is a press of the toggle;
//! with it, the host timer of that playback generation coming due for the window `window_id`. The editor turns
//! it into the window's cursor, the time cursor and the next timer.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "play-frames")]
pub struct PlayFrames {
    #[value(default)]
    pub window_id: Option<String>,
    #[value(default)]
    pub playback: Option<u32>,
}

pub fn handle(_payload: &PlayFrames, _doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    Ok(Emit::default())
}
