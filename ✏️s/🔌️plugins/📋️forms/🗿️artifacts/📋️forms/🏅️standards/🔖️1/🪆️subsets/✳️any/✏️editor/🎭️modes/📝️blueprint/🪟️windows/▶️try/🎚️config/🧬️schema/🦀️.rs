//! 🎚️ Forms Try exact-window configuration schema.

use framework_schema::ArtifactSchema;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.forms.forms.try-window-config")]
pub struct FormsTryWindowConfig {
    #[state(config)]
    pub current_step_index: u32,
    #[state(config)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub submitted_response_id: Option<String>,
    #[state(config)]
    pub current_page: u32,
    #[state(config)]
    pub started: bool,
    #[state(config)]
    pub reviewing: bool,
    #[state(config)]
    pub attempted: bool,
    #[state(config)]
    pub refusals: u32,
    #[state(config)]
    pub seen_json: String,
    #[state(config)]
    pub answers_json: String,
    #[state(config)]
    pub shuffle_seed: u32,
    #[state(config)]
    pub delivered: bool,
}
