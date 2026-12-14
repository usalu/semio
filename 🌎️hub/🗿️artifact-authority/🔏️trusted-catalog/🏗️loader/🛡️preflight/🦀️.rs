//! 🛡️ Shared non-mutating registry-plan preflight.

use super::*;
use semio_framework_schema_registry::assembly::Transaction;

/// 🔍️ Checks all registry proposals inside the caller's existing assembly transaction.
pub(super) fn check(assembly: &Transaction, registration: &ArtifactAssemblyRegistryPlan) -> Result<(), AuthorityError> {
    os_store::codec_registry::preflight_document_codecs_in_assembly(assembly, &registration.document_codecs).map_err(catalog_error)?;
    directory::io::preflight_artifact_codec_bindings_in_assembly(assembly, &registration.document_bindings, &registration.document_codecs).map_err(catalog_error)?;
    directory::io::preflight_artifact_catalog_bindings_in_assembly(assembly, &registration.catalog_bindings, &registration.document_codecs).map_err(catalog_error)?;
    Ok(())
}

/// 📮️ Checks a publication proposal without installing it or holding the guard across an await.
pub(crate) fn publication(registration: &ArtifactAssemblyRegistryPlan, context: &OperationContext<'_>) -> Result<(), AuthorityError> {
    context.checkpoint()?; let assembly = semio_framework_schema_registry::assembly::begin().map_err(catalog_error)?;
    check(&assembly, registration)?; context.checkpoint()?; Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
