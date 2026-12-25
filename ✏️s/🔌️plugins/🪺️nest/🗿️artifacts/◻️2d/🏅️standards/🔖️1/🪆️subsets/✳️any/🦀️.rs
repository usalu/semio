//! 🪆️ Subset root of `s.nest.nest2d@1/*`: the one declaration assembling schema, solve inference, io, viewer, editor and examples.

use crate::editor::nest2d as editor;
use crate::inferences::solve::inference_descriptors;
use crate::inferences::Nest2dSolveResult;
use crate::schema::snapshot::Nest2dSnapshot;
use crate::viewer::nest2d as viewer;
use semio_plugin::app::declarations::{editor_surface, viewer_surface, SchemaDeclaration, SubsetDeclaration};

/// 🌳️ The complete declaration of `standard 1 / subset any`.
pub fn subset<PA: crate::ArtifactApps>() -> SubsetDeclaration<PA> {
    SubsetDeclaration {
        dialect: editor::NEST_2D_DIALECT,
        schema: SchemaDeclaration::snapshot_inference::<Nest2dSolveResult, Nest2dSnapshot>("s.nest.nest2d", crate::schema::nest2d_artifact_schema_descriptor(), inference_descriptors()),
        io: crate::io::io(),
        viewer: viewer_surface::<viewer::Nest2dViewer, PA>(viewer::create_nest2d_viewer()),
        editor: editor_surface::<editor::Nest2dEditor, PA>(editor::create_nest2d_editor()),
        examples: crate::examples::example_source_slice(),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🧩️declaration/🦀️.rs"]
mod tests;
