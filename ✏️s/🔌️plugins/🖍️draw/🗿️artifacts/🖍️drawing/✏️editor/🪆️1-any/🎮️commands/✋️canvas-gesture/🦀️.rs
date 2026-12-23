//! ✋️ The gestures of the canvas and the state of its window: the tool statechart and its pen and crop drafts, the window
//! config and transient state, the outline index, the window picture and the toolbar options.

#![allow(unused_imports)]
#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::create_layer_by_kind;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_draw_drawing_transform::drag_layers::mutation::drag_layers;
use semio_s_artifact_draw_drawing_transform::drag_path_points::mutation::{drag_path_points, DrawingPathPointTarget};
use semio_s_artifact_draw_drawing_geometry::multiply;
use semio_s_artifact_draw_drawing_geometry::fitting::StrokeFitter;
use semio_s_artifact_draw_drawing_geometry::brush::{BrushOptions, BrushStroke};
use semio_s_artifact_draw_drawing_geometry::generators::{constrain_drag, generator_segments, GeneratorOptions, GENERATOR_UTILITIES};
use semio_s_artifact_draw_drawing_geometry::editing::{PathPointRef, translate_world_path_points};
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
use std::collections::{BTreeMap,BTreeSet};
use semio_framework_value::paged::PagedUtf8;
use semio_framework_value_persistent::list::PagedList;
use semio_s_artifact_draw_drawing_model::{DrawingImageAsset};
use semio_s_artifact_draw_drawing_model::{layer_base, layer_base_mut, find_drawing_layer, find_drawing_layer_location};
use semio_plugin::{MediaType,MediaClass,MediaForm};
use semio_plugin::kernel::{ClipboardFragment,ClipboardError,PastePlacement,PasteAnchor};
use semio_framework_value::paged::{Utf8Text};
use semio_s_artifact_draw_drawing_editor_interaction::{DRAWING_INTERACTION_DOMAIN, DRAWING_INTERACTION_GRANULARITY, DRAWING_POINT_DOMAIN, DRAWING_POINT_GRANULARITY, DRAWING_OPTION_DOMAIN, DRAWING_OPTION_GRANULARITY};
use semio_s_artifact_draw_drawing_editor_interaction::points;
use crate::modes::edit::windows::canvas::config::DrawingCanvasWindowConfig;
use crate::modes::edit::windows::canvas::transient::DrawingCanvasWindowTransient;
use semio_s_artifact_draw_drawing_transform::rotate_layers::mutation::rotate_layers;
use semio_s_artifact_draw_drawing_transform::scale_layers::mutation::scale_layers;
use semio_s_artifact_draw_drawing_geometry::handles::{handle_motion, transform_motion, HandleMotion};
use semio_s_artifact_draw_drawing_geometry::handles::gradient::{gradient_drag, gradient_handles, gradient_hit, GradientPart};
use semio_s_artifact_draw_drawing_model::FillStyle;
use semio_s_artifact_draw_drawing_style::replace_layer_fill::mutation::replace_layer_fill;
use semio_s_artifact_draw_drawing_geometry::pen::{constrain_angle, continue_path, pen_path_edit, pen_segments, pull_handles, PenAnchor, PenIndex, PenPull, PenTarget};
use semio_s_artifact_draw_drawing_scene_paint::scene::query::{PreparedScenePickJob, PreparedScenePick, PreparedSceneIdentity};
use semio_s_artifact_draw_drawing_scene_mounted::MountedSceneQuery;
use semio_s_artifact_draw_drawing_model::{create_drawing_trace_layer, layer_id};
use semio_s_artifact_draw_drawing_model::create_drawing_path_layer;
use semio_s_artifact_draw_drawing_model::{PathSegment};
use semio_s_artifact_draw_drawing_geometry::editing::{PathPoint, path_point_hit};
use machine::Command;
use semio_plugin::{kernel::Effect, AppOperationContext, RequestId, UiFixedList};
use semio_framework_tool_machine::{ToolAbortReason, ToolMachineRunner, ToolRefusal, ToolStep, ToolYield};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

#[path = "🎨️appearance/🦀️.rs"]
mod appearance;
pub use appearance::*;
#[path = "../🖱️canvas-pointer-down/🎯️tool-context/🦀️.rs"]
mod tool_context;
pub use tool_context::*;
#[path = "../🖱️canvas-pointer-down/🛠️canvas-tool/🦀️.rs"]
mod canvas_tool_machine;
pub use canvas_tool_machine::*;
#[path = "../🖱️canvas-pointer-down/🖊️pen-draft/🦀️.rs"]
mod pen_draft;
pub use pen_draft::*;
#[path = "../🖱️canvas-pointer-down/✂️crop-tool/🦀️.rs"]
mod crop_tool;
pub use crop_tool::*;
#[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🌳️outline/🦀️.rs"]
pub mod outline;
#[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🎚️config/🦀️.rs"]
pub mod config;
#[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🫧️transient/🦀️.rs"]
pub mod transient;
#[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🗺️window-picture/🦀️.rs"]
pub mod window_picture;
#[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/☑️options/📏️guides/🦀️.rs"]
pub mod guide_options;
#[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/☑️options/🧲️snapping/🦀️.rs"]
pub mod snapping_options;
#[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/☑️options/🌟️shapes/🦀️.rs"]
pub mod shape_options;
pub use config::DRAWING_PLAY_WINDOW_CANVAS;
/// 🪟️ The window's parts at the paths their files name them by.
pub mod modes {
    pub mod edit {
        pub mod windows {
            pub mod canvas {
                pub use crate::{config, guide_options, outline, shape_options, snapping_options, transient, window_picture, DRAWING_PLAY_WINDOW_CANVAS};
            }
        }
    }
}
