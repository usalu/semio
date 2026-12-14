//! 👁️ The published ADD2 scope surface of the mvd crate, with the editor-level header laws that only the assembled crate can host.
pub use semio_s_artifact_stdio_ifc4x3_mvd::{decode_mvd, embedded_mvd, ifc4x3_mvd_catalog, ifc4x3_mvd_concept_scope, ifc4x3_mvd_declarations, ifc4x3_mvd_entity_scope, ifc4x3_mvd_header_mutation, ifc4x3_mvd_header_text, ifc4x3_mvd_label, IfcConceptDiagnostic, IfcConceptLabel, IfcConceptSource, IfcConceptTarget, IfcConceptTargetReport, IfcMvdCatalog, IfcMvdDeclaration, IfcMvdEntry, IfcMvdLocale, IfcMvdScope, IfcMvdScopeState, IfcMvdSource, IfcMvdView};
#[cfg(test)]
#[path = "../header-editor-tests.rs"]
mod header_editor_tests;
