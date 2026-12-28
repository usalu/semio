//! 🪝️ `shell-window-actions` staging of `window-actions-and-commands`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;
use semio_ui_declaration::layout::{WindowEngagement, WindowEngagementPossible};

include!("peer-tools.rs");

fn search_tool_ids(session: &ActiveSession, mode: &str) -> std::collections::BTreeSet<String> {
    let app = &session.app;
    let mut ids: std::collections::BTreeSet<_> = semio_framework::resolve_mode_tools(app, mode).into_iter().map(|tool| tool.id.clone()).collect();
    let commands = app.commands.iter().chain(app.modes.iter().filter(|entry| entry.id == mode).flat_map(|entry| entry.commands.iter()));
    let definitions = app.actions.iter().map(|entry| (&entry.id, &entry.args)).chain(commands.map(|entry| (&entry.id, &entry.args)));
    for (_, args) in definitions.filter(|(id, _)| id.as_str() == "startTool") {
        for arg in args.iter().filter(|arg| arg.id == "tool") {
            match arg.control() {
                semio_framework::ActionArgControl::Select { options } | semio_framework::ActionArgControl::Segmented { options } => {
                    ids.extend(options.into_iter().map(|option| option.value));
                }
                _ => {}
            }
        }
    }
    ids
}

impl<'ctx> WindowActionsCtx<'ctx> {
    /// 🔎️ One ordered list for rendering, completion, pointer selection and keyboard activation.
    pub fn window_search_options(&self, window: &str) -> (bool, Option<Vec<WindowEngagementPossible>>) {
        let Some((owner, kind)) = self.dock.mounted_window(self.docs, self.plugins, window) else { return (false, None) };
        let catalogue = owner.app.scopes.window_catalogue;
        let Some(own) = self.windows.window_engagements.get(window) else { return (catalogue, None) };
        if own.session_active == Some(true) || own.input.is_none() { return (catalogue, None); }
        let commands = self.docs.idle_window_search_commands(window, own, self.chrome, self.plugins, self.prefs);
        if catalogue { return (true, commands); }
        let mut rows = own.possible_engagements.clone().unwrap_or_default();
        rows.extend(commands.into_iter().flatten());
        let mode = owner.view_state.active_mode_id.as_deref().unwrap_or(&owner.app.default_mode_id);
        let source = |target: &str, id: &str, verb: &str| ActionDescriptor {
            controller_id: "framework".into(), action: verb.into(),
            args: semio_renderer_wgpu_host_base::action_args_json!({
                "window": window, "target": target, "id": id, "plugin": owner.plugin_id,
                "app": owner.app.id, "instance": owner.instance_id, "mode": mode
            }),
        };
        let gated = !self.windows.actions_enabled_for_window(&owner.app, window);
        for action in semio_framework::resolve_window_actions(&owner.app, kind) {
            if !action.in_palette || utility_gates_window_action(gated, &action.id) || action.staging.as_ref().is_some_and(|staging| staging.requires_fixed_revision()) { continue; }
            let mut label = action.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale()).to_string();
            if action_requires_staged_form(action) { label.push('…'); }
            rows.push(WindowEngagementPossible {
                id: format!("window-action.{}", action.id), label, detail: None, shortcut: None,
                action: Some(source(window, &action.id, "selectSearchAction")),
            });
        }
        let ids = search_tool_ids(owner, mode);
        if !ids.is_empty() {
            let instances = self.dock.dock.window_instances();
            let peers = instances.iter().filter_map(|(id, _)| {
                if id == window { return None; }
                let (peer, _) = self.dock.mounted_window(self.docs, self.plugins, id)?;
                if peer.plugin_id != owner.plugin_id || peer.instance_id != owner.instance_id || peer.app.id != owner.app.id { return None; }
                Some((id.as_str(), self.windows.window_engagements.get(id)?))
            });
            let declared = ids.iter().map(String::as_str).collect();
            let offers = window_peer_tools(own, &declared, peers);
            let titles = (!offers.is_empty() && self.docs.session.as_ref().is_some_and(|session| std::ptr::eq(session, owner)))
                .then(|| self.dock.dock_chrome_maps(self.prefs, self.docs, self.windows).0);
            for (target, row) in offers {
                let title = titles.as_ref().and_then(|labels| labels.get(target)).map(String::as_str).unwrap_or(target);
                rows.push(WindowEngagementPossible {
                    id: format!("tool.{}", row.id), label: format!("{} ({title})", row.label), detail: row.detail.clone(), shortcut: None,
                    action: Some(source(target, &row.id, "selectSearchTool")),
                });
            }
        }
        (false, Some(rows))
    }
}

//#region ActionPanelAndUtilities
//#region 🎬️WindowActionsAndSearchPanes

/// 📐️ React's `PANE_DEFAULT_SIZE` (`🖱️ui/🎯️targets/⚛️react/🟦️.tsx:9912`) — every `Pane` that
/// declares no `size` opens 300 logical px wide, which both these bodies do.
pub fn window_pane_body_width_px() -> f32 {
    semio_renderer_wgpu_shell_chrome_state::chrome_parity_constants().sizes.window_pane_default_px
}

/// 🚦️ React's `FRAMEWORK_RESERVED_ACTION_IDS` (`🛠️ShellHelpers/🟦️.tsx:308`) — the framework's OWN
/// verbs, which an armed utility never gates: their chords keep firing while a brush owns the
/// pointer, so a pane row that refused them at the same moment would contradict its own keybinding.
pub const FRAMEWORK_RESERVED_ACTION_IDS: [&str; 18] = [
    "undo",
    "redo",
    "commitCheckpoint",
    "createAlternative",
    "switchAlternative",
    "checkoutCheckpoint",
    "copy",
    "cut",
    "paste",
    "revertToCommand",
    "setHistoryCommandFilter",
    "noteShellCommand",
    "recordTutorial",
    "startIntroduction",
    "startTutorial",
    "setActiveUtility",
    "setActiveTool",
    semio_framework::HOST_EVENT_ACTION_ID,
];

/// 🚦️ Applies the same utility gate to action rows and staged execution.
pub fn utility_gates_window_action(gated: bool, action_id: &str) -> bool {
    gated && !FRAMEWORK_RESERVED_ACTION_IDS.contains(&action_id)
}

/// 🗂️ React's `actionCategoryId` (`🛠️ShellHelpers/🟦️.tsx`): the declared category, else `history` for
/// a history verb, else `actions`.
fn action_category_id(action: &semio_framework::ActionDefinition) -> String {
    action.category.clone().unwrap_or_else(|| if action.kind == semio_framework::ActionKind::History { "history".to_string() } else { "actions".to_string() })
}

/// 🗂️ React's `actionCategoryLabel`: the shared `ui.ribbon.parent.*` chrome vocabulary for a known
/// taxonomy id, else the raw id. (React consults the app's `group` label overlay first; this renderer
/// carries no overlay, the same scoping every other shell-owned label here takes.)
fn action_category_label(category: &str, is_de: bool) -> String {
    semio_ui_declaration::layout::ribbon_parent_label(category, is_de).unwrap_or(category).to_string()
}

/// 🧰️ React's `actionRequiresStagedForm`: an action carrying a user-facing argument stages a form
/// instead of firing (P1–P4); an action whose every argument is hidden fires bare.
fn action_requires_staged_form(action: &semio_framework::ActionDefinition) -> bool {
    semio_framework::args_require_staged_form(&action.args)
}

/// 🆔️ React's `ButtonGroup id={UI_ENGAGEMENT.actions}` — the one id the engagement's quick-action
/// row carries (`🖥️ui/🎯️targets/⚛️react/🟦️.tsx:10198`/`:11032`).
const ENGAGEMENT_OPTIONS_CONTROL_ID: &str = "ui.engagement.actions";

/// 🏷️ React's `engagementControlLabel` — a numeric control with a unit reads `Label (unit)`; a
/// ring, toggle group or select never appends one (`🖥️ui/🎯️targets/⚛️react/🟦️.tsx:10638`).
fn engagement_control_label(control: &semio_ui_declaration::layout::WindowEngagementControl) -> Option<String> {
    use semio_ui_declaration::layout::WindowEngagementControl as Control;
    let (label, unit) = match control {
        Control::Slider { label, unit, .. } | Control::Stepper { label, unit, .. } => (label.as_ref()?, unit.as_deref()),
        Control::Ring { label, .. } | Control::ToggleGroup { label, .. } | Control::Select { label, .. } => (label.as_ref()?, None),
    };
    Some(match unit.filter(|unit| !unit.is_empty()) {
        Some(unit) => format!("{label} ({unit})"),
        None => label.clone(),
    })
}

/// 🔎️ From how many rows on a catalogue offers its search field, React's `TREE_SEARCH_MIN_ROWS`.
const CATALOGUE_SEARCH_MIN_ROWS: usize = 12;

/// 🗂️ One published catalogue as the Actions pane shows it: the search field once there are many rows, then a section per
/// category with the rows the query keeps. The running row is selected; a row that cannot be used says why, else shows its
/// chord. React's `buildWindowCatalogueTree`.
pub fn window_catalogue_rows(window_id: &str, categories: &[semio_ui_declaration::layout::WindowMeasure], (running, unusable, reason): (Option<&str>, &[String], Option<&str>), query: &str, is_de: bool) -> Vec<UiNode> {
    use semio_ui_declaration::layout::{WindowMeasure, CATALOGUE_MEASURE_ID};
    let needle = query.trim().to_lowercase();
    let running = running.map(|tool| format!("{CATALOGUE_MEASURE_ID}.{tool}"));
    let mut total = 0;
    let sections: Vec<UiTreeSectionNode> = categories
        .iter()
        .filter_map(|category| {
            let WindowMeasure::Group { id, label, children, .. } = category else { return None };
            total += children.len();
            let items: Vec<UiTreeItemNode> = children
                .iter()
                .filter_map(|row| {
                    let WindowMeasure::Toggle { id, icon_id, label, pressed, text, on_change } = row else { return None };
                    let label = label.clone().unwrap_or_default();
                    if !needle.is_empty() && !label.to_lowercase().contains(&needle) && !id.to_lowercase().contains(&needle) {
                        return None;
                    }
                    let disabled = unusable.contains(id);
                    let selected = *pressed || running.as_deref() == Some(id.as_str());
                    Some(UiTreeItemNode {
                        id: id.clone(),
                        label: Label::data(label),
                        description: reason.filter(|_| disabled).map(str::to_string).or_else(|| text.as_deref().map(format_keybinding_shortcut)),
                        icon_id: Some(icon_id.clone()),
                        presence: UiPresence { state: if disabled { semio_ui_declaration::ui::UiState::Disabled } else { semio_ui_declaration::ui::UiState::Normal }, selected, ..UiPresence::default() },
                        action: (!disabled).then(|| on_change.clone()),
                        ..UiTreeItemNode::base(String::new(), Label::data(String::new()))
                    })
                })
                .collect();
            (!items.is_empty()).then(|| UiTreeSectionNode { header_toolbar: None, id: id.clone(), label: Some(Label::data(label.clone())), default_open: Some(true), presence: UiPresence::default(), items, window: None })
        })
        .collect();
    let mut nodes = Vec::new();
    if total > CATALOGUE_SEARCH_MIN_ROWS {
        let search = ActionDescriptor { controller_id: "framework".into(), action: "setCatalogueQuery".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "window": window_id.to_string() }) };
        nodes.push(UiNode::Input(UiInputNode {
            id: format!("{window_id}/catalogue.search"),
            input_kind: "text".into(),
            value: query.to_string(),
            placeholder: Some(Label::data(if is_de { "Suchen" } else { "Search" }.to_string())),
            accessibility_label: Some(Label::data(if is_de { "Werkzeuge und Befehle suchen" } else { "Search tools and commands" }.to_string())),
            commit: None,
            min: None,
            max: None,
            step: None,
            accept: None,
            precision: None,
            snaps: Vec::new(),
            on_change: search,
            on_submit: None,
            on_abort: None,
            on_repeat_last: None,
            presence: UiPresence::default(),
            menu: None,
            ..Default::default()
        }));
    }
    nodes.push(UiNode::Tree(UiTreeNode { presentation: Default::default(), sections, presence: UiPresence::default(), drop_action: None, menu: None, interaction_domain: None }));
    nodes
}

/// 🎛️ ONE engagement control as React's `EngagementControlView` renders it
/// (`🖥️ui/🎯️targets/⚛️react/🟦️.tsx:10648`-`:10751`): an optional label row, then the control under
/// React's OWN id — `control.id` when the guest names one, else the `engagement-control.<kind>`
/// fallback React writes for each kind. Empty-option rings, toggle groups and selects render NOTHING,
/// which is React's `if (!control.options.length) return null`.
///
/// ⚖️ A toggle group is React's `ButtonGroup`, whose items carry the OPTION's own id and dispatch
/// `onSelect(option.id)`; this renderer's `Toggle` is the row that can also read PRESSED, which is
/// what React paints the selected option with (`interactiveActiveFillClass`).
///
/// 💍️ `RingProps` carries ONE orb per record (`🧬️contract/🧩️component/🦀️.rs`), where React's `<Ring/>`
/// takes the whole orb list on one element — so the ring projects as a container under React's ring
/// id holding one orb node per option, each carrying the orb id React exposes as `data-orb-id` and
/// each dispatching the same `onOrbSelect` verb with its own `id`.
pub fn engagement_control_rows(control: &semio_ui_declaration::layout::WindowEngagementControl, is_de: bool) -> Vec<UiNode> {
    use semio_ui_declaration::layout::WindowEngagementControl as Control;
    let inert = || ActionDescriptor { controller_id: "framework".into(), action: String::new(), args: None };
    let with_id = |action: &Option<ActionDescriptor>, option_id: &str| -> Option<ActionDescriptor> {
        action.clone().map(|mut action| {
            let mut entries = match action.args.take() {
                Some(semio_framework_value::DslValue::Object(entries)) => entries,
                _ => Vec::new(),
            };
            entries.retain(|(key, _)| key != "id");
            entries.push(("id".to_string(), semio_framework_value::DslValue::String(option_id.to_string())));
            action.args = Some(semio_framework_value::DslValue::Object(entries));
            action
        })
    };
    let state = |disabled: bool| if disabled { semio_ui_declaration::ui::UiState::Disabled } else { semio_ui_declaration::ui::UiState::Normal };
    let mut body = match control {
        semio_ui_declaration::layout::WindowEngagementControl::CatalogueState { .. } => Vec::new(),
        Control::Slider { id, value, min, max, step, unit, disabled, on_change, .. } => vec![UiNode::Slider(UiSliderNode {
            id: id.clone().unwrap_or_else(|| "engagement-control.slider".to_string()),
            value: *value,
            min: *min,
            max: *max,
            step: step.unwrap_or(1.0),
            unit: unit.clone(),
            snaps: Vec::new(),
            on_change: on_change.clone().unwrap_or_else(inert),
            presence: UiPresence { state: state(disabled.unwrap_or(false)), ..UiPresence::default() },
            menu: None,
            ..Default::default()
        })],
        Control::Stepper { id, value, step, disabled, on_change, .. } => vec![UiNode::NumberStepper(UiNumberStepperNode {
            id: id.clone().unwrap_or_else(|| "engagement-control.stepper".to_string()),
            value: *value,
            step: step.unwrap_or(1.0),
            uniform: false,
            min: None,
            max: None,
            precision: None,
            on_absolute: on_change.clone().unwrap_or_else(inert),
            on_delta: on_change.clone().unwrap_or_else(inert),
            presence: UiPresence { state: state(disabled.unwrap_or(false)), ..UiPresence::default() },
            menu: None,
            ..Default::default()
        })],
        Control::ToggleGroup { id, value, options, disabled, on_select, .. } => {
            if options.is_empty() {
                Vec::new()
            } else {
                vec![UiNode::Stack(UiStackNode {
                    direction: "horizontal".into(),
                    gap: None,
                    padding: None,
                    id: id.clone(),
                    children: options
                        .iter()
                        .map(|option| {
                            UiNode::Toggle(UiToggleNode {
                                appearance: ui_contract::ToggleAppearance::Button,
                                id: option.id.clone(),
                                icon_id: IconName::CircleDot,
                                text: Some(Label::data(option.label.clone())),
                                on_change: with_id(on_select, &option.id).unwrap_or_else(inert),
                                presence: UiPresence { selected: value.as_deref() == Some(option.id.as_str()), state: state(option.disabled.unwrap_or(false) || disabled.unwrap_or(false)), ..UiPresence::default() },
                                menu: None,
                            })
                        })
                        .collect(),
                    presence: UiPresence::default(),
                    activate: None,
                    drop_action: None,
                    drop_overlay: None,
                    menu: None,
                })]
            }
        }
        Control::Select { id, value, placeholder, items, disabled, on_change, .. } => {
            if items.is_empty() {
                Vec::new()
            } else {
                vec![UiNode::Select(UiSelectNode { appearance: Default::default(),
                    presence: UiPresence { state: state(disabled.unwrap_or(false)), ..UiPresence::default() },
                    id: id.clone().unwrap_or_else(|| "engagement-control.select".to_string()),
                    value: value.clone().unwrap_or_default(),
                    items: items.iter().map(|item| UiSelectItem { value: item.value.clone(), label: Label::data(item.label.clone()) }).collect(),
                    placeholder: Some(Label::data(placeholder.clone().unwrap_or_else(|| shell_chrome_string("common.select", is_de).to_string()))),
                    on_change: on_change.clone().unwrap_or_else(inert),
                    menu: None,
                })]
            }
        }
        Control::Ring { id, value, options, disabled, on_select, .. } => {
            if options.is_empty() {
                Vec::new()
            } else {
                let count = options.len() as f64;
                vec![UiNode::Stack(UiStackNode {
                    direction: "horizontal".into(),
                    gap: None,
                    padding: None,
                    id: Some(id.clone().unwrap_or_else(|| "engagement-control.ring".to_string())),
                    children: options
                        .iter()
                        .enumerate()
                        .map(|(index, option)| {
                            UiNode::Ring(UiRingNode {
                                id: option.id.clone(),
                                orb_id: option.id.clone(),
                                t: if options.len() > 1 { index as f64 / count } else { 0.0 },
                                on_change: with_id(on_select, &option.id).unwrap_or_else(inert),
                                presence: UiPresence { selected: value.as_deref() == Some(option.id.as_str()), state: state(option.disabled.unwrap_or(false) || disabled.unwrap_or(false)), ..UiPresence::default() },
                                menu: None,
                            })
                        })
                        .collect(),
                    presence: UiPresence::default(),
                    activate: None,
                    drop_action: None,
                    drop_overlay: None,
                    menu: None,
                })]
            }
        }
    };
    if body.is_empty() {
        return Vec::new();
    }
    let Some(label) = engagement_control_label(control) else { return body };
    let field_id = match control {
        Control::Slider { id, .. } => id.as_deref().unwrap_or("engagement-control.slider"),
        Control::Stepper { id, .. } => id.as_deref().unwrap_or("engagement-control.stepper"),
        Control::ToggleGroup { id, .. } => id.as_deref().unwrap_or("engagement-control.toggle-group"),
        Control::Select { id, .. } => id.as_deref().unwrap_or("engagement-control.select"),
        Control::Ring { id, .. } => id.as_deref().unwrap_or("engagement-control.ring"),
    };
    vec![UiNode::Field(UiFieldNode { id: format!("{field_id}.field"), label: Label::data(label), description: None, required: None, error: None, child: Box::new(body.remove(0)), presence: UiPresence::default(), menu: None })]
}

/// 📝️ One staged ACTION argument's row — [`staged_arg_row`] with React's own row id (`action.<actionId>.arg.<argId>`)
/// dispatching `stageActionArg`, so the value buffers in [`ShellState::staged_action_args`] and NOTHING fires until
/// Execute (P2).
///
/// 🌳️ React's form row IS a `TreeDataItem` whose `control` is the editor: the ROW carries
/// `action.<actionId>.arg.<argId>` and the editor inside it carries the bare `def.id`
/// (`renderStagedArgControl`'s `fieldId = field?.id ?? def.id`, `🛠️ShellHelpers/🟦️.tsx:3869`), which
/// is also why the two never collide on one published surface key.
pub fn staged_action_arg_row(window_id: &str, action_id: &str, arg: &semio_framework::ActionArgDef, value: Option<&Value>, selection: &HashMap<String, semio_framework::DomainSelection>, terminology: Terminology, locale: Locale) -> UiTreeItemNode {
    let stage = ActionDescriptor { controller_id: "framework".into(), action: "stageActionArg".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "window": window_id.to_string(), "action": action_id.to_string(), "arg": arg.id.clone() }) };
    staged_arg_row(format!("action.{action_id}.arg.{}", arg.id), &arg.id, arg, value, &stage, selection, terminology, locale)
}

impl<'ctx> WindowActionsCtx<'ctx> {
    /// 🎬️ ONE window's Actions pane body — React's top-left `Pane` content, in its own order:
    /// `<Engagement/>` (the status line and the quick-action options) then the `WindowActionPane`
    /// tree, one section per category, a row per panel-eligible action
    /// (`buildActionCategoryTree`, `🛠️ShellHelpers/🟦️.tsx:4060`).
    ///
    /// ⚖️ A zero-arg row fires the app's verb directly; an arg-carrying row (`label…`) toggles the
    /// expansion instead, and the expanded action's staged form follows as its own
    /// `action.category.<id>.form` section with Execute/Reset — React's list/form split verbatim.
    ///
    /// 🚦️ While an active utility declares `allows_actions_while_active: false` every row renders
    /// disabled, EXCEPT the framework's own reserved verbs, which stay live because their chords do
    /// (React's `FRAMEWORK_RESERVED_ACTION_IDS` gate, `🛠️ShellHelpers/🟦️.tsx:4085`).
    ///
    /// 🗣️ React's `<Engagement/>` body order, top to bottom: the session's own step heading, the
    /// primary `control`, the `controls` row, the remaining status lines, then the quick-action
    /// options (`🖱️ui/🎯️targets/⚛️react/🟦️.tsx:11004`-`:11045`). Only a LIVE session promotes the
    /// `engagement-step` row into the heading; outside one every status row is a secondary line.
    ///
    /// 🌳️ The staged form is a `TreeDataSection` on React's side, labelled with the expanded
    /// action's own name and collapsible from its own header (`buildActionCategoryTree`,
    /// `🛠️ShellHelpers/🟦️.tsx:4155`). It used to project as a `UiNode::Section`, and a `Section`
    /// CONTAINER registers no hit (`retained_hit_registration`), so React's
    /// `action.category.<id>.form` header had no pressable twin here at all
    /// (`📓️w13b-actions-search-pane-bodies.md` §6 gap 5).
    ///
    /// ⚡️ React renders that section's own `actions` — Execute and Reset — in the form header's
    /// action row; a `TreeSection` carries no action row on this renderer, so the pair follows
    /// the form as its own band, keeping React's two ids and their order.
    pub fn build_window_actions_ui(&self, window_id: &str) -> Option<UiNode> {
        let session = self.docs.input_session(Some(window_id), &self.plugins)?;
        let is_de = self.prefs.locale_id == "de";
        let terminology = self.prefs.active_terminology();
        let locale = self.prefs.active_locale();
        let mut children: Vec<UiNode> = Vec::new();
        if let Some(engagement) = self.windows.window_engagements.get(window_id) {
            let session_active = engagement.session_active.unwrap_or(false);
            if session_active {
                if let Some(step) = engagement.status.iter().flatten().find(|row| row.id == "engagement-step") {
                    children.push(UiNode::Text(UiTextNode { presence: UiPresence::default(), value: Label::data(step.text.clone()), emphasize: Some(true), data_attributes: None, menu: None }));
                }
            }
            for control in engagement.control.iter().chain(engagement.controls.iter().flatten()) {
                children.extend(engagement_control_rows(control, is_de));
            }
            for status in engagement.status.iter().flatten().filter(|row| !(session_active && row.id == "engagement-step")) {
                children.push(UiNode::Text(UiTextNode { presence: UiPresence::default(), value: Label::data(status.text.clone()), emphasize: Some(false), data_attributes: None, menu: None }));
            }
            let options: Vec<UiNode> = engagement
                .options
                .iter()
                .flatten()
                .filter_map(|option| {
                    let action = option.action.clone()?;
                    Some(UiNode::Toggle(UiToggleNode {
                        appearance: ui_contract::ToggleAppearance::Button,
                        id: option.id.clone(),
                        icon_id: option.icon_id.clone().unwrap_or(IconName::CircleDot),
                        text: engagement_option_text(option).map(Label::data),
                        on_change: action,
                        presence: UiPresence {
                            selected: option.pressed.unwrap_or(false),
                            state: if option.disabled.unwrap_or(false) { semio_ui_declaration::ui::UiState::Disabled } else { semio_ui_declaration::ui::UiState::Normal },
                            ..UiPresence::default()
                        },
                        menu: None,
                    }))
                })
                .collect();
            if !options.is_empty() {
                children.push(UiNode::Stack(UiStackNode {
                    direction: "horizontal".into(),
                    gap: None,
                    padding: None,
                    id: Some(ENGAGEMENT_OPTIONS_CONTROL_ID.to_string()),
                    children: options,
                    presence: UiPresence::default(),
                    activate: None,
                    drop_action: None,
                    drop_overlay: None,
                    menu: None,
                }));
            }
        }
        if let Some(categories) = session.app.scopes.window_catalogue.then(|| self.windows.window_catalogues.get(window_id)).flatten() {
            let state = self.windows.window_engagements.get(window_id).into_iter().flat_map(|engagement| engagement.controls.iter().flatten()).find_map(|control| match control {
                semio_ui_declaration::layout::WindowEngagementControl::CatalogueState { running, disabled, reason, .. } => Some((running.as_deref(), disabled.as_slice(), reason.as_deref())),
                _ => None,
            });
            let query = self.windows.window_catalogue_queries.get(window_id).map(String::as_str).unwrap_or_default();
            children.extend(window_catalogue_rows(window_id, categories, state.unwrap_or_default(), query, is_de));
            return Some(UiNode::Stack(UiStackNode { direction: "column".into(), gap: None, padding: None, id: Some("window-action-pane".into()), children, presence: UiPresence::default(), activate: None, drop_action: None, drop_overlay: None, menu: None }));
        }
        let kind = self.dock.window_kind_of(session, window_id)?;
        let actions: Vec<semio_framework::ActionDefinition> = semio_framework::resolve_window_actions(&session.app, kind).into_iter().filter(|action| action.in_palette).cloned().collect();
        if actions.is_empty() && children.is_empty() {
            return None;
        }
        let gated = !self.windows.actions_enabled_for_window(&session.app, window_id);
        let expanded = self.windows.action_panel_expanded.get(window_id).cloned().filter(|id| actions.iter().any(|action| &action.id == id && action_requires_staged_form(action)));
        let mut categories: Vec<String> = Vec::new();
        for action in &actions {
            let category = action_category_id(action);
            if !categories.contains(&category) {
                categories.push(category);
            }
        }
        let mut sections: Vec<UiTreeSectionNode> = Vec::new();
        for category in &categories {
            let items: Vec<UiTreeItemNode> = actions
                .iter()
                .filter(|action| &action_category_id(action) == category)
                .map(|action| {
                    let label = action.label.resolve(terminology, locale).to_string();
                    let staged = action_requires_staged_form(action);
                    let disabled = utility_gates_window_action(gated, &action.id) || action.staging.as_ref().is_some_and(|staging| staging.requires_fixed_revision());
                    let open = expanded.as_deref() == Some(action.id.as_str());
                    let dispatch = if staged {
                        ActionDescriptor { controller_id: "framework".into(), action: "setActionExpanded".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "window": window_id.to_string(), "action": action.id.clone() }) }
                    } else {
                        ActionDescriptor { controller_id: session.app.controller_id.clone(), action: action.id.clone(), args: None }
                    };
                    UiTreeItemNode {
                        id: format!("action.{}", action.id),
                        label: Label::data(if staged { format!("{label}…") } else { label }),
                        icon_id: Some(action.icon_id.clone()),
                        thumbnail: None,
                        presence: UiPresence { state: if disabled { semio_ui_declaration::ui::UiState::Disabled } else { semio_ui_declaration::ui::UiState::Normal }, ..UiPresence::default() },
                        default_open: Some(open),
                        action: (!disabled).then_some(dispatch),
                        ..UiTreeItemNode::base(String::new(), Label::data(String::new()))
                    }
                })
                .collect();
            sections.push(UiTreeSectionNode {
                header_toolbar: None,
                id: format!("action.category.{category}"),
                label: Some(Label::data(action_category_label(category, is_de))),
                default_open: Some(true),
                presence: UiPresence::default(),
                items,
                window: None,
            });
        }
        if !sections.is_empty() {
            children.push(UiNode::Tree(UiTreeNode { presentation: Default::default(), sections, presence: UiPresence::default(), drop_action: None, menu: None, interaction_domain: None }));
        }
        if let Some(action) = expanded.as_deref().and_then(|id| actions.iter().find(|action| action.id == id)) {
            let disabled = utility_gates_window_action(gated, &action.id) || action.staging.as_ref().is_some_and(|staging| staging.requires_fixed_revision());
            let staged = self.commands.staged_map_for(window_id, &action.id);
            let mut items: Vec<UiTreeItemNode> = Vec::new();
            for arg in &action.args {
                if matches!(arg.presentation, Some(semio_framework::ArgPresentation::Hidden)) {
                    continue;
                }
                let value = self.commands.effective_arg_value(window_id, &action.id, arg);
                items.push(staged_action_arg_row(window_id, &action.id, arg, value.as_ref(), &self.input.interaction_selection, terminology, locale));
            }
            let category = action_category_id(action);
            children.push(UiNode::Tree(UiTreeNode {
                presentation: Default::default(),
                sections: vec![UiTreeSectionNode {
                    header_toolbar: None,
                    id: format!("action.category.{category}.form"),
                    label: Some(Label::data(action.label.resolve(terminology, locale).to_string())),
                    default_open: Some(true),
                    presence: UiPresence::default(),
                    items,
                    window: None,
                }],
                presence: UiPresence::default(),
                drop_action: None,
                menu: None,
                interaction_domain: None,
            }));
            let missing = resolved_execute_args(&action.args, &staged).is_none();
            let mut rows: Vec<UiNode> = Vec::new();
            rows.push(UiNode::Button(UiButtonNode {
                id: Some(semio_framework::child_element_id(WINDOW_PANE_CHIP_PARENT, &[window_id, "action", action.id.as_str(), "execute"])),
                icon_id: IconName::Check,
                label: Label::data(shell_chrome_string("common.execute", is_de)),
                action: ActionDescriptor { controller_id: "framework".into(), action: "executeStagedAction".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "window": window_id.to_string(), "action": action.id.clone() }) },
                style: None,
                presence: UiPresence { state: if disabled || missing { semio_ui_declaration::ui::UiState::Disabled } else { semio_ui_declaration::ui::UiState::Normal }, ..UiPresence::default() },
                menu: None,
            }));
            rows.push(UiNode::Button(UiButtonNode {
                id: Some(semio_framework::child_element_id(WINDOW_PANE_CHIP_PARENT, &[window_id, "action", action.id.as_str(), "reset"])),
                icon_id: IconName::Undo,
                label: Label::data(shell_chrome_string("common.reset", is_de)),
                action: ActionDescriptor { controller_id: "framework".into(), action: "resetActionArgs".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "window": window_id.to_string(), "action": action.id.clone() }) },
                style: None,
                presence: UiPresence { state: if disabled { semio_ui_declaration::ui::UiState::Disabled } else { semio_ui_declaration::ui::UiState::Normal }, ..UiPresence::default() },
                menu: None,
            }));
            children.extend(rows);
        }
        Some(UiNode::Stack(UiStackNode { direction: "column".into(), gap: None, padding: None, id: Some("window-action-pane".into()), children, presence: UiPresence::default(), activate: None, drop_action: None, drop_overlay: None, menu: None }))
    }

    /// 🎬️ Republishes every live window instance's Actions and Search pane documents, beside the
    /// Measures overlay's own pass and through the same revision-keyed ingress, so an unchanged body
    /// pays nothing. A window whose body fails to project keeps no document and reports a surface
    /// fault rather than blanking the refresh.
    pub fn refresh_window_action_panes(&mut self, windows: &[String], faults: &mut Vec<(String, String, semio_renderer_wgpu_program_bridge::ProgramFault)>) -> Result<(), String> {
        let stale: Vec<String> = self.docs.window_actions_documents.keys().chain(self.docs.window_search_documents.keys()).filter(|window_id| !windows.contains(window_id)).cloned().collect();
        for window_id in stale.into_iter().chain(windows.iter().cloned()) {
            let previous = self.docs.window_actions_documents.remove(&window_id);
            self.docs.retire_one_surface_document(previous)?;
            let previous = self.docs.window_search_documents.remove(&window_id);
            self.docs.retire_one_surface_document(previous)?;
            if !windows.contains(&window_id) {
                continue;
            }
            let surface = window_actions_surface_id(&window_id);
            match self.build_window_actions_ui(&window_id).map(|node| panel_ui_scroll_records(&surface, &node)).transpose() {
                Ok(Some(records)) => match self.windows.publish_surface_records(&surface, records) {
                    Ok(document) => {
                        self.docs.window_actions_documents.insert(window_id.clone(), document);
                    }
                    Err(error) => faults.push((surface.clone(), semio_framework::UiRefreshSection::Engagements.body_key().to_string(), error.into())),
                },
                Ok(None) => {}
                Err(error) => faults.push((surface.clone(), semio_framework::UiRefreshSection::Engagements.body_key().to_string(), error.into())),
            }
            let surface = window_search_surface_id(&window_id);
            let (catalogue, choices) = self.window_search_options(&window_id);
            match self.commands.build_window_search_ui(&window_id, &self.prefs, &self.windows, catalogue, choices.as_deref()).map(|node| panel_ui_scroll_records(&surface, &node)).transpose() {
                Ok(Some(records)) => match self.windows.publish_surface_records(&surface, records) {
                    Ok(document) => {
                        self.docs.window_search_documents.insert(window_id.clone(), document);
                    }
                    Err(error) => faults.push((surface.clone(), WINDOW_SEARCH_BODY_KEY.to_string(), error.into())),
                },
                Ok(None) => {}
                Err(error) => faults.push((surface.clone(), WINDOW_SEARCH_BODY_KEY.to_string(), error.into())),
            }
        }
        Ok(())
    }

    /// 🎭️ Republishes the Actions and Search pane documents after the shell's OWN pane state moved — the expanded action, a
    /// staged argument, a reset, the possibles chevron — with no guest round trip and no refresh pass. Those presses used
    /// to change the state and nothing else: a refresh pass republishes the panes, but nothing owed one, so an
    /// arg-carrying row ("Move…") toggled its expansion and its staged form — the argument fields, Execute, Reset — never
    /// reached the canvas or the mirror (ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING, live fault F17). The ingress is
    /// revision-keyed, so an unchanged body costs nothing.
    pub fn republish_window_action_panes(&mut self) -> Result<(), String> {
        let windows: Vec<String> = self.dock.dock.window_instances().into_iter().map(|(window_id, _)| window_id).collect();
        let mut faults = Vec::new();
        self.refresh_window_action_panes(&windows, &mut faults)?;
        let visited: Vec<String> = windows.iter().flat_map(|window_id| [window_actions_surface_id(window_id), window_search_surface_id(window_id)]).collect();
        self.prefs.settle_surface_faults(faults, &visited, &mut self.chrome, &mut self.plugins);
        self.docs.drain_retained_document_arenas();
        Ok(())
    }

}

/// 🧭️ Parses `dock.tab.{path}.{window}.{action}` into `(path, window_id)`.
pub fn parse_dock_tab_action_id<'a>(control_id: &'a str, action: &str) -> Option<(Vec<usize>, &'a str)> {
    let rest = control_id.strip_prefix("dock.tab.")?;
    let rest = rest.strip_suffix(&format!(".{action}"))?;
    let (path_str_value, window_id) = rest.split_once('.')?;
    Some((parse_path(path_str_value), window_id))
}

/// 📐️ Actions start directly below the leading chip.
pub fn window_actions_rect(theme: &Theme, body: Rect, height: f32) -> Rect {
    PanelAnchor::TopLeft.pane_body_rect(body, theme, window_pane_body_width_px(), height)
}

/// 📏 Place a running tool above the bottom controls and leave room for an action row.
pub fn window_interaction_rect(theme: &Theme, body: Rect, height: f32) -> Rect {
    let row = theme.control_height;
    let limit = (body.h - 3.0 * row).max(row).min(body.h * 0.5);
    PanelAnchor::BottomMiddle.pane_body_rect(body, theme, window_pane_body_width_px(), height.min(limit))
}

/// 📐 Scroll Actions up to the tool field only where their columns intersect.
pub fn window_actions_above_interaction(theme: &Theme, body: Rect, height: f32, line: Rect) -> Rect {
    let mut actions = window_actions_rect(theme, body, height);
    if actions.x < line.x + line.w && line.x < actions.x + actions.w {
        actions.h = actions.h.min((line.y - actions.y).max(0.0));
    }
    actions
}

/// 🔎️ Search is centered beneath its own chip.
pub fn window_search_rect(theme: &Theme, body: Rect, height: f32) -> Rect {
    PanelAnchor::TopMiddle.pane_body_rect(body, theme, window_pane_body_width_px(), height)
}

//#endregion 🎬️WindowActionsAndSearchPanes
//#region ⌨️WindowScope
/// 🪟️ Whether an active-window change is a USER ACTIVATION the guest's command history must carry —
/// the guard behind React's `handleActiveWindowChange`, which notes `shell.windowActivate` only for a
/// changed, non-empty value. A change that crosses a session INSTANCE is a MOUNT, not an activation:
/// the successor's landing window is picked by the switch itself, so the witness is re-seeded in
/// silence and a role switch journals no activation (React's own `role-viewer` journals none either).
pub fn window_activation_is_user_v1(noted: Option<&(u32, String)>, instance_id: u32, active_window_id: &str) -> bool {
    !active_window_id.is_empty() && noted.is_some_and(|(noted_instance, noted_window)| *noted_instance == instance_id && noted_window != active_window_id)
}

//#endregion ⌨️WindowScope
impl<'ctx> WindowActionsCtx<'ctx> {

    /// 🪟️ Arms one `shell.windowActivate` history note for a REAL activation — the wgpu twin of
    /// React's `handleActiveWindowChange` (`🏛️ShellHost/🟦️.tsx`: `if (value) noteShellCommand(
    /// "shell.windowActivate", …)`), which every window activation in that shell crosses.
    ///
    /// 🩸️ Without it the wgpu shell's command history never carried an activation at all, so `mod+z`
    /// popped whatever OTHER command happened to sit on the guest's stack: React's own `chord-undo`
    /// journals `undo` AND the guest's replay of `shell.windowActivate` (origin `guest`, refused
    /// `undeclared-action`), which is a command this shell had never put there
    /// (ticket 26/09/17/WGPU-RENDERER-REACT-PARITY, packet W10b, `🗑️generated/parity-run-2/steps.json`).
    ///
    /// Armed rather than dispatched, because every activation site is a chrome-walk or pointer arm
    /// that must not own a guest round trip; `drain_deferred_actions` takes it on the same lane every
    /// other deferred action crosses, which is also the lane the chrome ledger taps.
    pub fn arm_window_activation_note(&mut self) {
        let Some(instance_id) = self.docs.session.as_ref().map(|session| session.instance_id) else {
            return;
        };
        let Some(active) = self.windows.active_window_id.clone().filter(|id| !id.is_empty()) else {
            return;
        };
        let owed = window_activation_is_user_v1(self.windows.noted_active_window.as_ref(), instance_id, &active);
        self.windows.noted_active_window = Some((instance_id, active.clone()));
        if !owed {
            return;
        }
        let Some(controller_id) = self.docs.shell_command_controller_id(&self.plugins) else {
            return;
        };
        let label = shell_chrome_string("command.activateWindow", self.prefs.locale_id == "de");
        self.settle.deferred_actions.push(note_shell_command_action(&controller_id, "shell.windowActivate", label, Some(serde_json::json!({ "windowId": active }))));
    }

    /// 🫥️ Takes a pending host window blur ([`note_host_window_blur`]): every World3d surface hears a `Blur` cancel (a live
    /// gumball that streamed or an open paint stroke aborts with zero trace), and `hostEvent{windowId, kind: blur}` is armed for
    /// the pane holding the activation, so its program ends an open gesture there. `true` when one was pending.
    pub fn arm_host_window_blur(&mut self) -> bool {
        if !std::mem::take(&mut *HOST_WINDOW_BLUR_PENDING.borrow_mut()) {
            return false;
        }
        for state in self.surfaces.world3d_states.values_mut() {
            if enqueue_world3d_events(&mut state.authority, [WorldInteractionIntent::cancel(infinite_world::world::WorldCancelReason::Blur)]).is_err() {
                debug_log("[TRACE] wgpu-shell world3d blur cancel refused: the intent queue is full");
            }
        }
        let active = self.windows.active_window_id.clone().filter(|id| !id.is_empty());
        if let (Some(active), Some(_), Some(controller_id)) = (active, self.docs.session.as_ref(), self.docs.shell_command_controller_id(&self.plugins)) {
            self.settle.deferred_actions.push(window_host_event_action(&controller_id, &active, semio_framework::HOST_EVENT_KIND_BLUR));
        }
        true
    }
}

//#endregion ActionPanelAndUtilities
