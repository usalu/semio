//! 🧿️ Companion tests of the app-surface live editor: gesture wiring, viewer view lane and retained publication contracts.
//!
//! 🧭️ The tests are mounted unchanged from the production tree and reach the production crate through its public API only.
#![cfg(test)]
#![allow(async_fn_in_trait, unused_imports)]

include!("../../../📋️prelude/🦀️.rs");

pub use semio_s_plugin_norm_app_surface_live_editor::*;

#[path = "../../../🫧️live-lanes/🎛️editor-wiring/🧪️tests/🔬️unit"]
mod editor_wiring {
    use crate::*;
    use crate::direct_manipulation::{complete_preview, derived_yaw, standing_pose, handle_placed_fields, is_placement_write, insert_edit, snap_point, InsertSpec, key_intent, DragEffect, DragEvent, DragPhase, DragState, HandleDragTool, Key, KeyIntent, Modifiers};
    use crate::{PAINT_BUDGET, with_clock, now_ms, view_write_events, DragPreview, FieldWrite, GhostPreview, GhostSource, LaneEvent, LanePresence, LaneTransient, NormTransient, PeerDrag};
    use crate::{dispatch_live_command, resolve_view_steps, LiveCommand, LiveOutcome, NormEdit, NormRetainedEditor};
    use semio_plugin::{ArtifactView, Emit, Fault, NoConfigMutation, PresenceView, TransientView};
    use semio_framework_value::{DslValue, FromValue};
    use semio_s_plugin_norm_structural_scene::projection::ViewOptions;
    use semio_s_plugin_norm_structural_scene::projection_kit::{placements_of, Placement as PlacedRow};
    use semio_s_plugin_norm_structural_scene::{Diagram2d, EntityKind, EntityRef, Handle, StructuralScene, Vec3};

    #[path = "🦀️.rs"]
    mod tests;
}

#[path = "../../../👁️viewer-surface/🧪️tests"]
mod viewer_surface {
    use crate::*;
    use semio_s_plugin_norm_structural_scene::projection::ViewOptions;
    use semio_s_plugin_norm_structural_scene::StructuralScene;

    #[path = "🦀️.rs"]
    mod tests;
}

#[path = "../../../🧵️retained-commands/🧪️tests"]
mod retained_commands {
    #[path = "🦀️.rs"]
    mod publication_tests;

    #[path = "../📸️evaluation-read/🧪️tests/🦀️.rs"]
    mod evaluation_read_tests;
}
