use semio_s_artifact_cad_cad_config::{CadDislocateOptions, CadSunConfig};
use semio_s_artifact_cad_cad_model::snapshot::CadCamera;
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct CadWorldWindowConfig {
    pub camera: CadCamera,
    pub sun: CadSunConfig,
    pub dislocate_options: CadDislocateOptions,
    #[value(default, skip_serializing_if = "String::is_empty")]
    pub active_plane_id: String,
}
