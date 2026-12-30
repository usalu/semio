//! 🧰️ The standard windows of a norm workspace: the checks, outliner and properties windows every handcrafted norm composes into its modes. One building block parameterised by the norm id and the entity kinds of the standard; a norm states its composition and its signature windows, never a copy of these.
//!
//! 🔗️ Workspace and layouts: [`crate::Workspace`]; rows of the signature windows: [`crate::handcrafted_panels`]; spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`.

use crate::*;
use semio_framework_value::ToValue;
use semio_plugin::{TreeWindows, WindowKindDefinition};
use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
use std::sync::{Mutex, PoisonError};

//#region 🔖️Windows
/// 🪟️ One of the three standard windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandardWindow {
    Checks,
    Outliner,
    Properties,
}

impl StandardWindow {
    /// 🧾️ The three windows in the order a manifest declares them.
    pub const ALL: [Self; 3] = [Self::Outliner, Self::Properties, Self::Checks];

    /// 🎭️ The window role, the last part of the window kind id and the body key.
    pub fn role(self) -> &'static str {
        match self {
            Self::Checks => "checks",
            Self::Outliner => "outliner",
            Self::Properties => "properties",
        }
    }

    fn label(self) -> LocalizedLabel {
        match self {
            Self::Checks => LocalizedLabel::native("Checks", "Nachweise"),
            Self::Outliner => LocalizedLabel::native("Outliner", "Gliederung"),
            Self::Properties => LocalizedLabel::native("Properties", "Eigenschaften"),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Checks => "check-circle",
            Self::Outliner => "list-tree",
            Self::Properties => "sliders",
        }
    }
}

fn interned(text: String) -> &'static str {
    static POOL: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut pool = POOL.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = pool.iter().copied().find(|held| *held == text) {
        return found;
    }
    let leaked: &'static str = Box::leak(text.into_boxed_str());
    pool.push(leaked);
    leaked
}
//#endregion 🔖️Windows

//#region 🔖️Standard
/// 🧰️ The checks, outliner and properties windows of the norm `norm` over the entity kinds of its standard.
#[derive(Clone, Debug)]
pub struct StandardWindows {
    norm: &'static str,
    collections: Vec<OutlinedCollection>,
    reorderable: Option<&'static NormEditRules>,
}

impl StandardWindows {
    /// 🧰️ The windows of `norm` (`en1990`), the outliner listing `kinds` as `(document path, English label, German label)` first.
    pub fn new(norm: &'static str, kinds: impl IntoIterator<Item = (&'static str, &'static str, &'static str)>) -> Self {
        Self { norm, collections: kinds.into_iter().map(|(path, label_en, label_de)| OutlinedCollection { path, label_en, label_de }).collect(), reorderable: None }
    }

    /// ↕️ The outliner lets the member lists of the move rules of `rules` be reordered by drag and drop.
    pub fn reorderable(self, rules: &'static NormEditRules) -> Self {
        Self { reorderable: Some(rules), ..self }
    }

    /// 👁️ The windows of the read-only viewer of `norm`, which lists no entity kinds.
    pub fn viewer(norm: &'static str) -> Self {
        Self::new(norm, [])
    }

    /// 🆔️ The norm id.
    pub fn norm(&self) -> &'static str {
        self.norm
    }

    /// 🎯️ The interaction domain the rows of the windows select in: `norm.<norm>`.
    pub fn interaction_domain(&self) -> &'static str {
        interned(format!("norm.{}", self.norm))
    }

    /// 🆔️ The window kind id: `norm-<norm>-<role>`.
    pub fn window_id(&self, window: StandardWindow) -> &'static str {
        interned(visual_window_id(self.norm, window.role()))
    }

    /// 🔑️ The body key of the window in the editor (`norm.<norm>.play.<role>`) or the viewer (`norm.<norm>.view.<role>`).
    pub fn body_key(&self, window: StandardWindow, viewer: bool) -> &'static str {
        interned(crate::blocks::body_key(self.norm, viewer, window.role()))
    }

    /// 🔎️ The standard window a body key renders, `None` for any other body.
    pub fn window_of_body(&self, body_key: &str, viewer: bool) -> Option<StandardWindow> {
        StandardWindow::ALL.into_iter().find(|window| self.body_key(*window, viewer) == body_key)
    }

    /// 🧱️ The window kind of a standard window: the checks and the outliner of the editor pick in the interaction domain of the norm, the viewer reads only.
    pub fn definition(&self, window: StandardWindow, viewer: bool) -> WindowKindDefinition {
        let (id, body) = (self.window_id(window), self.body_key(window, viewer));
        match (window, viewer) {
            (StandardWindow::Properties, _) | (_, true) => window_definition(id, window.label(), body, window.icon()),
            _ => selectable_window_definition(self.norm, id, window.label(), body, window.icon()),
        }
    }

    /// 🧱️ The window kinds of the editor, outliner and properties and checks.
    pub fn editor_definitions(&self) -> Vec<WindowKindDefinition> {
        StandardWindow::ALL.into_iter().map(|window| self.definition(window, false)).collect()
    }

    /// 🌲️ The outlined entity collections in registry order, shared by the outliner window and the artifact panel.
    pub fn collections(&self) -> &[OutlinedCollection] {
        &self.collections
    }

    /// 🌲️ The value tree of the document the outliner window and the artifact panel read.
    pub fn tree<F: NormFamily>(host: &NormHost<F>) -> semio_framework_value::DslValue {
        host.document().to_value()
    }
}
//#endregion 🔖️Standard

//#region 🔖️Render
impl StandardWindows {
    /// ✅️ The checks window of the read-only viewer: the settled report with the check the view lane selected, without any controller so no row dispatches a command.
    pub fn render_viewer_checks(report: &PaintedReport, selected: Option<usize>, windows: &TreeWindows<'_>, locale: Locale, field_meta: Option<crate::NormFieldMetaFn>) -> UiAssemblyResult<BuiltNode> {
        render_checks_with(report, &ChecksViewState { selected, pending: report.pending(), ..ChecksViewState::default() }, &ChecksWindowSpec { field_meta, ..ChecksWindowSpec::default() }, windows, locale)
    }

    /// 🌲️ The outliner window: entity kinds first (registry order), then every other list of entities of the document, marking the selection the mirror resolved.
    pub fn render_outliner<F: NormFamily>(&self, host: &NormHost<F>, selection: &NormSelection, meta_fn: Option<NormFieldMetaFn>, locale: Locale, controller_id: &'static str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
        self.render_outliner_tree(&Self::tree(host), host.report(), selection, meta_fn, locale, controller_id, windows)
    }

    /// 🌲️ The outliner window over a value tree the norm lifted itself, for documents whose entity lists are not plain top-level arrays.
    pub fn render_outliner_tree(&self, tree: &semio_framework_value::DslValue, report: &CheckReport, selection: &NormSelection, meta_fn: Option<NormFieldMetaFn>, locale: Locale, controller_id: &'static str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
        let state = selection.outliner_state_in(self.interaction_domain());
        let state = match self.reorderable {
            Some(rules) => state.with_reorderable(rules),
            None => state,
        };
        render_outliner_document(tree, &self.collections, meta_fn, &OutlinerContext { report, locale, controller_id, windows, state: &state })
    }

    /// 🧾️ The properties window: the typed unit-aware inspector, the selection opening its rows and marking the field paths of the selected check.
    pub fn render_properties<F: NormFamily>(host: &NormHost<F>, selection: &NormSelection, meta_fn: Option<NormFieldMetaFn>, locale: Locale, controller_id: &'static str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
        render_inspector(host, locale, controller_id, meta_fn, windows, &selection.inspector_options())
    }

    /// 🧾️ The properties window of a norm with design cases: the inspector with the case catalogue `C` of the standard.
    pub fn render_properties_with_cases<F: NormFamily, C: CaseCatalogue>(host: &NormHost<F>, selection: &NormSelection, meta_fn: Option<NormFieldMetaFn>, locale: Locale, controller_id: &'static str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
        render_inspector_with_cases::<F, C>(host, locale, controller_id, meta_fn, windows, &selection.inspector_options())
    }
}
//#endregion 🔖️Render

//#region 🔖️Headless
/// 🧵️ The host view of a headless caller, such as a test, rendering the window kind `window_kind_id`: the calling thread owns its evaluation session as the window instance of that kind, so the exact window roster the framework requires names it. Spec: [`LiveRequest::thread_label`].
pub fn headless_view(window_kind_id: &str) -> semio_framework::ViewModel {
    let id = LiveRequest::thread_label();
    semio_framework::ViewModel { window_instances: vec![semio_plugin::ViewWindowInstance { id: id.clone(), window_kind_id: window_kind_id.to_owned() }], window_id: Some(id), ..semio_framework::ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) }
}
//#endregion 🔖️Headless

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
