//! 📜️ Schema-derived glTF format claims.

pub const ARTIFACT_DEFINITION_SCHEMA: &str = include_str!("../📜️artifact-definition.json");
pub const ARTIFACT_DEFINITION_CONSTRAINT: &str = include_str!("../🧬️schema/🔣️.json");

/// 🧾️ Validates an artifact definition against the glTF constraint.
pub fn validate_definition_schema(schema: &str) -> Result<(), semio_plugin::PluginAssemblyError> {
    semio_s_artifact_stdio_contract::validate_definition_constraint(schema, ARTIFACT_DEFINITION_CONSTRAINT)
}

/// 🏷️ Reads the declared format descriptors from the validated glTF artifact definition.
pub fn formats() -> Result<Vec<semio_plugin::io::FormatDescriptor>, semio_plugin::ArtifactDefinitionError> {
    validate_definition_schema(ARTIFACT_DEFINITION_SCHEMA).map_err(|error| semio_plugin::ArtifactDefinitionError::new("gltf.definition", error.to_string()))?;
    semio_s_artifact_stdio_contract::format_descriptors(ARTIFACT_DEFINITION_SCHEMA)
}
