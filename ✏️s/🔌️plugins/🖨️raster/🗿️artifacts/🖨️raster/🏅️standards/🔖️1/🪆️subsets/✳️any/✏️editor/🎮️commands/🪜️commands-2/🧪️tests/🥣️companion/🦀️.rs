//! 🥣️ Laws of the second Raster command crate, mounted from their command nodes.

#![cfg(test)]

extern crate semio_os_kernel as protocol;

use semio_s_artifact_raster_raster_editor_commands_2::stepped_brush_size;
use semio_s_artifact_raster_raster_editor_session::{config, raster_reset_document_effect, selection};

#[path = "."]
mod set_active_example {
    use semio_s_artifact_raster_raster_editor_commands_2::commands::set_active_example::*;
    use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
    use semio_s_artifact_raster_raster_model::RasterLayerNode;
    use semio_plugin::{ArtifactView, ConfigView};

    #[path = "../../../🎬️set-active-example/🧪️tests/🔬️unit/🦀️.rs"]
    mod laws;
}
#[path = "."]
mod add_layer {
    use semio_s_artifact_raster_raster_editor_commands_2::commands::{add_layer, drop_layer_kind};

    #[path = "../../../➕️add-layer/🧪️tests/🦀️.rs"]
    mod laws;
}
#[path = "."]
mod delete_layer {
    use semio_s_artifact_raster_raster_editor_commands_2::commands::delete_layer::*;

    #[path = "../../../🗑️delete-layer/🧪️tests/🦀️.rs"]
    mod laws;
}
#[path = "."]
mod duplicate_layer {
    use semio_s_artifact_raster_raster_editor_commands_2::commands::duplicate_layer::*;

    #[path = "../../../📋️duplicate-layer/🧪️tests/🦀️.rs"]
    mod laws;
}
#[path = "."]
mod import_png {
    use semio_s_artifact_raster_raster_editor_commands_2::commands::import_png::*;
    use semio_s_artifact_raster_raster_editor_session::config::RasterConfig;
    use semio_plugin::{ArtifactView, ConfigView};

    #[path = "../../../📥️import-png/🧪️tests/🦀️.rs"]
    mod laws;
}
#[path = "."]
mod arrange_layers {
    use semio_s_artifact_raster_raster_editor_commands_2::commands::arrange_layers::*;
    use protocol::Mutation as _;
    use semio_s_artifact_raster_raster_editor_session::config::RasterConfigMutation;
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
    use semio_s_artifact_raster_raster_model::{layer_node_id, RasterLayerNode};
    use semio_s_artifact_raster_raster_mutations::RasterMutation;
    use semio_plugin::Emit;

    #[path = "../../../🗂️arrange-layers/🧪️tests/🦀️.rs"]
    mod laws;
}
#[path = "."]
mod delete_selection {
    use semio_s_artifact_raster_raster_editor_commands_2::commands::delete_selection::*;
    use semio_s_artifact_raster_raster_editor_session::config::RasterConfig;
    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
    use semio_s_artifact_raster_raster_mutations::RasterMutation;
    use semio_plugin::{ArtifactView, ConfigView};

    #[path = "../../../🧹️delete-selection/🧪️tests/🦀️.rs"]
    mod laws;
}
#[path = "."]
mod patch_layer {
    use semio_s_artifact_raster_raster_editor_commands_2::commands::patch_layer::*;

    #[path = "../../../🩹️patch-layer/🧪️tests/🔬️unit/🦀️.rs"]
    mod laws;
}
#[path = "."]
mod move_layer {
    use semio_s_artifact_raster_raster_editor_commands_2::commands::move_layer::*;

    #[path = "../../../🚚️move-layer/🧪️tests/🦀️.rs"]
    mod laws;
}
