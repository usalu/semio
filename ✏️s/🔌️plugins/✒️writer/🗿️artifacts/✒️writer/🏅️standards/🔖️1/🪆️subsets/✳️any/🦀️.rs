//! ✳️ Writer subset `any` root — mounts `schema`/`io`/`viewer`/`editor`/`examples` and exports the
//! one `subset() -> SubsetDeclaration` this owner is responsible for (design.md §1).

use crate::editor::writer as editor;
use crate::standards::v1::subsets::any::{io, schema};
use crate::viewer::writer as viewer;
use semio_plugin::app::declarations::{editor_surface, viewer_surface, SchemaDeclaration, SubsetDeclaration};
use semio_plugin::ExampleSource;
use std::sync::OnceLock;

//#region 🔖️Examples
fn examples() -> &'static [ExampleSource] {
    static EXAMPLES: OnceLock<Vec<ExampleSource>> = OnceLock::new();
    EXAMPLES.get_or_init(|| vec![crate::examples::demo::source()]).as_slice()
}
//#endregion 🔖️Examples

//#region 🔖️Inferences
fn inference_descriptors() -> &'static [::semio_framework_schema_registry::ArtifactInferenceDescriptor] {
    static DESCRIPTORS: OnceLock<Vec<::semio_framework_schema_registry::ArtifactInferenceDescriptor>> = OnceLock::new();
    DESCRIPTORS.get_or_init(|| vec![schema::inferences::writer_artifact_inference_descriptor()]).as_slice()
}
//#endregion 🔖️Inferences

//#region 🔖️Subset
pub fn subset<A: crate::WriterApplication>() -> SubsetDeclaration<A> {
    SubsetDeclaration {
        dialect: crate::WRITER_DIALECT,
        schema: SchemaDeclaration::snapshot_inference::<schema::inferences::WriterInference, _>(crate::WRITER_DIALECT.artifact_kind, schema::writer_artifact_schema_descriptor(), inference_descriptors()),
        io: io::io(),
        viewer: viewer_surface::<viewer::WriterViewer, A>(viewer::create_writer_viewer()),
        editor: editor_surface::<editor::WriterPlayApp, A>(editor::create_writer_app()),
        examples: examples(),
    }
}
//#endregion 🔖️Subset
