//! 🛡️ Shared non-mutating registry-plan preflight.

use super::*;

/// 🔍️ Checks one catalog generation without consulting process-global registries.
pub(super) fn check(registration: &ArtifactAssemblyRegistryPlan) -> Result<(), AuthorityError> {
    os_store::codec_registry::validate_document_codec_generation(&registration.document_codecs).map_err(catalog_error)?;
    directory::io::validate_artifact_codec_binding_generation(&registration.document_bindings, &registration.document_codecs).map_err(catalog_error)?;
    directory::io::validate_artifact_catalog_binding_generation(&registration.catalog_bindings, &registration.document_codecs).map_err(catalog_error)?;
    for codec in &registration.document_codecs {
        if !registration.document_bindings.iter().any(|row| row.validates(codec)) { return Err(catalog("catalog codec has no matching binding")); }
    }
    Ok(())
}

/// 📮️ Checks a publication proposal without installing it or holding the guard across an await.
pub(crate) fn publication(registration: &ArtifactAssemblyRegistryPlan, context: &OperationContext<'_>) -> Result<(), AuthorityError> {
    context.checkpoint()?; check(registration)?; context.checkpoint()?; Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
