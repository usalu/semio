//! 🪆️ Subset root for `s.sourcing.curation@1/*` (ticket 26/08/17/CLEAN-ARTIFACT-STANDARD-SUBSET-
//! MECHANISM). Exports `subset() -> SubsetDeclaration`, assembling the `🧬️schema`/`🚪️io`/`👁️viewer`/
//! `✏️editor`/`📚️examples` children — `crate::editor::sourcing`/`crate::viewer::sourcing` stay
//! mounted at the plugin's top-level `editor`/`viewer` modules (recipe §5 gotcha 1), not here.

use crate::standards::v1::subsets::any::{io, schema};
use crate::SOURCING_DIALECT;
use crate::editor::sourcing as editor;
use crate::viewer::sourcing as viewer;
use semio_plugin::app::declarations::{editor_surface, viewer_surface, SchemaDeclaration, SubsetDeclaration};
use std::sync::OnceLock;

fn inference_descriptors() -> &'static [::semio_framework_schema_registry::ArtifactInferenceDescriptor] {
    static DESCRIPTORS: OnceLock<Vec<::semio_framework_schema_registry::ArtifactInferenceDescriptor>> = OnceLock::new();
    DESCRIPTORS.get_or_init(|| vec![schema::inferences::curation_artifact_inference_descriptor()]).as_slice()
}

/// 🌳️ `standard "1" / subset "any"`'s complete declaration — the only subset this artifact has.
pub fn subset<A: crate::SourcingApplication>() -> SubsetDeclaration<A> {
    SubsetDeclaration {
        dialect: SOURCING_DIALECT,
        schema: SchemaDeclaration::snapshot_inference::<schema::inferences::CurationInference, _>(SOURCING_DIALECT.artifact_kind, schema::curation_artifact_schema_descriptor(), inference_descriptors()),
        io: io::io(),
        viewer: viewer_surface::<viewer::SourcingViewer, A>(viewer::create_sourcing_viewer()),
        editor: editor_surface::<editor::SourcingCurationApp, A>(editor::create_sourcing_curation_app()),
        examples: editor::editor_vocabulary::examples(),
    }
}
