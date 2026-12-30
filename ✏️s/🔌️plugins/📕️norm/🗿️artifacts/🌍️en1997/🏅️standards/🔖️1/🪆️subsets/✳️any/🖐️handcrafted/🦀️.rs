//! 🖐️ EN 1997 handcrafted workspace: the three modes of a geotechnical design (ground model, foundations, retaining structures), the signature windows that draw and edit the domain objects of the standard (soil profile log, footing with contact pressure, design approach panel, retaining wall sheet) and the window tree of each mode on each device class. The editor and the read-only viewer mount this one module; the viewer passes no controller, so the same rows read as text.
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; commands: `setField`, `insertItem`, `removeItem`.

use semio_framework_value::{DslValue, ToValue};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, WindowKindDefinition};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
use semio_s_plugin_norm_app_surface::{blocks, get_value_at_path, pane_column, pane_row, pane_tabs, pane_window, signature_entry, signature_field_rows, signature_status_row, status_glyph_text, ui_error, NormFieldMetaFn, SignatureContext, Workspace, WorkspaceMode, OPEN_OVERVIEW_ROWS};
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, UnitSystem};
use semio_s_plugin_norm_structural_scene::Diagram2d;
use semio_ui_locale::{Locale, LocalizedLabel};

#[path = "🎯️design-approach/🦀️.rs"]
pub mod design_approach;
#[path = "🕳️empty-fields/🦀️.rs"]
pub mod empty_fields;
#[path = "🦶️footing/🦀️.rs"]
pub mod footing;
#[path = "🧱️retaining-wall/🦀️.rs"]
pub mod retaining_wall;
#[path = "🪨️soil-profile/🦀️.rs"]
pub mod soil_profile;

//#region 🔖️Constants
pub const VARIANT: &str = "en1997";
pub const MODE_GROUND: &str = "ground";
pub const MODE_FOUNDATIONS: &str = "foundations";
pub const MODE_RETAINING: &str = "retaining";
pub const ROLE_SOIL_PROFILE: &str = "soil-profile";
pub const ROLE_FOOTING: &str = "footing";
pub const ROLE_DESIGN_APPROACH: &str = "design-approach";
pub const ROLE_RETAINING_WALL: &str = "retaining-wall";
pub const SIGNATURE_ROLES: [&str; 4] = [ROLE_SOIL_PROFILE, ROLE_FOOTING, ROLE_DESIGN_APPROACH, ROLE_RETAINING_WALL];
//#endregion 🔖️Constants

//#region 🔖️Workspace
/// 🖐️ The workspace of the editor (`viewer` false) or of the read-only viewer: the viewer drops the inspector and the outliner, whose rows only edit.
pub fn workspace(viewer: bool) -> Workspace {
    let side = |editor: &[&'static str], viewer_roles: &[&'static str]| pane_tabs(if viewer { viewer_roles } else { editor });
    let ground = WorkspaceMode::new(
        MODE_GROUND,
        "Ground model",
        "Baugrundmodell",
        "layers",
        &[ROLE_SOIL_PROFILE],
        pane_row(vec![(2.2, pane_window(ROLE_SOIL_PROFILE)), (2.0, pane_column(vec![(1.0, pane_window("viewport")), (1.0, pane_window("checks"))])), (1.4, side(&["properties", "outliner"], &["diagrams"]))]),
        pane_row(vec![(1.0, pane_window(ROLE_SOIL_PROFILE)), (1.0, side(&["viewport", "checks", "properties", "outliner"], &["viewport", "checks", "diagrams"]))]),
        side(&[ROLE_SOIL_PROFILE, "viewport", "checks", "properties", "outliner"], &[ROLE_SOIL_PROFILE, "viewport", "checks", "diagrams"]),
    );
    let foundations = WorkspaceMode::new(
        MODE_FOUNDATIONS,
        "Foundations",
        "Gründungen",
        "square",
        &[ROLE_FOOTING, ROLE_DESIGN_APPROACH],
        pane_row(vec![(2.0, pane_column(vec![(1.5, pane_window(ROLE_FOOTING)), (1.0, pane_window(ROLE_DESIGN_APPROACH))])), (1.6, pane_column(vec![(1.0, pane_window("viewport")), (1.0, pane_window("diagrams"))])), (1.2, side(&["checks", "properties"], &["checks"]))]),
        pane_row(vec![(1.0, pane_tabs(&[ROLE_FOOTING, ROLE_DESIGN_APPROACH])), (1.0, side(&["viewport", "diagrams", "checks", "properties"], &["viewport", "diagrams", "checks"]))]),
        side(&[ROLE_FOOTING, ROLE_DESIGN_APPROACH, "checks", "viewport", "diagrams", "properties"], &[ROLE_FOOTING, ROLE_DESIGN_APPROACH, "checks", "viewport", "diagrams"]),
    );
    let retaining = WorkspaceMode::new(
        MODE_RETAINING,
        "Retaining",
        "Stützbauwerke",
        "land-plot",
        &[ROLE_RETAINING_WALL],
        pane_row(vec![(2.0, pane_window(ROLE_RETAINING_WALL)), (1.6, pane_column(vec![(1.0, pane_window("viewport")), (1.0, pane_window("diagrams"))])), (1.2, side(&["checks", "properties", "outliner"], &["checks"]))]),
        pane_row(vec![(1.0, pane_window(ROLE_RETAINING_WALL)), (1.0, side(&["viewport", "diagrams", "checks", "properties"], &["viewport", "diagrams", "checks"]))]),
        side(&[ROLE_RETAINING_WALL, "viewport", "diagrams", "checks", "properties", "outliner"], &[ROLE_RETAINING_WALL, "viewport", "diagrams", "checks"]),
    );
    Workspace { variant: VARIANT, modes: vec![ground, foundations, retaining] }
}

/// 🧱️ The window kinds of the signature windows: canvas surfaces bound to the `norm.en1997` interaction domain, with the diagram actions, named in the vocabulary of the standard.
pub fn signature_window_definitions() -> Vec<WindowKindDefinition> {
    let workspace = workspace(false);
    [
        (ROLE_SOIL_PROFILE, "Soil profile log", "Baugrundprofil", "layers"),
        (ROLE_FOOTING, "Footing and contact pressure", "Fundament und Sohldruck", "square"),
        (ROLE_DESIGN_APPROACH, "Design approach", "Nachweisverfahren", "scale"),
        (ROLE_RETAINING_WALL, "Retaining wall sheet", "Stützwand-Datenblatt", "land-plot"),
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
    pub document: &'a En1997Snapshot,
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

/// 🚦️ The checks of the entity `id` in the order of [`CheckResult::verdict_cmp`], the governing one first.
pub fn governing_first<'r>(report: &'r CheckReport, id: &str) -> Vec<&'r CheckResult> {
    let mut checks: Vec<&CheckResult> = report.checks.iter().filter(|check| check.subject.entity_id == id).collect();
    checks.sort_by(|a, b| b.verdict_cmp(a));
    checks
}

/// 🚦️ Every check of the entity `id` as a scrolling list, the governing one first; the title names their number and the worst status, so a closed list hides no failure.
fn check_list(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, id: &str) -> UiAssemblyResult<BuiltNode> {
    let checks = governing_first(cx.report, id);
    let worst = checks.first().map(|check| format!(" · {}", status_glyph_text(check.status, cx.locale))).unwrap_or_default();
    let title = cx.say(&format!("Checks ({}){worst}", checks.len()), &format!("Nachweise ({}){worst}", checks.len()));
    signature_entry(sig.windows, &format!("{base}.checks.{id}"), title, checks.len() <= OPEN_OVERVIEW_ROWS, checks.len(), |index| {
        let check = checks[index];
        signature_status_row(format!("{base}.check.{id}.{index}"), check.title.resolve(&cx.locale), check.status, Some(check.utilization), cx.locale)
    })
}

/// 🧾️ The paths of `fields` of the row at `row` that the tree of the window holds.
fn held_paths(sig: &SignatureContext<'_>, row: &str, fields: &[&str]) -> Vec<String> {
    fields.iter().map(|field| format!("{row}.{field}")).filter(|path| get_value_at_path(sig.tree, path).is_ok()).collect()
}

/// 🎛️ The control row of the one field at `path`.
fn field_row(base: &str, sig: &SignatureContext<'_>, path: &String) -> UiAssemblyResult<BuiltNode> {
    signature_field_rows(base, sig, std::slice::from_ref(path))?.pop().ok_or_else(|| ui_error("ui.node.child"))
}

/// 🪟️ The body of the signature window `body_key`, or `None` for a key that is no signature window of this standard.
pub fn render(cx: &Cx<'_>, body_key_of_window: &str, windows: &TreeWindows<'_>) -> Option<UiAssemblyResult<BuiltNode>> {
    let tree = empty_fields::sheet_tree(cx.document.to_value());
    match body_key_of_window {
        key if key == blocks::body_key(VARIANT, false, ROLE_SOIL_PROFILE) => Some(soil_profile::render(cx, &tree, key, windows)),
        key if key == blocks::body_key(VARIANT, false, ROLE_FOOTING) => Some(footing::render(cx, &tree, key, windows)),
        key if key == blocks::body_key(VARIANT, false, ROLE_DESIGN_APPROACH) => Some(design_approach::render(cx, &tree, key, windows)),
        key if key == blocks::body_key(VARIANT, false, ROLE_RETAINING_WALL) => Some(retaining_wall::render(cx, &tree, key, windows)),
        _ => None,
    }
}

/// 📈️ The drawings whose bound markers the editor commits through `setFields`: the soil profile log and the footing sections.
pub fn diagrams(document: &En1997Snapshot) -> Vec<Diagram2d> {
    soil_profile::diagram(document).into_iter().chain(footing::diagrams(document)).collect()
}

//#endregion 🔖️Rendering

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
