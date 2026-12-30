//! 🖐️ VDI 3805 handcrafted workspace: the modes Sheets, Product families and Performance of the manufacturer data standard and the four signature windows (sheet selector, sheet attributes, variant matrix, characteristic curve) the editor and the read-only viewer share; the editor surface adds the edits, the viewer draws the same windows without them.
//!
//! 🔗️ Parts: VDI 3805 Part 1 (manufacturer data structure) and the product sheets 2 to 100; layout and modes: `semio_s_plugin_norm_app_surface::Workspace`; edits: the event-sourced `setField`, `insertItem` and `removeItem` commands.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;
use semio_s_plugin_norm_app_surface::blocks::{self, SignatureWindow};
use semio_s_plugin_norm_app_surface::{pane_column, pane_row, pane_tabs, pane_tabs_active, pane_window, Workspace, WorkspaceMode};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;

#[path = "🧮️projection/🦀️.rs"]
pub mod projection;

#[path = "."]
pub mod windows {
    #[path = "🪟️windows/🧾️attributes/🦀️.rs"]
    pub mod attributes;
    #[path = "🪟️windows/📈️curve/🦀️.rs"]
    pub mod curve;
    #[path = "🪟️windows/🧮️matrix/🦀️.rs"]
    pub mod matrix;
    #[path = "🪟️windows/📚️sheets/🦀️.rs"]
    pub mod sheets;
}

//#region 🔖️Ids
pub const VARIANT: &str = "vdi3805";
pub const DOMAIN: &str = "norm.vdi3805";
pub const SHEETS: &str = "sheets";
pub const ATTRIBUTES: &str = "attributes";
pub const MATRIX: &str = "matrix";
pub const CURVE: &str = "curve";
pub const CHECKS: &str = "checks";
pub const VIEWPORT: &str = "viewport";
pub const MODE_SHEETS: &str = "sheets";
pub const MODE_FAMILIES: &str = "families";
pub const MODE_PERFORMANCE: &str = "performance";
/// 🪟️ The signature windows this module draws, in workspace order.
pub const SIGNATURE_ROLES: [&str; 4] = [SHEETS, ATTRIBUTES, MATRIX, CURVE];
//#endregion 🔖️Ids

//#region 🔖️Surface
/// 🎚️ Which app draws the windows: the editor (`play`) with its edit rows or the read-only viewer (`view`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Play,
    View,
}

impl Surface {
    /// 🔑️ The body key of the window `role`: `norm.vdi3805.<play|view>.<role>`.
    pub fn body_key(self, role: &str) -> String {
        blocks::body_key(VARIANT, self == Self::View, role)
    }

    /// 🎛️ The controller the rows of this surface select and edit through.
    pub fn controller(self) -> &'static str {
        if self == Self::Play { "s.norm-product-data.vdi3805@1/*#editor" } else { "s.norm-product-data.vdi3805@1/*#viewer" }
    }

    /// ✏️ Whether the surface edits the document.
    pub fn editable(self) -> bool {
        self == Self::Play
    }

    /// 🪟️ The signature window role of a body key of this surface.
    pub fn role_of(self, body_key: &str) -> Option<&'static str> {
        SIGNATURE_ROLES.into_iter().find(|role| self.body_key(role) == body_key)
    }
}
//#endregion 🔖️Surface

//#region 🔖️Workspace
/// 🖐️ The three modes of VDI 3805 work and their window trees per device class: Sheets picks the sheet (Blatt) and reads its attributes, Product families sets the variant matrix beside the attributes and the model, Performance draws the characteristic curves; desktop docks, tablet pairs a primary window with a tabbed side, mobile is one tab bar.
pub fn workspace() -> Workspace {
    Workspace {
        variant: VARIANT,
        modes: vec![
            WorkspaceMode::new(MODE_SHEETS, "Sheets", "Blätter", "folder-tree", &[SHEETS], pane_row(vec![(0.32, pane_window(SHEETS)), (0.40, pane_window(ATTRIBUTES)), (0.28, pane_window(CHECKS))]), pane_row(vec![(0.45, pane_window(SHEETS)), (0.55, pane_tabs(&[ATTRIBUTES, CHECKS]))]), pane_tabs_active(&[SHEETS, ATTRIBUTES, CHECKS], SHEETS)),
            WorkspaceMode::new(MODE_FAMILIES, "Product families", "Produktfamilien", "package", &[MATRIX, ATTRIBUTES], pane_row(vec![(0.40, pane_window(MATRIX)), (0.32, pane_column(vec![(0.55, pane_window(ATTRIBUTES)), (0.45, pane_window(VIEWPORT))])), (0.28, pane_window(CHECKS))]), pane_row(vec![(0.50, pane_window(MATRIX)), (0.50, pane_tabs(&[ATTRIBUTES, VIEWPORT, CHECKS]))]), pane_tabs_active(&[MATRIX, ATTRIBUTES, VIEWPORT, CHECKS], MATRIX)),
            WorkspaceMode::new(MODE_PERFORMANCE, "Performance", "Kennlinien", "chart-line", &[CURVE], pane_row(vec![(0.62, pane_window(CURVE)), (0.38, pane_column(vec![(0.45, pane_window(ATTRIBUTES)), (0.55, pane_window(CHECKS))]))]), pane_row(vec![(0.58, pane_window(CURVE)), (0.42, pane_tabs(&[ATTRIBUTES, CHECKS]))]), pane_tabs_active(&[CURVE, ATTRIBUTES, CHECKS], CURVE)),
        ],
    }
}

/// 🪟️ The signature windows with their English and German titles and icons.
const SIGNATURE_WINDOWS: [SignatureWindow<'static>; 4] = [
    (SHEETS, ("Sheets", "Blätter"), "folder-tree"),
    (ATTRIBUTES, ("Sheet attributes", "Blattmerkmale"), "sliders"),
    (MATRIX, ("Variant matrix", "Variantenmatrix"), "package"),
    (CURVE, ("Characteristic curve", "Kennlinie"), "chart-line"),
];

/// 🧱️ The window kinds of the signature windows of one surface, stitched into the app manifest.
pub fn window_definitions(surface: Surface) -> Vec<WindowKindDefinition> {
    blocks::window_definitions(VARIANT, surface == Surface::View, &SIGNATURE_WINDOWS)
}
//#endregion 🔖️Workspace

//#region 🔖️Render
/// 🎯️ Everything one signature window reads: the document with its settled report, the selected addresses, the language and the tree window ledger of the body.
pub struct Context<'a, 'w> {
    pub surface: Surface,
    pub document: &'a Vdi3805Snapshot,
    pub report: &'a CheckReport,
    pub picked: &'a [String],
    pub locale: Locale,
    pub windows: &'a TreeWindows<'w>,
}

/// 🪟️ The body of the signature window `role`, short enough to be drawn at any viewport height: rows that do not fit arrive on scrolling.
pub fn render(role: &str, context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    match role {
        SHEETS => windows::sheets::render(context),
        ATTRIBUTES => windows::attributes::render(context),
        MATRIX => windows::matrix::render(context),
        _ => windows::curve::render(context),
    }
    .and_then(semio_s_plugin_norm_app_surface::fit_surface)
}
//#endregion 🔖️Render

//#region 🧪️SelectionCases
#[cfg(test)]
#[path = "🧪️tests/🖱️selection-cases/🦀️.rs"]
pub mod selection_cases;
#[cfg(test)]
#[path = "🧪️tests/📚️sheet-selection/🦀️.rs"]
pub mod sheet_selection;
//#endregion 🧪️SelectionCases
