//! 🖱️ Remodeling play app commands command — `world-pointer-down/move/up`: the World3d pointer session a face gesture is
//! drawn with. `position` lies on the screen-aligned plane the Model window declares; `camera` is the pose the gesture was
//! drawn with (eye, target, up, 1 for orthographic), empty from a host that does not send it.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "world-pointer-down")]
pub struct WorldPointerDown {
    pub position: Vec<f64>,
    pub units_per_pixel: f64,
    pub shift_key: bool,
    pub ctrl_key: bool,
    pub camera: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "world-pointer-move")]
pub struct WorldPointerMove {
    pub position: Vec<f64>,
    pub units_per_pixel: f64,
    pub shift_key: bool,
    pub ctrl_key: bool,
    pub camera: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "world-pointer-up")]
pub struct WorldPointerUp {
    pub position: Vec<f64>,
    pub units_per_pixel: f64,
    pub shift_key: bool,
    pub ctrl_key: bool,
    pub camera: Vec<f64>,
}

pub fn handle<P>(_payload: &P, _doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    Ok(Emit::default())
}
