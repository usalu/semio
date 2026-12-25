//! ✳️ Forms subset `any` root (design.md §1) — `pub fn subset() -> SubsetDeclaration`, assembling
//! schema/io/viewer/editor/examples. New file: this level did not exist before ticket
//! 26/08/17/CLEAN-ARTIFACT-STANDARD-SUBSET-MECHANISM. `editor`/`viewer` are reached via the
//! TOP-LEVEL `crate::editor::forms`/`crate::viewer::forms` modules (`🦀️.rs`'s pre-existing
//! per-plugin convention — `grep -n "pub mod editor\b\|pub mod viewer\b" 🦀️.rs` confirms — not
//! nested under `artifacts::forms::…`, per `📓️recipe-subset.md` §5 gotcha 1).

pub fn subset<A: crate::FormsApplication>() -> semio_plugin::app::declarations::SubsetDeclaration<A> {
    use crate::editor::forms as editor;
    use crate::standards::v1::subsets::any::{io, schema};
    use crate::viewer::forms as viewer;
    use crate::FORMS_DIALECT;
    use semio_plugin::app::declarations::{editor_surface, viewer_surface, SchemaDeclaration, SubsetDeclaration};
    use semio_plugin::ExampleSource;
    use std::sync::OnceLock;

    fn examples() -> &'static [ExampleSource] {
        static EXAMPLES: OnceLock<Vec<ExampleSource>> = OnceLock::new();
        EXAMPLES.get_or_init(|| vec![crate::examples::demo::source(), crate::examples::demo::source_de(), crate::examples::column::source()]).as_slice()
    }

    fn inference_descriptors() -> &'static [::semio_framework_schema_registry::ArtifactInferenceDescriptor] {
        static DESCRIPTORS: OnceLock<Vec<::semio_framework_schema_registry::ArtifactInferenceDescriptor>> = OnceLock::new();
        DESCRIPTORS.get_or_init(|| vec![schema::inferences::forms_artifact_inference_descriptor()]).as_slice()
    }

    SubsetDeclaration {
        dialect: FORMS_DIALECT,
        schema: SchemaDeclaration::snapshot_inference::<schema::inferences::FormsInference, _>(FORMS_DIALECT.artifact_kind, schema::forms_artifact_schema_descriptor(), inference_descriptors()),
        io: io::io(),
        viewer: viewer_surface::<viewer::FormsViewer, A>(viewer::create_forms_viewer()),
        editor: editor_surface::<editor::FormsPlayApp, A>(editor::create_forms_app()),
        examples: examples(),
    }
}
