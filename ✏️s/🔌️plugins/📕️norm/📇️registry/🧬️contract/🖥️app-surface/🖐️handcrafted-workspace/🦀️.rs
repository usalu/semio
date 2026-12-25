//! 🖐️ Handcrafted norm workspaces: the building block a norm app uses to declare its own modes and its own window tree per mode and device class, instead of the one shared dock. A norm states its modes as data ([`Workspace`]); this module turns them into mode definitions, named layouts and the layout the shell hook chooses for a device. See [`super`].
//!
//! 🔌️ Registration: every `create_*_app` and `create_*_viewer` of a norm builds its [`Workspace`], calls [`register_workspace`] with it once (`register_workspace(viewer, &workspace)`, `viewer` true for the read-only viewer) and feeds the same value to the app builder (`mode_defs`, `default_mode_id`, `default_layout`, `named_layouts`); the plugin composition installs `NormShellHooks` through `PluginBuilder::shell_hooks` and builds the apps while it assembles the plugin, so the registration is in place before the shell asks. The shell asks the hook with the active mode of the open app (`ShellLayoutRequest::mode_id`) on start, resize, input modality, selection and every mode switch, and the hook answers with the layout `<variant>-<mode>-<device>` of [`workspace_layout_choice`]; [`Workspace::app_disagreement`] is the law a norm test applies to its app definition (`workspace.app_disagreement(viewer, &app.default_mode_id, app.modes.iter(), &app.named_layouts)`).
//!
//! 🔗️ Spec: `GET-NORM-PLUGIN-WORKING-END-TO-END/handcrafted-norm-uis-2026-12-07.md`; the shell seam is `semio_framework::PluginShellHooks::choose_layout`.

use crate::viewport3d::config::DeviceClass;
use semio_plugin::{Axis, ModeDefinition, NamedLayout, WindowLayout, WindowLayoutNode};
use semio_ui_locale::LocalizedLabel;
use std::sync::{Mutex, PoisonError};

//#region 🔖️Panes
/// 🧱️ A window tree of one mode and device class: a window role, a tab stack of roles, or a row or column of shares of panes.
#[derive(Clone, Debug, PartialEq)]
pub enum Pane {
    Window(&'static str),
    Tabs(Vec<&'static str>, Option<&'static str>),
    Row(Vec<(f64, Pane)>),
    Column(Vec<(f64, Pane)>),
}

impl Pane {
    /// 🪟️ Every window role of the pane in reading order, each once.
    pub fn roles(&self) -> Vec<&'static str> {
        let mut roles = Vec::new();
        self.collect(&mut roles);
        roles
    }

    fn collect(&self, roles: &mut Vec<&'static str>) {
        match self {
            Self::Window(role) => push_unique(roles, role),
            Self::Tabs(tabs, _) => tabs.iter().for_each(|role| push_unique(roles, role)),
            Self::Row(parts) | Self::Column(parts) => parts.iter().for_each(|(_, pane)| pane.collect(roles)),
        }
    }

    fn node(&self, variant: &str, size: Option<f64>) -> WindowLayoutNode {
        let window = |role: &str| WindowLayoutNode::Window { window_kind_id: crate::visual_window_id(variant, role), title: None, instance_id: None, template_id: None, corner: None };
        match self {
            Self::Window(role) => WindowLayoutNode::Stack { size, active_window_id: None, children: vec![window(role)] },
            Self::Tabs(tabs, active) => WindowLayoutNode::Stack { size, active_window_id: active.map(|role| crate::visual_window_id(variant, role)), children: tabs.iter().map(|role| window(role)).collect() },
            Self::Row(parts) => split(variant, Axis::Horizontal, size, parts),
            Self::Column(parts) => split(variant, Axis::Vertical, size, parts),
        }
    }
}

fn push_unique(roles: &mut Vec<&'static str>, role: &'static str) {
    if !roles.contains(&role) {
        roles.push(role);
    }
}

fn split(variant: &str, axis: Axis, size: Option<f64>, parts: &[(f64, Pane)]) -> WindowLayoutNode {
    let total: f64 = parts.iter().map(|(share, _)| share).sum();
    let children = parts.iter().map(|(share, pane)| pane.node(variant, Some(share / total.max(f64::EPSILON)))).collect();
    WindowLayoutNode::Split { axis, size, children }
}

/// 🪟️ One window as a full-size pane.
pub fn pane_window(role: &'static str) -> Pane {
    Pane::Window(role)
}

/// 🗂️ A tab stack, the first role active.
pub fn pane_tabs(roles: &[&'static str]) -> Pane {
    Pane::Tabs(roles.to_vec(), roles.first().copied())
}

/// 🗂️ A tab stack with an explicit active role.
pub fn pane_tabs_active(roles: &[&'static str], active: &'static str) -> Pane {
    Pane::Tabs(roles.to_vec(), Some(active))
}

/// ↔️ Panes side by side in the given shares.
pub fn pane_row(parts: Vec<(f64, Pane)>) -> Pane {
    Pane::Row(parts)
}

/// ↕️ Panes stacked in the given shares.
pub fn pane_column(parts: Vec<(f64, Pane)>) -> Pane {
    Pane::Column(parts)
}
//#endregion 🔖️Panes

//#region 🔖️Workspace
/// 🧭️ One mode of a norm workspace: its id and bilingual label, the signature windows that draw and edit the domain object of the standard, and the window tree of each device class.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceMode {
    pub id: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub icon: &'static str,
    pub signature: Vec<&'static str>,
    pub desktop: Pane,
    pub tablet: Pane,
    pub mobile: Pane,
}

impl WorkspaceMode {
    /// 🧭️ A mode from its vocabulary, its signature windows and one pane per device class.
    pub fn new(id: &'static str, en: &'static str, de: &'static str, icon: &'static str, signature: &[&'static str], desktop: Pane, tablet: Pane, mobile: Pane) -> Self {
        Self { id, en, de, icon, signature: signature.to_vec(), desktop, tablet, mobile }
    }

    /// 🎭️ A mode about one `primary` window: the tablet puts it beside a tabbed side pane of every other role of `order` and a phone gets one tab bar of `order` with the primary window active, both holding every window so a focus request never lands on a missing window; the viewer leaves out the windows it drops.
    pub fn about(viewer: bool, id: &'static str, en: &'static str, de: &'static str, icon: &'static str, signature: &[&'static str], primary: &'static str, order: &[&'static str], desktop: Pane) -> Self {
        let shown: Vec<&'static str> = order.iter().copied().filter(|role| !(viewer && blocks::viewer_drops(role))).collect();
        let side: Vec<&'static str> = shown.iter().copied().filter(|role| *role != primary).collect();
        let tablet = pane_row(vec![(0.6, pane_window(primary)), (0.4, pane_tabs(&side))]);
        Self::new(id, en, de, icon, signature, desktop, tablet, pane_tabs_active(&shown, primary))
    }

    /// 🪟️ The window roles of the mode: the union over the three device classes, desktop order first.
    pub fn windows(&self) -> Vec<&'static str> {
        let mut roles = self.desktop.roles();
        self.tablet.roles().into_iter().chain(self.mobile.roles()).for_each(|role| push_unique(&mut roles, role));
        roles
    }

    /// 🪟️ The pane of a device class.
    pub fn pane(&self, device: DeviceClass) -> &Pane {
        match device {
            DeviceClass::Desktop => &self.desktop,
            DeviceClass::Tablet => &self.tablet,
            DeviceClass::Mobile => &self.mobile,
        }
    }
}

/// 📋️ What a workspace says about one mode, the shape the language-agnostic fixture lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModeSummary {
    pub id: String,
    pub windows: Vec<String>,
    pub signature: Vec<String>,
}

/// 🖐️ The handcrafted workspace of one norm app (editor or viewer): its modes in the order the standard works through them.
#[derive(Clone, Debug, PartialEq)]
pub struct Workspace {
    pub variant: &'static str,
    pub modes: Vec<WorkspaceMode>,
}

fn device_name(device: DeviceClass) -> &'static str {
    match device {
        DeviceClass::Desktop => "desktop",
        DeviceClass::Tablet => "tablet",
        DeviceClass::Mobile => "mobile",
    }
}

const DEVICES: [DeviceClass; 3] = [DeviceClass::Desktop, DeviceClass::Tablet, DeviceClass::Mobile];

impl Workspace {
    /// 🆔️ The window kind id of a role of this workspace.
    pub fn window_id(&self, role: &str) -> String {
        crate::visual_window_id(self.variant, role)
    }

    /// 🗄️ Registers the workspace of the app (`viewer` for the read-only viewer) so the shell hook answers its layout request with it.
    pub fn register(&self, viewer: bool) {
        register_workspace(viewer, self);
    }

    fn mode(&self, mode: &str) -> Option<&WorkspaceMode> {
        self.modes.iter().find(|candidate| candidate.id == mode)
    }

    /// 🆔️ The id of the named layout of a mode and device class: `<variant>-<mode>-<device>`.
    pub fn layout_id(&self, mode: &str, device: DeviceClass) -> String {
        format!("{}-{mode}-{}", self.variant, device_name(device))
    }

    /// 🪟️ The window layout of a mode and device class.
    pub fn layout(&self, mode: &str, device: DeviceClass) -> Option<WindowLayout> {
        self.mode(mode).map(|mode| WindowLayout { root: mode.pane(device).node(self.variant, None) })
    }

    /// 🏁️ The first mode, the app's default.
    pub fn default_mode_id(&self) -> &'static str {
        self.modes.first().map_or("", |mode| mode.id)
    }

    /// 🎭️ The mode a shell request stands for: `mode` when the workspace declares it, else the default mode (a shell that does not know the mode yet, or an app whose modes were not declared by this workspace).
    pub fn resolved_mode_id(&self, mode: &str) -> &'static str {
        self.mode(mode).map_or_else(|| self.default_mode_id(), |mode| mode.id)
    }

    /// 🪟️ The layout of the default mode on the desktop, the app-level default layout.
    pub fn default_layout(&self) -> WindowLayout {
        self.layout(self.default_mode_id(), DeviceClass::Desktop).unwrap_or(WindowLayout { root: WindowLayoutNode::Stack { size: None, active_window_id: None, children: Vec::new() } })
    }

    /// 🧭️ The mode definitions, each bound to its desktop layout.
    pub fn mode_definitions(&self) -> Vec<ModeDefinition> {
        self.modes.iter().map(|mode| ModeDefinition { id: mode.id.into(), label: LocalizedLabel::native(mode.en, mode.de), icon_id: mode.icon.into(), tools: Vec::new(), layout_id: Some(self.layout_id(mode.id, DeviceClass::Desktop)), commands: Vec::new() }).collect()
    }

    /// 📱️ The named layouts, one per mode and device class, for the shell to switch by device.
    pub fn named_layouts(&self) -> Vec<NamedLayout> {
        self.modes
            .iter()
            .flat_map(|mode| DEVICES.into_iter().filter_map(move |device| self.layout(mode.id, device).map(|layout| semio_plugin::create_named_layout(self.layout_id(mode.id, device), LocalizedLabel::native(&format!("{} · {}", mode.en, device_name(device)), &format!("{} · {}", mode.de, match device { DeviceClass::Mobile => "Mobil", DeviceClass::Tablet => "Tablet", DeviceClass::Desktop => "Desktop" })), layout, "builtin", None, None))))
            .collect()
    }

    /// 🧪️ The first disagreement between the workspace, the mode definitions, default mode and named layouts of the app built from it, and the registered shell-hook answer, or `None` when the mode definitions, the default mode, the named layouts and [`workspace_layout_choice`] agree for every mode and device class.
    pub fn app_disagreement<'a>(&self, viewer: bool, default_mode_id: &str, modes: impl IntoIterator<Item = &'a ModeDefinition>, named_layouts: &[NamedLayout]) -> Option<String> {
        if default_mode_id != self.default_mode_id() {
            return Some(format!("default mode {default_mode_id:?} differs from {:?}", self.default_mode_id()));
        }
        let modes: Vec<&ModeDefinition> = modes.into_iter().collect();
        for mode in &self.modes {
            let Some(definition) = modes.iter().copied().find(|candidate| candidate.id == mode.id) else { return Some(format!("mode {} is not declared by the app", mode.id)) };
            let desktop = self.layout_id(mode.id, DeviceClass::Desktop);
            if definition.layout_id.as_deref() != Some(desktop.as_str()) {
                return Some(format!("mode {} binds {:?}, not {desktop}", mode.id, definition.layout_id));
            }
            for device in DEVICES {
                let id = self.layout_id(mode.id, device);
                let Some(named) = named_layouts.iter().find(|named| named.id == id) else { return Some(format!("named layout {id} is missing")) };
                match workspace_layout_choice(self.variant, viewer, mode.id, device) {
                    Some((chosen, layout)) if chosen == id && Some(&layout) == self.layout(mode.id, device).as_ref() && layout == named.layout => {}
                    other => return Some(format!("the shell hook answers {:?} for {id}", other.map(|(chosen, _)| chosen))),
                }
            }
        }
        None
    }

    /// 🪟️ Every window role of the workspace, each once, in mode order.
    pub fn roles(&self) -> Vec<&'static str> {
        let mut roles = Vec::new();
        self.modes.iter().flat_map(WorkspaceMode::windows).for_each(|role| push_unique(&mut roles, role));
        roles
    }

    /// 📋️ The modes with their windows and signature windows.
    pub fn summary(&self) -> Vec<ModeSummary> {
        self.modes.iter().map(|mode| ModeSummary { id: mode.id.to_owned(), windows: mode.windows().into_iter().map(str::to_owned).collect(), signature: mode.signature.iter().map(|role| (*role).to_owned()).collect() }).collect()
    }

    /// 🧪️ The first disagreement between the workspace and an expected summary, or `None` when they agree; the shared law every norm test of its language-agnostic fixture uses.
    pub fn disagreement(&self, expected: &[ModeSummary]) -> Option<String> {
        let actual = self.summary();
        if actual.iter().map(|mode| &mode.id).ne(expected.iter().map(|mode| &mode.id)) {
            return Some(format!("modes {:?} differ from {:?}", actual.iter().map(|mode| &mode.id).collect::<Vec<_>>(), expected.iter().map(|mode| &mode.id).collect::<Vec<_>>()));
        }
        actual.iter().zip(expected).find(|(actual, expected)| actual != expected).map(|(actual, expected)| format!("mode {}: {actual:?} differs from {expected:?}", actual.id))
    }
}
//#endregion 🔖️Workspace

//#region 🔖️Registry
static WORKSPACES: Mutex<Vec<(bool, Workspace)>> = Mutex::new(Vec::new());

/// 🗄️ Registers the workspace of an app (`viewer` for the read-only viewer) so the shell hook answers its layout request with it; a second registration of the same variant and kind replaces the first.
pub fn register_workspace(viewer: bool, workspace: &Workspace) {
    let mut all = WORKSPACES.lock().unwrap_or_else(PoisonError::into_inner);
    all.retain(|(kind, held)| !(*kind == viewer && held.variant == workspace.variant));
    all.push((viewer, workspace.clone()));
}

/// 🧭️ The layout id and layout the shell hook chooses for a registered app in the active `mode` on a device class: the layout of that mode (the default mode's for an unknown or empty one) with the stable id `<variant>-<mode>-<device>` the mode's named layout carries; `None` while the variant has no registered workspace, so the shared dock applies.
pub fn workspace_layout_choice(variant: &str, viewer: bool, mode: &str, device: DeviceClass) -> Option<(String, WindowLayout)> {
    let all = WORKSPACES.lock().unwrap_or_else(PoisonError::into_inner);
    let (_, workspace) = all.iter().find(|(kind, held)| *kind == viewer && held.variant == variant)?;
    let mode = workspace.resolved_mode_id(mode);
    Some((workspace.layout_id(mode, device), workspace.layout(mode, device)?))
}

/// 🏷️ The variant of the registered workspace whose id appears in `app_id`, so apps outside the Eurocode family (DIN, VDI, ISO) take part in the hook as well.
pub fn registered_workspace_variant(app_id: &str) -> Option<&'static str> {
    WORKSPACES.lock().unwrap_or_else(PoisonError::into_inner).iter().map(|(_, held)| held.variant).find(|variant| app_id.contains(variant))
}

/// 🏷️ The registered workspace variant a window id `norm-<variant>-<role>` belongs to.
pub fn registered_workspace_variant_of_window(window_id: &str) -> Option<&'static str> {
    let variant = window_id.strip_prefix("norm-")?.split('-').next()?;
    WORKSPACES.lock().unwrap_or_else(PoisonError::into_inner).iter().map(|(_, held)| held.variant).find(|held| *held == variant)
}
//#endregion 🔖️Registry

//#region 🔖️Blocks
/// 🧱️ The norm-agnostic pieces every handcrafted norm workspace is assembled from: body keys and window kinds, the viewer-aware pane builders, the mode shapes shared by several norms and the tree rows of a signature window. A norm states only its ids, labels and window trees.
pub mod blocks {
    use super::*;
    use crate::{action_args_map, chrome, norm_action, norm_ui_label, ui_value_text};
    use semio_framework_value::{DslValue, ToValue};
    use semio_ui_locale::Locale;
    use semio_plugin::{tree_item_with_action, BuiltNode, UiAssemblyResult, UiValue, WindowKindDefinition};

    /// 🔑️ The body key of a window role: `norm.<variant>.play.<role>` in the editor, `norm.<variant>.view.<role>` in the viewer.
    pub fn body_key(variant: &str, viewer: bool, role: &str) -> String {
        format!("norm.{variant}.{}.{role}", if viewer { "view" } else { "play" })
    }

    /// 🚫️ Whether the read-only viewer drops the window `role`: the outliner and the properties windows only edit.
    pub fn viewer_drops(role: &str) -> bool {
        matches!(role, "outliner" | "properties")
    }

    /// 🗂️ The roles a pane of the app shows (`viewer` without the dropped ones) as one window or one tab stack, `None` when none is left.
    pub fn tabs(viewer: bool, roles: &[&'static str]) -> Option<Pane> {
        let kept: Vec<&'static str> = roles.iter().copied().filter(|role| !(viewer && viewer_drops(role))).collect();
        match kept.as_slice() {
            [] => None,
            [one] => Some(pane_window(one)),
            many => Some(pane_tabs(many)),
        }
    }

    /// 📱️ One tab bar of the roles the app shows with `active` open, the phone layout.
    pub fn mobile(viewer: bool, roles: &[&'static str], active: &'static str) -> Pane {
        let kept: Vec<&'static str> = roles.iter().copied().filter(|role| !(viewer && viewer_drops(role))).collect();
        pane_tabs_active(&kept, active)
    }

    /// 🪟️ The window `role` as a pane unless the viewer drops it.
    pub fn one(viewer: bool, role: &'static str) -> Option<Pane> {
        (!(viewer && viewer_drops(role))).then(|| pane_window(role))
    }

    /// ↕️ The panes in equal shares as one column, the single pane itself, `None` when there is none.
    pub fn stacked(parts: Vec<Pane>) -> Option<Pane> {
        match parts.len() {
            0 => None,
            1 => parts.into_iter().next(),
            _ => Some(pane_column(parts.into_iter().map(|part| (1.0, part)).collect())),
        }
    }

    /// ↔️ The present panes with their shares as a row (`row`) or a column, the single pane itself when only one is left.
    pub fn joined(row: bool, parts: Vec<(f64, Option<Pane>)>) -> Pane {
        let mut kept: Vec<(f64, Pane)> = parts.into_iter().filter_map(|(share, pane)| pane.map(|pane| (share, pane))).collect();
        if kept.len() == 1 {
            return kept.remove(0).1;
        }
        if row { pane_row(kept) } else { pane_column(kept) }
    }

    /// 🔎️ Every window kind id a layout tree references, in tree order.
    pub fn window_kinds(node: &WindowLayoutNode) -> Vec<String> {
        match node {
            WindowLayoutNode::Window { window_kind_id, .. } => vec![window_kind_id.clone()],
            WindowLayoutNode::Split { children, .. } | WindowLayoutNode::Stack { children, .. } => children.iter().flat_map(window_kinds).collect(),
        }
    }

    /// 🪟️ A signature window: its role, its English and German title and its icon.
    pub type SignatureWindow<'a> = (&'a str, (&'a str, &'a str), &'a str);

    /// 🧱️ The window kinds of signature windows, bound to the interaction domain of the norm and to the body key of the editor or the viewer.
    pub fn window_definitions(variant: &str, viewer: bool, windows: &[SignatureWindow<'_>]) -> Vec<WindowKindDefinition> {
        windows.iter().map(|(role, (en, de), icon)| crate::handcrafted_panels::work_window_definition(variant, role, LocalizedLabel::native(*en, *de), &body_key(variant, viewer, role), icon)).collect()
    }

    /// 🧭️ A mode whose signature window sits left, the optional middle roles stacked beside it and the aside roles over the checks on the right; the tablet puts the signature window beside every other window as tabs, the phone shows all as one tab bar.
    pub fn docked(viewer: bool, id: &'static str, en: &'static str, de: &'static str, icon: &'static str, signature: &'static str, middle: &[&'static str], aside: &[&'static str]) -> WorkspaceMode {
        let right = stacked(tabs(viewer, aside).into_iter().chain([pane_window("checks")]).collect()).unwrap_or_else(|| pane_window("checks"));
        let center = stacked(middle.iter().map(|role| pane_window(role)).collect());
        let mut desktop = vec![(2.2, pane_window(signature))];
        desktop.extend(center.map(|pane| (1.5, pane)));
        desktop.push((1.3, right));
        let rest: Vec<&'static str> = middle.iter().chain(aside).copied().chain(["checks"]).collect();
        let all: Vec<&'static str> = std::iter::once(signature).chain(rest.iter().copied()).collect();
        WorkspaceMode {
            id,
            en,
            de,
            icon,
            signature: vec![signature],
            desktop: pane_row(desktop),
            tablet: pane_row(vec![(1.1, pane_window(signature)), (0.9, tabs(viewer, &rest).unwrap_or_else(|| pane_window("checks")))]),
            mobile: tabs(viewer, &all).unwrap_or_else(|| pane_window(signature)),
        }
    }

    /// 🏷️ The JSON token of an enum value, the string a `setField` writes.
    pub fn token<T: ToValue>(value: &T) -> String {
        match value.to_value() {
            DslValue::String(text) => text,
            _ => String::new(),
        }
    }

    /// 📐️ The document paths `collection[id=entity].field` of the fields of one entity.
    pub fn paths(entity: &str, collection: &str, fields: &[&str]) -> Vec<String> {
        fields.iter().map(|field| format!("{collection}[id={entity}].{field}")).collect()
    }

    /// 🌲️ One titled group of tree rows.
    pub fn group_row(id: String, title: String, open: bool, rows: Vec<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
        semio_plugin::tree_group(id, norm_ui_label(title)?, open, semio_plugin::ui_node_list(rows.into_iter().map(Ok))?)
    }

    /// ➕ A row that inserts a default item at `index` of the list at `path` with `insertItem`; `None` while the window only reads (`controller` is `None`).
    pub fn add_row(controller: Option<&'static str>, locale: Locale, base: &str, path: &str, index: usize, en: &str, de: &str) -> UiAssemblyResult<Option<BuiltNode>> {
        let Some(controller) = controller else { return Ok(None) };
        let args = action_args_map(vec![("path", ui_value_text(path)?), ("index", UiValue::Number(index as f64))])?;
        tree_item_with_action(format!("{base}.insert.{path}.{index}"), norm_ui_label(format!("＋ {}", chrome(en, de, locale)))?, None, norm_action(controller, "insertItem", Some(args))?).map(Some)
    }
}
//#endregion 🔖️Blocks

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
