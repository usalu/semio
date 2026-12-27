//! 📜️ The Stdio artifact catalog commitment derived from the composition's selected schemas.

use semio_plugin::PluginAssemblyError;
pub use semio_hub_stdio_catalog_projection::{component_package_id, native_artifact_catalog_dependency, validate_native_artifact_catalog_dependency};

/// 📚️ Schema exports authored by this concrete deployment owner.
pub const CATALOG_SCHEMA_DOCUMENTS: semio_framework_schema_registry::ScopeSchemaExports = semio_framework_schema_registry::ScopeSchemaExports {
    scope: "hub.compositions.stdio.catalog",
    exports: &[semio_framework_schema_registry::SchemaExport { id: "schema", leaves: semio_framework_schema_registry::FacetLeaves { rust: "", typescript: "", graphql: "", json_schema: include_str!("../../../📇️catalog/🧬️schema/🔣️.json"), proto: "" } }],
};

fn prepared_assembly_ref() -> Result<&'static (Vec<semio_plugin::ArtifactDefinition>, semio_framework::TopicContribution), PluginAssemblyError> {
    static ASSEMBLY: std::sync::OnceLock<Result<(Vec<semio_plugin::ArtifactDefinition>, semio_framework::TopicContribution), PluginAssemblyError>> = std::sync::OnceLock::new();
    ASSEMBLY.get_or_init(|| semio_hub_stdio_catalog_projection::prepared_assembly_from_bundle(include_bytes!("../../../🤖️generated/📜️catalog/🗜️.bin"))).as_ref().map_err(Clone::clone)
}

/// 🧩️ Returns the ordered prepared definitions and verified full catalog topic.
pub fn prepared_assembly() -> Result<(Vec<semio_plugin::ArtifactDefinition>, semio_framework::TopicContribution), PluginAssemblyError> {
    prepared_assembly_ref().cloned()
}

/// 🧮️ Projects the exact Stdio catalog commitment without loading artifact implementations.
pub fn native_artifact_catalog_contribution() -> Result<semio_framework::TopicContribution, PluginAssemblyError> {
    Ok(prepared_assembly_ref()?.1.clone())
}
