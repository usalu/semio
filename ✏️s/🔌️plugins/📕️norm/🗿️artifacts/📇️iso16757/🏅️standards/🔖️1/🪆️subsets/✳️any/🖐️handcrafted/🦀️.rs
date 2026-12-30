//! 🖐️ ISO 16757 handcrafted workspace: the modes Catalogue, Product and Ports of the standard and the four signature windows (class hierarchy browser, product geometry preview, property sheet, connection ports) the editor and the read-only viewer share; the editor surface adds the edits, the viewer draws the same windows without them.
//!
//! 🔗️ Parts: ISO 16757-1 (catalogue structure), -2 (geometry), -4 (dictionary); layout and modes: `semio_s_plugin_norm_app_surface::Workspace`; edits: the event-sourced `setField`, `insertItem` and `removeItem` commands.

use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_s_plugin_norm_app_surface::blocks::{self, SignatureWindow};
use semio_s_plugin_norm_app_surface::{pane_column, pane_row, pane_tabs, pane_tabs_active, pane_window, Workspace, WorkspaceMode};
use semio_s_plugin_norm_compliance::CheckReport;
use semio_ui_locale::Locale;

#[path = "🧮️projection/🦀️.rs"]
pub mod projection;

#[path = "."]
pub mod windows {
    #[path = "🪟️windows/📐️geometry/🦀️.rs"]
    pub mod geometry;
    #[path = "🪟️windows/🌳️classes/🦀️.rs"]
    pub mod classes;
    #[path = "🪟️windows/🔌️ports/🦀️.rs"]
    pub mod ports;
    #[path = "🪟️windows/🧾️sheet/🦀️.rs"]
    pub mod sheet;
}

//#region 🔖️Ids
pub const VARIANT: &str = "iso16757";
pub const DOMAIN: &str = "norm.iso16757";
pub const CLASSES: &str = "classes";
pub const GEOMETRY: &str = "geometry";
pub const SHEET: &str = "sheet";
pub const PORTS: &str = "ports";
pub const CHECKS: &str = "checks";
pub const VIEWPORT: &str = "viewport";
pub const DIAGRAMS: &str = "diagrams";
pub const MODE_CATALOGUE: &str = "catalogue";
pub const MODE_PRODUCT: &str = "product";
pub const MODE_PORTS: &str = "ports";
/// 🪟️ The signature windows this module draws, in workspace order.
pub const SIGNATURE_ROLES: [&str; 4] = [CLASSES, SHEET, GEOMETRY, PORTS];
//#endregion 🔖️Ids

//#region 🔖️Surface
/// 🎚️ Which app draws the windows: the editor (`play`) with its edit rows or the read-only viewer (`view`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Play,
    View,
}

impl Surface {
    /// 🔑️ The body key of the window `role`: `norm.iso16757.<play|view>.<role>`.
    pub fn body_key(self, role: &str) -> String {
        blocks::body_key(VARIANT, self == Self::View, role)
    }

    /// 🎛️ The controller the rows of this surface select and edit through.
    pub fn controller(self) -> &'static str {
        if self == Self::Play { "s.norm-product-data.iso16757@1/*#editor" } else { "s.norm-product-data.iso16757@1/*#viewer" }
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
/// 🖐️ The three modes of ISO 16757 work and their window trees per device class: Catalogue browses classes, series and products, Product sets the preview beside the property sheet, Ports works the connections; desktop docks, tablet pairs a primary window with a tabbed side, mobile is one tab bar.
pub fn workspace() -> Workspace {
    Workspace {
        variant: VARIANT,
        modes: vec![
            WorkspaceMode::new(MODE_CATALOGUE, "Catalogue", "Katalog", "folder-tree", &[CLASSES], pane_row(vec![(0.30, pane_window(CLASSES)), (0.42, pane_window(SHEET)), (0.28, pane_window(CHECKS))]), pane_row(vec![(0.45, pane_window(CLASSES)), (0.55, pane_tabs(&[SHEET, CHECKS]))]), pane_tabs_active(&[CLASSES, SHEET, CHECKS], CLASSES)),
            WorkspaceMode::new(MODE_PRODUCT, "Product", "Produkt", "package", &[GEOMETRY, SHEET], pane_row(vec![(0.38, pane_column(vec![(0.55, pane_window(GEOMETRY)), (0.45, pane_tabs(&[VIEWPORT, DIAGRAMS]))])), (0.34, pane_window(SHEET)), (0.28, pane_window(CHECKS))]), pane_row(vec![(0.55, pane_tabs(&[GEOMETRY, VIEWPORT, DIAGRAMS])), (0.45, pane_tabs(&[SHEET, CHECKS]))]), pane_tabs_active(&[GEOMETRY, SHEET, VIEWPORT, DIAGRAMS, CHECKS], GEOMETRY)),
            WorkspaceMode::new(MODE_PORTS, "Ports", "Anschlüsse", "plug", &[PORTS], pane_row(vec![(0.42, pane_window(PORTS)), (0.34, pane_window(GEOMETRY)), (0.24, pane_window(CHECKS))]), pane_row(vec![(0.55, pane_window(PORTS)), (0.45, pane_tabs(&[GEOMETRY, CHECKS]))]), pane_tabs_active(&[PORTS, GEOMETRY, CHECKS], PORTS)),
        ],
    }
}

/// 🪟️ The signature windows with their English and German titles and icons.
const SIGNATURE_WINDOWS: [SignatureWindow<'static>; 4] = [
    (CLASSES, ("Class hierarchy", "Klassenhierarchie"), "folder-tree"),
    (SHEET, ("Property sheet", "Merkmalsblatt"), "sliders"),
    (GEOMETRY, ("Product geometry", "Produktgeometrie"), "box"),
    (PORTS, ("Connection ports", "Anschlüsse"), "plug"),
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
    pub document: &'a Iso16757Snapshot,
    pub report: &'a CheckReport,
    pub picked: &'a [String],
    pub locale: Locale,
    pub windows: &'a TreeWindows<'w>,
}

/// 🪟️ The body of the signature window `role`, short enough to be drawn at any viewport height: rows that do not fit arrive on scrolling.
pub fn render(role: &str, context: &Context<'_, '_>) -> UiAssemblyResult<BuiltNode> {
    match role {
        CLASSES => windows::classes::render(context),
        SHEET => windows::sheet::render(context),
        GEOMETRY => windows::geometry::render(context),
        _ => windows::ports::render(context),
    }
    .and_then(semio_s_plugin_norm_app_surface::fit_surface)
}

/// ✂️ `text` as long as one text of a window may be; a longer one ends in the clip mark of the framework, so it never costs the visitor the whole window.
fn elided(text: &str) -> String {
    semio_plugin::UiText::clipped(text).as_str().to_owned()
}

fn info_row(id: &str, label: &str, description: Option<String>) -> UiAssemblyResult<BuiltNode> {
    semio_s_plugin_norm_app_surface::handcrafted_panels::info_row(id, &elided(label), description.as_deref().map(elided))
}

fn pick_row(collection: &str, id: &str, label: &str, description: Option<String>, selected: bool) -> UiAssemblyResult<BuiltNode> {
    semio_s_plugin_norm_app_surface::handcrafted_panels::pick_row(collection, id, &elided(label), description.as_deref().map(elided), selected)
}
//#endregion 🔖️Render

//#region 🧪️SelectionCases
#[cfg(test)]
#[path = "🧪️tests/🖱️selection-cases/🦀️.rs"]
pub mod selection_cases;
//#endregion 🧪️SelectionCases
