//! 🖍️ Original CPU draw records, accumulation and bounded retained ownership.
// #region draw_types

use semio_ui_scene_pass::ScenePass3d;
use semio_ui_theme::{GlassStyle, Rgba, Theme};
use bytemuck::{Pod, Zeroable};

use semio_ui_border_presentation as shared_border;
pub use shared_border::{resolve_shared_border_segments, ResolvedSharedBorderOwnership, ResolvedSharedBorderSegment, SharedBorderError, SharedBorderOwnershipCursor, SharedBorderOwnershipStep, SharedBorderResolutionCursor, SharedBorderResolutionStep, SharedBorderSegment, SharedBorderState};

#[path = "🧱️instance-records-and-clip/🦀️.rs"]
mod instance_records_and_clip;
pub use instance_records_and_clip::{
    ClipRegion, GlassRegion, ScissorRect, UiInstance, VectorVertex, KIND_AFFINE_GLYPH,
    KIND_AFFINE_PATTERN, KIND_AFFINE_RASTER, KIND_FINISHED_BORDER, KIND_GLYPH, KIND_INTRODUCING_BORDER,
    KIND_LOADING_BORDER, KIND_RASTER, KIND_ROUNDED, KIND_SOLID, KIND_TEXTURED, KIND_WAITING_BORDER,
};

#[path = "📋️draw-list-and-retained-output/🦀️.rs"]
mod draw_list_and_retained_output;
pub use draw_list_and_retained_output::{
    DrawLayer, DrawList, PaintSpace, RasterKeepCursorV1, RasterKeepStepV1, RetainedOutputError,
};
use draw_list_and_retained_output::prepared_scene_pass_usage;
use draw_list_and_retained_output::SharedBorderPaint;
use draw_list_and_retained_output::RetainedOutputGrant;

#[path = "🗑️retained-retirement/🦀️.rs"]
mod retained_retirement;

#[path = "🖊️draw-list-queries-and-push/🦀️.rs"]
mod draw_list_queries_and_push;

#[path = "🫥️group-alpha/🦀️.rs"]
mod group_alpha;
pub use group_alpha::{scope_filter_factor, scope_frame, scope_picture_use, ScopePictureUse, CompositeScope, GroupAlpha, GroupAlphaMark, ScopeBlend, ScopeEffect, ScopeFrame, ScopeMark, ScopePool, ScopeShadow, ScopeSize, ScopeTextureKind, GROUP_ALPHA_DEPTH, SCOPE_BUDGET_BYTES, SCOPE_TEXTURE_STEP};

#[cfg(test)]
#[path = "🫥️group-alpha/🧪️tests/🔬️unit/🦀️.rs"]
mod group_alpha_tests;

#[path = "🎞️chrome-motion/🦀️.rs"]
mod chrome_motion;
pub use chrome_motion::{chrome_enter, chrome_enter_forget, chrome_transition, chrome_transition_pending, cubic_bezier, dialog_zoom, enter_progress, introduced_pulse_opacity, transition_key, Transitions};

#[cfg(test)]
#[path = "🎞️chrome-motion-tests/🦀️.rs"]
mod chrome_motion_tests;

pub use semio_framework_value_paged_list::{PagedList, PagedListError};

/// 🧮️ Maximum live texture keys in the shared WGPU raster table.
pub const RASTER_TEXTURE_TABLE_CAPACITY: usize = 256;
/// 📚 Bounded draw-owned paged storage.
pub type PagedVec<T> = PagedList<T, 262144>;

#[path = "📥️retained-append/🦀️.rs"]
mod retained_append;
pub use retained_append::{RetainedAppendStep, RetainedAppendToken};
use retained_append::RetainedAppendWork;

#[path = "📏️shared-border-clip/🦀️.rs"]
mod shared_border_clip;
pub use shared_border_clip::{SharedBorderClipCursor, SharedBorderClipStep, SharedBorderSide};

#[path = "📏️shared-border-finalize/🦀️.rs"]
mod shared_border_finalize;
use shared_border_finalize::BorderFinalize;

#[cfg(test)]
#[path = "📏️shared-border-tests/🦀️.rs"]
mod shared_border_tests;

#[path = "🎯️marquee-gizmo-and-icon-atlas/🦀️.rs"]
mod marquee_gizmo_and_icon_atlas;
pub use marquee_gizmo_and_icon_atlas::{
    ear_clip_polygon, gizmo, mesh_content_version, paint_selection_marquee, selection_marquee_fill,
    selection_marquee_stroke, IconAtlas, ICON_ATLAS_TEXTURE_SIZE, SELECTION_MARQUEE_DASH_GAP,
    SELECTION_MARQUEE_DASH_LEN, SELECTION_MARQUEE_FILL_ALPHA, SELECTION_MARQUEE_STROKE_WIDTH,
};
use marquee_gizmo_and_icon_atlas::dashed_line_segments;

#[cfg(test)]
#[path="↗️affine/🧪️tests/🔬️unit/🦀️.rs"]
mod affine_quad_tests;

#[cfg(test)]
#[path = "../../../../🧪️tests/🔬️targets-wgpu-draw-types-selection-marquee/🦀️.rs"]
mod selection_marquee_tests;

// #endregion draw_types
