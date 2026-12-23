//! 🧬️ Forms app configuration schema leaf.

use framework_schema::ArtifactSchema;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, ArtifactSchema, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.forms.forms.config")]
pub struct FormsConfig {
    #[state(config)]
    pub contributions_json: String,
    #[state(config)]
    #[value(default, skip_serializing_if = "String::is_empty")]
    pub import_preview: String,
    #[state(config)]
    #[value(default, skip_serializing_if = "String::is_empty")]
    pub import_document: String,
    #[state(config)]
    #[value(default, skip_serializing_if = "is_zero")]
    pub viewer_screen: u32,
    #[state(config)]
    #[value(default, skip_serializing_if = "is_zero")]
    pub viewer_page: u32,
    #[state(config)]
    #[value(default, skip_serializing_if = "String::is_empty")]
    pub outline_search: String,
}

fn is_zero(value: &u32) -> bool { *value == 0 }

pub fn app_schema_descriptor() -> ::semio_framework_schema_registry::AppSchemaDescriptor {
    ::semio_framework_schema_registry::AppSchemaDescriptor {
        id: "s.forms.forms",
        config: ::semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
        presence: ::semio_framework_schema_registry::FacetLeaves { rust: "", typescript: "", graphql: "", json_schema: "", proto: "" },
    }
}
