//! 🖐️ EN 1998 handcrafted workspace: the three modes of a seismic design (site and spectrum, building, elements), the signature windows that draw and edit the domain objects of the standard (design spectrum editor, storey stack, elements sheet) and the window tree of each mode on each device class. The editor and the read-only viewer mount this one module; the viewer passes no controller, so the same rows read as text.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; commands: `setField`, `insertItem`, `removeItem`.

use semio_framework_value::{DslValue, ToValue};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1998_model::En1998Snapshot;
use semio_s_plugin_norm_app_surface::{blocks, pane_column, pane_row, pane_tabs, pane_window, signature_entry, signature_field_rows, signature_remove_row, ui_error, NormFieldMetaFn, SignatureContext, Workspace, WorkspaceMode};
use semio_s_plugin_norm_compliance::{CheckReport, UnitSystem};
use semio_ui_locale::{Locale, LocalizedLabel};

#[path = "🌊️design-spectrum/🦀️.rs"]
pub mod design_spectrum;
#[path = "🧩️elements/🦀️.rs"]
pub mod elements;
#[path = "🏢️storey-stack/🦀️.rs"]
pub mod storey_stack;

//#region 🔖️Constants
pub const VARIANT: &str = "en1998";
pub const MODE_SITE: &str = "site";
pub const MODE_BUILDING: &str = "building";
pub const MODE_ELEMENTS: &str = "elements";
pub const ROLE_DESIGN_SPECTRUM: &str = "design-spectrum";
pub const ROLE_STOREY_STACK: &str = "storey-stack";
pub const ROLE_ELEMENTS: &str = "elements";
pub const SIGNATURE_ROLES: [&str; 3] = [ROLE_DESIGN_SPECTRUM, ROLE_STOREY_STACK, ROLE_ELEMENTS];
//#endregion 🔖️Constants

//#region 🔖️Workspace
/// 🖐️ The workspace of the editor (`viewer` false) or of the read-only viewer: the viewer drops the inspector and the outliner, whose rows only edit.
pub fn workspace(viewer: bool) -> Workspace {
    let side = |editor: &[&'static str], viewer_roles: &[&'static str]| pane_tabs(if viewer { viewer_roles } else { editor });
    let site = WorkspaceMode::new(
        MODE_SITE,
        "Site and spectrum",
        "Standort und Spektrum",
        "activity",
        &[ROLE_DESIGN_SPECTRUM],
        pane_row(vec![(2.4, pane_window(ROLE_DESIGN_SPECTRUM)), (2.0, pane_column(vec![(1.0, pane_window("viewport")), (1.0, pane_window("checks"))])), (1.4, side(&["properties", "outliner"], &["diagrams"]))]),
        pane_row(vec![(1.0, pane_window(ROLE_DESIGN_SPECTRUM)), (1.0, side(&["viewport", "checks", "properties", "outliner"], &["viewport", "checks", "diagrams"]))]),
        side(&[ROLE_DESIGN_SPECTRUM, "viewport", "checks", "properties", "outliner"], &[ROLE_DESIGN_SPECTRUM, "viewport", "checks", "diagrams"]),
    );
    let building = WorkspaceMode::new(
        MODE_BUILDING,
        "Building",
        "Gebäude",
        "building",
        &[ROLE_STOREY_STACK],
        pane_row(vec![(2.4, pane_window(ROLE_STOREY_STACK)), (2.0, pane_column(vec![(1.0, pane_window("viewport")), (1.0, pane_window("diagrams"))])), (1.3, side(&["checks", "properties", "outliner"], &["checks"]))]),
        pane_row(vec![(1.0, pane_window(ROLE_STOREY_STACK)), (1.0, side(&["viewport", "diagrams", "checks", "properties"], &["viewport", "diagrams", "checks"]))]),
        side(&[ROLE_STOREY_STACK, "checks", "viewport", "diagrams", "properties", "outliner"], &[ROLE_STOREY_STACK, "checks", "viewport", "diagrams"]),
    );
    let elements = WorkspaceMode::new(
        MODE_ELEMENTS,
        "Elements",
        "Bauteile",
        "columns",
        &[ROLE_ELEMENTS],
        pane_row(vec![(2.4, pane_window(ROLE_ELEMENTS)), (2.0, pane_window("viewport")), (1.4, side(&["checks", "properties", "outliner"], &["checks"]))]),
        pane_row(vec![(1.0, pane_window(ROLE_ELEMENTS)), (1.0, side(&["viewport", "checks", "properties"], &["viewport", "checks"]))]),
        side(&[ROLE_ELEMENTS, "checks", "viewport", "properties", "outliner"], &[ROLE_ELEMENTS, "checks", "viewport"]),
    );
    Workspace { variant: VARIANT, modes: vec![site, building, elements] }
}

/// 🧱️ The window kinds of the signature windows: canvas surfaces bound to the `norm.en1998` interaction domain, with the diagram actions, named in the vocabulary of the standard.
pub fn signature_window_definitions() -> Vec<WindowKindDefinition> {
    let workspace = workspace(false);
    [
        (ROLE_DESIGN_SPECTRUM, "Design spectrum", "Bemessungsspektrum", "activity"),
        (ROLE_STOREY_STACK, "Storey stack", "Geschossstapel", "layers"),
        (ROLE_ELEMENTS, "Elements", "Bauteile", "columns"),
    ]
    .into_iter()
    .map(|(role, en, de, icon)| WindowKindDefinition { id: workspace.window_id(role), ..semio_s_plugin_norm_app_surface::diagram_window_definition(VARIANT, LocalizedLabel::native(en, de), &blocks::body_key(VARIANT, false, role), icon) })
    .collect()
}
//#endregion 🔖️Workspace

//#region 🔖️Rendering
/// 🎛️ What every signature window reads: the document and its report, the controller of the editor (`None` in the viewer), the field meta of the editor and the locale.
#[derive(Clone, Copy)]
pub struct Cx<'a> {
    pub document: &'a En1998Snapshot,
    pub report: &'a CheckReport,
    pub controller: Option<&'static str>,
    pub meta_fn: Option<NormFieldMetaFn>,
    pub locale: Locale,
}

impl<'a> Cx<'a> {
    /// 🗣️ English or German text.
    pub fn say(&self, en: &str, de: &str) -> String {
        semio_s_plugin_norm_app_surface::chrome(en, de, self.locale)
    }

    /// 🧭️ The signature context over the document tree and the tree windows of the body.
    pub fn signature<'t>(&self, tree: &'t DslValue, windows: &'t TreeWindows<'t>) -> SignatureContext<'t> {
        SignatureContext { tree, controller: self.controller, meta_fn: self.meta_fn, locale: self.locale, system: UnitSystem::Engineering, windows }
    }
}

/// 🧱️ One row of an entry, built only while the host shows it.
pub type LazyRow<'r> = Box<dyn Fn() -> UiAssemblyResult<BuiltNode> + 'r>;

fn present(row: Option<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    row.ok_or_else(|| ui_error("ui.node.child"))
}

/// 🗂️ One entry of a scrolling list with `rows`, of which only the shown ones are built.
pub fn lazy_entry(sig: &SignatureContext<'_>, id: &str, title: String, open: bool, rows: &[LazyRow<'_>]) -> UiAssemblyResult<BuiltNode> {
    signature_entry(sig.windows, id, title, open, rows.len(), |slot| rows[slot]())
}

/// 🎛️ One editable row per path.
pub fn lazy_fields<'r>(base: &'r str, sig: &'r SignatureContext<'_>, paths: Vec<String>) -> impl Iterator<Item = LazyRow<'r>> {
    paths.into_iter().map(move |path| Box::new(move || present(signature_field_rows(base, sig, std::slice::from_ref(&path))?.pop())) as LazyRow<'r>)
}

/// ➖️ The row that removes the entry `index` of `list` while the window edits.
pub fn lazy_remove<'r>(base: &'r str, sig: &'r SignatureContext<'_>, list: String, index: usize, (en, de): (&'r str, &'r str)) -> Option<LazyRow<'r>> {
    sig.controller.is_some().then(|| Box::new(move || present(signature_remove_row(base, sig, &list, index, en, de)?)) as LazyRow<'r>)
}

/// ➕️ The row that adds an entry at the end of `list` while the window edits.
pub fn lazy_add<'r>(base: &'r str, sig: &'r SignatureContext<'_>, list: String, count: usize, (en, de): (&'r str, &'r str)) -> Option<LazyRow<'r>> {
    sig.controller.is_some().then(|| Box::new(move || present(blocks::add_row(sig.controller, sig.locale, base, &list, count, en, de)?)) as LazyRow<'r>)
}

/// 🪟️ The body of the signature window `body_key`, or `None` for a key that is no signature window of this standard.
pub fn render(cx: &Cx<'_>, body_key_of_window: &str, windows: &TreeWindows<'_>) -> Option<UiAssemblyResult<BuiltNode>> {
    let tree = cx.document.to_value();
    match body_key_of_window {
        key if key == blocks::body_key(VARIANT, false, ROLE_DESIGN_SPECTRUM) => Some(design_spectrum::render(cx, &tree, key, windows)),
        key if key == blocks::body_key(VARIANT, false, ROLE_STOREY_STACK) => Some(storey_stack::render(cx, &tree, key, windows)),
        key if key == blocks::body_key(VARIANT, false, ROLE_ELEMENTS) => Some(elements::render(cx, &tree, key, windows)),
        _ => None,
    }
}

//#endregion 🔖️Rendering

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
