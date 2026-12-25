//! 🪛️ BIM utility registry: the tools a window arms, one row each. A utility is host-owned window state, never a document operation. A row names its icon, its ribbon group, the
//! window kinds that accept it and, for the tools with a hotkey, the key and the arming command (`arm-utility`) the keybinding table binds. Adding a tool is one row here and, for a
//! gesture, one arm of `crate::editor::bim::gestures::build_tool`.

use semio_s_artifact_bim_model_viewer::editor::bim::entities::row_types::LabelOf;
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_plugin::UtilityDefinition;
use semio_plugin::UtilityRef;
use window_kinds::{PLAN, SECTION, SHEET, WORLD};

//#region 🔖️WindowKinds
/// 🪟️ The ids of the window kinds the registry addresses; each window crate publishes its own `WINDOW_KIND_ID` from here.
pub mod window_kinds {
    pub const PLAN: &str = "bim-edit-plan";
    pub const SECTION: &str = "bim-edit-section";
    pub const SHEET: &str = "bim-edit-sheet";
    pub use semio_s_artifact_bim_model_window_config::world::WINDOW_KIND_ID as WORLD;
}
//#endregion 🔖️WindowKinds

//#region 🔖️Registry
/// 🪛️ One utility of the registry.
pub struct UtilityRow {
    pub id: &'static str,
    pub label: LabelOf,
    pub icon: &'static str,
    pub group: Option<&'static str>,
    pub windows: &'static [&'static str],
    pub keys: Option<&'static str>,
    pub arm: Option<&'static str>,
}

/// 🪛️ The utility armed in a fresh window.
pub const DEFAULT_UTILITY: &str = "select";

const PLAN_WORLD: &[&str] = &[PLAN, WORLD];
const PLAN_WORLD_SECTION: &[&str] = &[PLAN, WORLD, SECTION];
const PLAN_ONLY: &[&str] = &[PLAN];
const PLAN_SECTION: &[&str] = &[PLAN, SECTION];
const EVERYWHERE: &[&str] = &[PLAN, WORLD, SECTION, SHEET];
const SHEET_ONLY: &[&str] = &[SHEET];

macro_rules! utilities {
    ($( $id:literal, $label:ident, $icon:literal, $group:literal, $windows:expr, $keys:expr, $arm:expr; )+) => {
        /// 🪛️ Every utility, in ribbon order; each one's label is a field of `BimLabels`.
        pub static UTILITIES: &[UtilityRow] = &[$( UtilityRow { id: $id, label: |labels| labels.$label, icon: $icon, group: Some($group), windows: $windows, keys: $keys, arm: $arm } ),+];
    };
}

utilities! {
    "support", utility_support, "triangle", "analysis", PLAN_WORLD, Some("alt+s"), Some("armSupport");
    "load-point", utility_load_point, "arrow-down", "analysis", PLAN_WORLD, Some("alt+p"), Some("armLoadPoint");
    "load-line", utility_load_line, "arrow-down-to-line", "analysis", PLAN_WORLD, Some("alt+l"), Some("armLoadLine");
    "load-area", utility_load_area, "square", "analysis", PLAN_WORLD, Some("alt+a"), Some("armLoadArea");
    "select", utility_select, "mouse-pointer", "select", EVERYWHERE, Some("v"), Some("armSelect");
    "move", utility_move, "move", "select", PLAN_WORLD, Some("e"), Some("armMove");
    "rotate", utility_rotate, "rotate-ccw", "select", PLAN_WORLD, Some("q"), Some("armRotate");
    "wall", utility_wall, "brick-wall", "structure", PLAN_WORLD, Some("w"), Some("armWall");
    "wall-arc", utility_wall_arc, "spline", "structure", PLAN_WORLD, Some("a"), Some("armWallArc");
    "curtain-wall", utility_curtain_wall, "panels-top-left", "structure", PLAN_WORLD, Some("u"), Some("armCurtainWall");
    "column", utility_column, "columns", "structure", PLAN_WORLD, Some("c"), Some("armColumn");
    "beam", utility_beam, "minus", "structure", PLAN_WORLD, Some("b"), Some("armBeam");
    "beam-arc", utility_beam_arc, "beam-arc", "structure", PLAN_WORLD, Some("alt+b"), Some("armBeamArc");
    "column-tilt", utility_column_tilt, "move-diagonal-2", "structure", PLAN_WORLD, Some("alt+c"), Some("armColumnTilt");
    "curtain-grid", utility_curtain_grid, "grid-2x2", "structure", PLAN_WORLD_SECTION, Some("shift+u"), Some("armCurtainGrid");
    "curtain-cell", utility_curtain_cell, "square-dashed-mouse-pointer", "structure", PLAN_WORLD_SECTION, Some("alt+u"), Some("armCurtainCell");
    "slab", utility_slab, "layout-panel-top", "structure", PLAN_WORLD, Some("s"), Some("armSlab");
    "slab-walls", utility_slab_walls, "scan-line", "structure", PLAN_WORLD, Some("shift+s"), Some("armSlabWalls");
    "ceiling", utility_ceiling, "panel-top", "structure", PLAN_WORLD, Some("i"), Some("armCeiling");
    "ceiling-space", utility_ceiling_space, "ceiling-scan", "structure", PLAN_WORLD, Some("shift+i"), Some("armCeilingSpace");
    "roof", utility_roof, "house", "structure", PLAN_WORLD, Some("r"), Some("armRoof");
    "window", utility_window, "app-window", "openings", PLAN_WORLD, Some("n"), Some("armWindow");
    "door", utility_door, "door-open", "openings", PLAN_WORLD, Some("d"), Some("armDoor");
    "opening", utility_opening, "square-dashed", "openings", PLAN_WORLD, Some("o"), Some("armOpening");
    "stair", utility_stair, "footprints", "circulation", PLAN_WORLD, Some("t"), Some("armStair");
    "railing", utility_railing, "fence", "circulation", PLAN_WORLD, Some("l"), Some("armRailing");
    "ramp", utility_ramp, "trending-up", "circulation", PLAN_WORLD, Some("shift+t"), Some("armRamp");
    "component", utility_component, "armchair", "components", PLAN_WORLD, Some("shift+c"), Some("armComponent");
    "route", utility_route, "waypoints", "components", PLAN_WORLD, Some("shift+m"), Some("armRoute");
    "space", utility_space, "room", "spaces", PLAN_WORLD, Some("p"), Some("armSpace");
    "grid", utility_grid, "grid", "spaces", PLAN_WORLD, Some("g"), Some("armGrid");
    "measure", utility_measure, "ruler", "spaces", PLAN_WORLD, Some("m"), Some("armMeasure");
    "split-wall", utility_split_wall, "scissors", "structure", PLAN_WORLD, Some("shift+w"), Some("armSplitWall");
    "sweep", utility_sweep, "baseline", "structure", PLAN_WORLD, Some("shift+b"), Some("armSweep");
    "copy", utility_copy, "copy", "modify", PLAN_WORLD, Some("k"), Some("armCopy");
    "mirror", utility_mirror, "flip-horizontal-2", "modify", PLAN_WORLD, Some("shift+k"), Some("armMirror");
    "array", utility_array, "grid-3x3", "modify", PLAN_WORLD, Some("y"), Some("armArray");
    "array-radial", utility_array_radial, "orbit", "modify", PLAN_WORLD, Some("shift+y"), Some("armArrayRadial");
    "offset", utility_offset, "move-horizontal", "modify", PLAN_WORLD, Some("f"), Some("armOffset");
    "trim", utility_trim, "scissors-line-dashed", "modify", PLAN_WORLD, Some("x"), Some("armTrim");
    "extend", utility_extend, "move-diagonal", "modify", PLAN_WORLD, Some("shift+x"), Some("armExtend");
    "align", utility_align, "align-start-vertical", "modify", PLAN_WORLD, Some("z"), Some("armAlign");
    "split", utility_split, "split", "modify", PLAN_WORLD, Some("shift+z"), Some("armSplit");
    "corner", utility_corner, "corner-down-right", "modify", PLAN_WORLD, Some("shift+q"), Some("armCorner");
    "fillet", utility_fillet, "spline", "modify", PLAN_WORLD, Some("alt+f"), Some("armFillet");
    "match", utility_match, "paintbrush", "modify", PLAN_WORLD, Some("shift+p"), Some("armMatch");
    "paste", utility_paste, "clipboard", "modify", PLAN_WORLD, Some("mod+v"), Some("armPaste");
    "dimension", utility_dimension, "dimension", "annotate", PLAN_SECTION, Some("shift+d"), Some("armDimension");
    "tag", utility_tag, "tag", "annotate", PLAN_ONLY, Some("shift+g"), Some("armTag");
    "text-note", utility_text_note, "type", "annotate", PLAN_SECTION, Some("shift+n"), Some("armTextNote");
    "leader", utility_leader, "arrow-up-right", "annotate", PLAN_SECTION, Some("shift+l"), Some("armLeader");
    "draw-section", utility_draw_section, "section-mark", "annotate", PLAN_ONLY, Some("shift+e"), Some("armDrawSection");
    "draw-elevation", utility_draw_elevation, "eye", "annotate", PLAN_ONLY, Some("alt+e"), Some("armDrawElevation");
    "viewport", utility_viewport, "frame", "sheet", SHEET_ONLY, Some("shift+v"), Some("armViewport");
}
//#endregion 🔖️Registry

/// 🗂️ The ribbon groups of the registry and what people read for each.
pub static GROUPS: &[(&str, LabelOf)] = &[
    ("analysis", |labels| labels.utility_group_analysis),
    ("select", |labels| labels.utility_group_select),
    ("structure", |labels| labels.utility_group_structure),
    ("openings", |labels| labels.utility_group_openings),
    ("circulation", |labels| labels.utility_group_circulation),
    ("components", |labels| labels.utility_group_components),
    ("spaces", |labels| labels.utility_group_spaces),
    ("modify", |labels| labels.utility_group_modify),
    ("annotate", |labels| labels.utility_group_annotate),
    ("sheet", |labels| labels.utility_group_sheet),
];

//#region 🔖️Projection
/// 🧱️ The manifest definitions of every utility.
pub fn definitions() -> Vec<UtilityDefinition> {
    UTILITIES
        .iter()
        .map(|row| {
            let group_label = row.group.and_then(|group| GROUPS.iter().find(|(id, _)| *id == group)).map(|(_, label)| BimLabels::localized(*label));
            UtilityDefinition { group: row.group.map(Into::into), group_label, keys: row.keys.map(Into::into), allows_actions_while_active: true, ..UtilityDefinition::new(row.id, BimLabels::localized(row.label), row.icon) }
        })
        .collect()
}

/// ⌨️ The `(keys, arming command)` pair of every utility with a hotkey: a lower-case letter, or `shift+` or `alt+` and one for the variant of a tool; paste keeps the platform's `mod+v`.
pub fn keybindings() -> Vec<(&'static str, &'static str)> {
    UTILITIES.iter().filter_map(|row| row.keys.zip(row.arm)).collect()
}

/// 🪟️ The utilities one window kind accepts.
pub fn for_window(window: &str) -> Vec<UtilityRef> {
    UTILITIES.iter().filter(|row| row.windows.contains(&window)).map(|row| UtilityRef::from(row.id)).collect()
}

/// 🌅️ The first arm of a window: the default utility when the window accepts it.
pub fn initial() -> Option<UtilityRef> {
    Some(UtilityRef::from(DEFAULT_UTILITY))
}

/// 🪛️ The utility a view has armed, else the default.
pub fn active(view_state: &semio_plugin::ViewModel) -> &str {
    view_state.active_utility_id.as_deref().unwrap_or(DEFAULT_UTILITY)
}

/// 🖱️ Whether a utility starts a drawing session that needs the 3D window's ground picks (everything but plain selection).
pub fn draws(utility: &str) -> bool {
    utility != DEFAULT_UTILITY
}
//#endregion 🔖️Projection


