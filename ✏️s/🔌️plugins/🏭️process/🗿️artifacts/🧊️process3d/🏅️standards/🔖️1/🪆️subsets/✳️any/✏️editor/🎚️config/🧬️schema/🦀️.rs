//! 🧬️ schema leaf
use framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.process.3d.config")]
pub struct Process3dConfig {
    #[state(config)]
    pub engagement_input: String,
    #[state(config)]
    pub camera_position: [f64; 3],
    #[state(config)]
    pub camera_target: [f64; 3],
    #[state(config)]
    pub camera_fov: f64,
    #[state(config)]
    pub sun_enabled: bool,
    #[state(config)]
    pub sun_azimuth: f64,
    #[state(config)]
    pub sun_elevation: f64,
    #[state(config)]
    pub sun_intensity: f64,
    #[state(config)]
    pub sun_color: String,
    #[state(config)]
    pub workshop_catalog: Vec<String>,
    #[state(config)]
    pub resolved_up_to: Option<usize>,
    #[state(config)]
    pub utility_request_window_id: String,
    #[state(config)]
    pub utility_request: String,
    #[state(config)]
    pub utility_request_revision: u32,
    #[state(config)]
    pub isolated_piece: Option<String>,
}

//#region 🔖️AppSchemaDescriptor
/// 📎 `s.process.3d`'s config and presence schema, owned by this leaf.
pub fn app_schema_descriptor() -> semio_framework_schema_registry::AppSchemaDescriptor {
    semio_framework_schema_registry::AppSchemaDescriptor {
        id: "s.process.3d",
        config: semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("./🦀️.rs"), typescript: include_str!("./🟦️.ts"), graphql: include_str!("./🔗️.graphql"), json_schema: include_str!("./🔣️.json"), proto: include_str!("./🛰️.proto")
        },
        presence: semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("../../👥️presence/🧬️schema/🦀️.rs"),
            typescript: include_str!("../../👥️presence/🧬️schema/🟦️.ts"),
            graphql: include_str!("../../👥️presence/🧬️schema/🔗️.graphql"),
            json_schema: include_str!("../../👥️presence/🧬️schema/🔣️.json"),
            proto: include_str!("../../👥️presence/🧬️schema/🛰️.proto"),
        },
    }
}
//#endregion 🔖️AppSchemaDescriptor
