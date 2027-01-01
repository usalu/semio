//! 🧩️ The semantic `Component` enum and its per-component prop structs — the closed set of [Design notes](README.md#source-notes-1).

// 🌱️ `ToValue`/`FromValue` here is the first-party analog of `Serialize`/`Deserialize` below, for
// ticket 26/09/01/RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS. `RowTarget`,
// `TreeItemProps`, `TableRowProps`, `ExtensionProps` and the `Component` enum itself are the deliberate
// exception — each embeds `crate::UiValue`/`crate::UiMap` (directly or via `RowTarget`), which stay
// DslValue-free by construction (see `UiValue`'s own docstring in `🎬️action.rs`).
use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize,Serialize};
pub use semio_ui_contract_values::*;
pub use semio_ui_contract_actions::*;
pub use semio_ui_contract_presentation::*;

#[path = "🎛️container-roles-and-row-actions/🦀️.rs"]
mod container_roles_and_row_actions;
pub use container_roles_and_row_actions::{
    ContainerRole, DropOverlaySpec, InputKind, KeyValueEntry, RowAction, RowActionPlacement,
    RowActionRefusal, RowTarget, SelectItem,
};

#[path = "🎨️basic-widget-props/🦀️.rs"]
mod basic_widget_props;
pub use basic_widget_props::{
    packed_text_leaf, progress_fraction, ButtonProps, ContainerProps, IconSelectProps, InputProps,
    KeyValueListProps, ProgressProps, RingProps, SelectAppearance, SelectProps, SeparatorProps,
    TextProps, ToggleAppearance, ToggleProps, HEADING_LEVEL_MAX, HEADING_LEVEL_MIN,
    ui_text_within_max_length, UI_INPUT_FILE_MAX_BYTES,
};

#[path = "🔢️number-scale-and-slider-props/🦀️.rs"]
mod number_scale_and_slider_props;
pub use number_scale_and_slider_props::{
    number_range_is_valid, snaps_are_valid, ui_number_crossed_bound, NumberStepperProps,
    SliderAppearance, SliderProps, UiNumberBound, UiNumberLimits, UiNumberScale,
};

#[path = "🎚️slider-geometry-and-key-handling/🦀️.rs"]
mod slider_geometry_and_key_handling;
pub use slider_geometry_and_key_handling::{
    dial_angle, dial_position, parse_ui_color_hex, slider_adjacent_snap, slider_axis_position,
    reversible_submit_key, slider_axis_value, slider_key_value, slider_pointer_value, text_input_key, ui_color_hex,
    ui_number_display, ui_number_display_text, ui_number_key_value, ui_number_typed_value,
    ReversibleSubmitAction, SliderKey, TextInputKey, TextInputKeyAction, TextInputModifiers, SLIDER_PAGE_STEPS,
    SLIDER_SNAP_RADIUS,
};

/// 🔢️ Transports a number input’s authored text in its change intent.
pub const UI_NUMBER_TEXT_COMMIT: &str = "numberText";

/// 🪪️ Commits a draft with the original stored value under `expectedValue`.
pub const UI_EXPECTED_VALUE_COMMIT: &str = "blurExpected";

/// ⏎️ Whether an input's commit convention holds a draft until Enter or blur, so its value arrives as `Trigger::Commit` and never as `Trigger::Change` — the twin of `uiInputCommitsOnBlur`.
pub fn input_commits_on_blur(commit: Option<&str>) -> bool {
    matches!(commit, Some("blur" | "blurExpected" | "blurDecimalQuad" | "blurRetained" | "blurRetainedBody"))
}

/// 🪜️ Identifies the drag payload for reordering a row within a tree.
pub const TREE_ROW_REORDER_MIME: &str = "application/x-semio-tree-row-reorder";

/// 🪆️ Drag data a row carries, with an empty value, when a reordered row may also drop onto it to become its child.
pub const TREE_ROW_NEST_MIME: &str = "application/x-semio-tree-row-nest";

#[path = "🌳️tree-props/🦀️.rs"]
mod tree_props;
pub use tree_props::{
    TreeItemProps, TreePresentation, TreeProps, TreeSectionProps, TreeWindow, TreeWindowRowExtent,
    TREE_WINDOW_PATH_SEPARATOR,
};
use tree_props::credited_target;

#[path = "🗃️table-image-extension-and-component/🦀️.rs"]
mod table_image_extension_and_component;
pub use table_image_extension_and_component::{
    Component, ExtensionProps, ImageProps, TableCellCoordinate, TableProps, TableRowProps,
};

//#endregion 🎛️Enums

//#region 🎨️Props

use semio_ui_contract_budget::{TREE_WINDOW_FIXED_NODE_HEADROOM,TREE_WINDOW_BODY_NODE_BUDGET};

//#endregion 🎨️Props

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#endregion 🔖️Component

#[path="🧾️fields/🦀️.rs"]
mod fields;
#[path="♻️retirement/🦀️.rs"]
mod typed_retirement;
#[path="🧾️copy/🦀️.rs"]
mod typed_copy;
#[path="🧾️compare/🦀️.rs"]
mod typed_compare;
