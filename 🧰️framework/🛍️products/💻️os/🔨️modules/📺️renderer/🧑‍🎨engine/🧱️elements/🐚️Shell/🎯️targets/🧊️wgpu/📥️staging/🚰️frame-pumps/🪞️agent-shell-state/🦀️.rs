//! 🪞️ Agent shell state: carries out every `ShellCommand` the connected agent sends on this shell's real chrome and projects that chrome back into the shell schema's `ShellState`. See [`super`].

use super::*;
use semio_os_shell::{Anchor, ByAnchor, DockSkeleton as SchemaDockSkeleton, DockTab, LayoutNode, ShellCommand, ShellState as SchemaShellState, SplitOrientation};
use semio_renderer_wgpu_shell_chrome_state::DockSkeleton;
use semio_renderer_wgpu_shell_prefs::dsl_value_as_json;
use semio_renderer_wgpu_shell_windows::{WindowIconOverride, WindowTitleOverride};
use semio_ui_declaration::layout::{Axis, WindowLayout, WindowLayoutNode};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

/// 🚫️ The fault for a fact only the shell's own host owns.
const HOST_OWNED: &str = "shell.host-owned";
/// 🔍️ The fault for an address the chrome does not hold.
const UNKNOWN_TARGET: &str = "shell.unknown-target";
/// 🚫️ The fault for a value this chrome cannot take.
const INVALID_VALUE: &str = "shell.invalid-value";

fn typed<T: DeserializeOwned>(value: Value) -> Result<T, String> {
    serde_json::from_value(value).map_err(|error| format!("shell.invalid-value: {error}"))
}

fn anchor_of(anchor: Anchor) -> PanelAnchor {
    PanelAnchor::ALL[Anchor::ALL.iter().position(|candidate| *candidate == anchor).expect("anchor is listed")]
}

fn by_anchor<T>(mut read: impl FnMut(PanelAnchor) -> T) -> ByAnchor<T> {
    let [top_left, top_middle, top_right, right_middle, bottom_right, bottom_middle, bottom_left, left_middle] = PanelAnchor::ALL.map(&mut read);
    ByAnchor { top_left, top_middle, top_right, right_middle, bottom_right, bottom_middle, bottom_left, left_middle }
}

fn schema_layout(node: &WindowLayoutNode) -> LayoutNode {
    match node {
        WindowLayoutNode::Window { window_kind_id, instance_id, .. } => LayoutNode::Leaf { window_id: instance_id.clone().unwrap_or_else(|| window_kind_id.clone()) },
        WindowLayoutNode::Stack { active_window_id, children, .. } => LayoutNode::Stack { active_window_id: active_window_id.clone(), children: children.iter().map(schema_layout).collect() },
        WindowLayoutNode::Split { axis, children, .. } => {
            let sizes: Vec<f64> = children
                .iter()
                .filter_map(|child| match child {
                    WindowLayoutNode::Stack { size, .. } | WindowLayoutNode::Split { size, .. } => *size,
                    WindowLayoutNode::Window { .. } => None,
                })
                .collect();
            LayoutNode::Split {
                orientation: if matches!(axis, Axis::Vertical) { SplitOrientation::Vertical } else { SplitOrientation::Horizontal },
                sizes: if sizes.len() == children.len() { sizes } else { Vec::new() },
                children: children.iter().map(schema_layout).collect(),
            }
        }
    }
}

fn window_layout(node: &LayoutNode, kind_of: &dyn Fn(&str) -> Option<String>) -> Option<WindowLayoutNode> {
    let leaf = |window_id: &str| {
        let window_kind_id = kind_of(window_id)?;
        let instance_id = (window_kind_id != window_id).then(|| window_id.to_string());
        Some(WindowLayoutNode::Window { window_kind_id, title: None, instance_id, template_id: None, corner: None })
    };
    match node {
        LayoutNode::Leaf { window_id } => leaf(window_id),
        LayoutNode::Stack { active_window_id, children } => Some(WindowLayoutNode::Stack {
            size: None,
            active_window_id: active_window_id.clone(),
            children: children.iter().map(|child| match child { LayoutNode::Leaf { window_id } => leaf(window_id), _ => None }).collect::<Option<_>>()?,
        }),
        LayoutNode::Split { orientation, children, sizes } => Some(WindowLayoutNode::Split {
            axis: if matches!(orientation, SplitOrientation::Vertical) { Axis::Vertical } else { Axis::Horizontal },
            size: None,
            children: children
                .iter()
                .enumerate()
                .map(|(index, child)| {
                    let panel = match window_layout(child, kind_of)? {
                        window @ WindowLayoutNode::Window { .. } => WindowLayoutNode::Stack { size: None, active_window_id: None, children: vec![window] },
                        other => other,
                    };
                    let share = (sizes.len() == children.len()).then(|| sizes[index]);
                    Some(match panel {
                        WindowLayoutNode::Stack { active_window_id, children, .. } => WindowLayoutNode::Stack { size: share, active_window_id, children },
                        WindowLayoutNode::Split { axis, children, .. } => WindowLayoutNode::Split { axis, size: share, children },
                        window => window,
                    })
                })
                .collect::<Option<_>>()?,
        }),
    }
}

fn schema_dock(skeleton: &DockSkeleton) -> SchemaDockSkeleton {
    fn tab(entry: &semio_renderer_wgpu_shell_chrome_state::DockTabSkeleton) -> DockTab {
        DockTab { id: entry.id.clone(), children: entry.children.iter().flatten().map(tab).collect(), trees: entry.trees.clone().unwrap_or_default() }
    }
    SchemaDockSkeleton { anchors: by_anchor(|anchor| skeleton.anchors.get(anchor.as_str()).into_iter().flatten().map(tab).collect()) }
}

fn store_dock(dock: &SchemaDockSkeleton) -> DockSkeleton {
    fn tab(entry: &DockTab) -> semio_renderer_wgpu_shell_chrome_state::DockTabSkeleton {
        semio_renderer_wgpu_shell_chrome_state::DockTabSkeleton {
            id: entry.id.clone(),
            children: (!entry.children.is_empty()).then(|| entry.children.iter().map(tab).collect()),
            trees: (!entry.trees.is_empty()).then(|| entry.trees.clone()),
        }
    }
    let mut skeleton = DockSkeleton::default();
    for anchor in Anchor::ALL {
        skeleton.anchors.insert(anchor_of(anchor).as_str().to_string(), dock.anchors.get(anchor).iter().map(tab).collect());
    }
    skeleton
}

fn app_labels(overlay: &semio_framework::manifest::AppLabelsOverlay) -> std::collections::HashMap<String, String> {
    let Ok(Value::Object(groups)) = serde_json::to_value(overlay) else { return Default::default() };
    groups
        .into_iter()
        .filter_map(|(group, labels)| Some((group.strip_suffix("Labels").map(str::to_string).unwrap_or(group), labels.as_object()?.clone())))
        .flat_map(|(group, labels)| labels.into_iter().filter_map(move |(id, text)| Some((format!("{group}.{id}"), text.as_str()?.to_string()))))
        .collect()
}

impl FramePumpsCtx<'_> {
    /// 🤖️ Carries out every queued agent command, publishes the chrome it left behind and only then answers: the gateway reads fresh state when a result arrives. Answers whether the chrome must repaint.
    pub async fn apply_agent_shell_commands(&mut self) -> bool {
        let inbound = self.chrome.chrome_build.agent.take_inbound_shell_commands();
        let mut results = Vec::with_capacity(inbound.len());
        for entry in inbound {
            let owner = self.docs.session.as_ref().map(|session| (session.plugin_id.clone(), session.instance_id));
            let cause = owner.map(|_| self.chrome.chrome_build.agent.replacement_guard.declare(format!("uiCommand:{:?}", entry.command), entry.approved, false));
            let previous = self.chrome.chrome_build.agent.replacement_guard.enter(cause);
            let mut outcome = self.execute_agent_shell_command(*entry.command).await;
            self.chrome.chrome_build.agent.replacement_guard.enter(previous);
            if let Some(cause) = cause {
                if self.chrome.chrome_build.agent.replacement_guard.refused(cause) {
                    outcome = Err("approval.required: this command replaces the whole document; nothing was applied — dieser Befehl ersetzt das ganze Dokument; nichts wurde angewendet".into());
                } else {
                    self.chrome.chrome_build.agent.replacement_guard.report_verb(cause, "uiCommand");
                }
            }
            results.push((entry.seq, outcome));
        }
        let changed = results.iter().any(|(_, outcome)| outcome.is_ok());
        if changed {
            self.settle.owe_refresh(UiDirtyScope::Full);
            self.settle.owe_settle();
        }
        if self.chrome.chrome_build.agent.open_connection_epoch().is_some() {
            let mut state = self.observed_shell_state();
            let routes = self.selection_routes();
            let instances = self.agent_instances(&routes);
            self.chrome.chrome_build.agent.publish_instances(instances);
            state.selection_routes_by_window = routes.into_iter().map(|(window, (instance, plugin))| (window, semio_os_shell::SelectionRoute { instance_id: instance.to_string(), owner_plugin_id: plugin })).collect();
            let observed = serde_json::to_value(state).expect("shell state serializes");
            self.chrome.chrome_build.agent.publish_observed_shell(observed);
        }
        for (seq, outcome) in results {
            self.chrome.chrome_build.agent.settle_shell_command(seq, outcome.is_ok(), outcome.err());
        }
        changed
    }

    /// 📇️ The open app sessions whose document is known, each with the windows routed to it.
    fn agent_instances(&self, routes: &std::collections::BTreeMap<String, (u32, String)>) -> Vec<semio_renderer_wgpu_agent_elements::agent_bridge::BridgeInstanceRef> {
        [self.docs.session.as_ref(), self.docs.spawned_session.as_ref()]
            .into_iter()
            .flatten()
            .filter_map(|session| {
                let artifact_ref = self.docs.app_document_identities.document(&(session.plugin_id.clone(), session.instance_id))?.to_string();
                let window_ids = routes.iter().filter(|(_, (instance, plugin))| *instance == session.instance_id && *plugin == session.plugin_id).map(|(window, _)| window.clone()).collect();
                Some(semio_renderer_wgpu_agent_elements::agent_bridge::BridgeInstanceRef { plugin_id: session.plugin_id.clone(), app_id: session.app.id.clone(), instance_id: session.instance_id.to_string(), artifact_ref, window_ids })
            })
            .collect()
    }

    /// 📸️ This chrome's facts in the shell schema; `revision` is the publisher's to stamp.
    pub fn observed_shell_state(&self) -> SchemaShellState {
        let session = self.docs.session.as_ref();
        let chrome = &self.chrome.chrome_build;
        let mut state = SchemaShellState::default();
        state.loaded_plugins = self.plugins.plugins.iter().map(|program| semio_os_shell::LoadedPlugin { plugin_id: program.plugin_id.clone(), module_url: String::new(), label: Some(program.manifest.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale()).to_string()) }).collect();
        let quarantined = self.opening.plugin_recovery.as_ref().and_then(|(plugin, quarantined)| quarantined.then_some(plugin));
        for program in &self.plugins.plugins {
            let fault = self.plugins.plugin_faults.iter().find(|fault| fault.plugin_id == program.plugin_id);
            state.plugin_status_by_id.insert(program.plugin_id.clone(), match fault {
                Some(fault) => semio_os_shell::PluginPanelStatus::Errored { message: fault.detail.clone() },
                None => semio_os_shell::PluginPanelStatus::Open,
            });
            state.plugin_supervisor_by_id.insert(program.plugin_id.clone(), semio_os_shell::PluginSupervisorState { healthy: fault.is_none(), restart_count: 0, last_signal_ms: None });
        }
        for extension in &self.plugins.extensions {
            let status = if extension.enabled { semio_os_shell::PluginPanelStatus::Open } else { semio_os_shell::PluginPanelStatus::Collapsed };
            state.plugin_status_by_id.insert(extension.record.extension_id.clone(), status);
        }
        if let Some(plugin) = quarantined {
            state.plugin_supervisor_by_id.insert(plugin.clone(), semio_os_shell::PluginSupervisorState { healthy: false, restart_count: 0, last_signal_ms: None });
        }
        state.active_session = session.map(|session| semio_os_shell::ActiveSession { plugin_id: session.plugin_id.clone(), app_id: session.app.id.clone(), instance_id: session.instance_id });
        state.session_error = self.chrome.error.clone();
        if let Some(session) = session {
            let labels = app_labels(&self.docs.app_labels_overlay);
            if !labels.is_empty() {
                state.app_labels_overlay.insert(session.app.id.clone(), labels);
            }
        }
        state.action_pane_folded_by_window = self.windows.action_panel_folded.clone();
        state.action_pane_expanded_by_window = self.windows.action_panel_expanded.iter().map(|(window, action)| (window.clone(), Some(action.clone()))).collect();
        for (window, actions) in &self.commands.staged_action_args {
            for (action, args) in actions {
                state.staged_action_args.entry(window.to_string()).or_default().insert(action.to_string(), args.iter().map(|(id, value)| (id.clone(), value.clone())).collect());
            }
        }
        state.active_utility_by_window = self.windows.active_utility_by_window.iter().map(|(window, utility)| (window.clone(), Some(utility.clone()))).collect();
        state.active_tool_id = self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), self.plugins).and_then(|owner| owner.view_state.active_tool_id.clone());
        let visible = self.commands.parked_command_drafts.projects(self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), self.plugins));
        state.command_panel_expanded = self.commands.expanded_command_id.clone().filter(|key| visible || key.starts_with("os:"));
        state.staged_command_args = self.commands.staged_command_args.iter().filter(|(key, _)| visible || key.starts_with("os:")).map(|(command, args)| (command.clone(), args.iter().map(|(id, value)| (id.clone(), value.clone())).collect())).collect();
        state.panels_visible = by_anchor(|anchor| self.dock.anchor_state(anchor).visible);
        state.panels_size = by_anchor(|anchor| self.dock.anchor_state(anchor).size);
        state.panels_path = by_anchor(|anchor| self.dock.anchor_state(anchor).path.clone());
        state.dock_override = self.dock.dock_override.as_ref().map(schema_dock);
        state.panel_path_memory = self.dock.panel_path_memory.clone();
        state.tree_open_states = self.input.tree_open_states.iter().map(|(tree, open)| (tree.clone(), *open)).collect();
        state.active_window_id = self.windows.active_window_id.clone();
        state.shell_layout = session.map(|_| schema_layout(&self.dock.dock.to_window_layout().root));
        state.active_example_id = self.plugins.active_example_id.clone().unwrap_or_default();
        state.mobile_panel_path = self.dock.mobile_panel_path.clone();
        state.mobile_panel_visible = self.dock.mobile_panel_visible;
        state.extra_windows = self
            .dock
            .dock
            .window_instances()
            .into_iter()
            .filter(|(id, kind)| id != kind)
            .map(|(window_id, kind)| semio_os_shell::ExtraWindowInstance { params: self.dock.extra_window_params.get(&window_id).cloned(), window_id, kind })
            .collect();
        for window_id in self.dock.mounted_window_ids(self.docs, self.plugins) {
            let Some((owner, kind)) = self.dock.mounted_window(self.docs, self.plugins, &window_id) else { continue };
            if let Some(title) = self.windows.window_title_override(&window_id, owner) {
                state.window_titles_by_id.insert(window_id.clone(), title.to_string());
            }
            if let Some(icon) = self.windows.window_icon_override(&window_id, owner) {
                state.window_icons_by_id.insert(window_id.clone(), semio_os_shell::IconName(icon.to_string()));
            }
            state.observed_windows.push(semio_os_shell::ObservedWindow { window_id, kind: kind.id.clone() });
        }
        state.search_open = self.commands.search_open;
        state.find_open = self.commands.find_open;
        state.introduction_step_index = chrome.tour_state.as_ref().map(|tour| tour.step_index as u32);
        state.introduction_auto_started_keys = chrome.introduction_auto_started_keys.clone();
        state.introduction_completed_interactions = chrome.tour_state.iter().flat_map(|tour| tour.completed_interactions.iter().map(|index| *index as u32)).collect();
        state.dialog_stack = chrome
            .dialog_stack
            .iter()
            .map(|dialog| semio_os_shell::DialogState { dialog_id: dialog.id.clone(), seed_args: dialog.seed.as_ref().map(dsl_value_as_json) })
            .collect();
        state.transient_notice = chrome.transient_notice.as_ref().map(|notice| semio_os_shell::TransientNotice {
            message: notice.message.clone(),
            kind: match notice.severity {
                semio_framework::Severity::Info => semio_os_shell::NoticeKind::Info,
                semio_framework::Severity::Warning => semio_os_shell::NoticeKind::Warning,
                semio_framework::Severity::Error | semio_framework::Severity::Fatal => semio_os_shell::NoticeKind::Error,
            },
            expires_at_ms: None,
        });
        state.open_with_focus_role = self.prefs.open_with_focus_role.as_ref().and_then(|role| typed(json!(role)).ok());
        state.active_tutorial_id = self.tutorial.tutorial.as_ref().map(|runtime| runtime.definition.id.clone());
        state.ui_locale = typed(json!(self.prefs.locale_id)).ok();
        state.ui_theme_id = Some(chrome.preferences.theme_id.clone());
        state.ui_appearance = typed(json!(self.prefs.appearance_id)).ok();
        state.ui_layout = typed(json!(chrome.preferences.ui_layout)).ok();
        state.ui_terminology = Some(self.prefs.terminology_id.clone()).filter(|id| !id.is_empty());
        state.operation_reveal_delay_ms = Some(semio_os_config::opening_config::mutations::resolve_operation_reveal_delay(chrome.preferences.operation_reveal_delay));
        state.keybinding_overrides = chrome.preferences.keybinding_overrides.clone();
        state.observed_keybindings = semio_renderer_wgpu_shell_chrome_state::shell_shortcut_table(&chrome.preferences.keybinding_overrides).into_iter().map(|(control_id, keys)| semio_os_shell::ObservedKeybinding { control_id, keys }).collect();
        state.ui_driver_draft = self.prefs.driver_draft.clone();
        state.ui_theme_draft = self.prefs.theme_draft.as_ref().and_then(|draft| {
            let Ok(Value::Object(mut config)) = serde_json::to_value(draft) else { return None };
            let (theme_id, label) = (config.remove("id")?, config.remove("label")?);
            typed(json!({ "themeId": theme_id, "label": label, "config": config })).ok()
        });
        state.sync_backbone_uri = self.sync.sync_backbone_uri.clone();
        state.sync_card_kind = self.sync.sync_card_kind.as_ref().and_then(|kind| typed(json!(kind)).ok());
        state.sync_draft_path = self.sync.sync_card_draft.clone();
        state.merge_policy = typed(json!(self.prefs.merge_policy)).unwrap_or(state.merge_policy);
        let document_id = self.sync.sync_channel.as_ref().map(|channel| channel.document_id.clone());
        if let (Some(document_id), Some(status)) = (&document_id, &self.sync.sync_status) {
            let projected = match (&status.write_failure, &status.remote) {
                (Some(failure), _) => semio_os_shell::ArtifactSyncStatus::Errored { message: failure.message.clone().unwrap_or_else(|| failure.code.clone()) },
                (None, semio_os_kernel::sync::RemoteState::Connecting) => semio_os_shell::ArtifactSyncStatus::Syncing,
                (None, _) if status.pending_mutations > 0 || !status.persisted => semio_os_shell::ArtifactSyncStatus::Dirty,
                (None, _) => semio_os_shell::ArtifactSyncStatus::Clean,
            };
            state.sync_status_by_document.insert(document_id.clone(), projected);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(port) = &self.directory.inference_port_status {
            let key = document_id.clone().unwrap_or_else(|| port.owner.clone());
            state.inference_port_by_document.insert(key, semio_os_shell::InferencePortStatus { owner: port.owner.clone(), service_id: port.service_id.clone(), payload: dsl_value_as_json(&port.payload) });
        }
        state.storage_scope = semio_os_shell::ShellScope::LocalStorage;
        state.conflicts = self.prefs.open_conflicts.iter().map(|row| semio_os_shell::Conflict { conflict_id: row.id.clone(), document_id: document_id.clone().unwrap_or_default(), description: row.message.clone() }).collect();
        state.selected_conflict_id = self.prefs.selected_conflict_id.clone();
        state.opening_preferences = self.plugins.default_app_pins.clone();
        state
    }

    /// ⚙️ Moves the chrome for one command; `Err` is the fault the gateway types.
    pub async fn execute_agent_shell_command(&mut self, command: ShellCommand) -> Result<(), String> {
        self.as_session().sync_command_drafts();
        if !matches!(command, ShellCommand::OpenDialog { .. }) {
            semio_os_shell::reduce(&self.observed_shell_state(), &command, chrome_now_ms() as u64).map_err(|error| match error {
                semio_os_shell::ShellError::UnknownPlugin { .. } | semio_os_shell::ShellError::UnknownDialog { .. } | semio_os_shell::ShellError::UnknownConflict { .. } => format!("{UNKNOWN_TARGET}: {error}"),
                semio_os_shell::ShellError::EmptyIdentifier { .. } | semio_os_shell::ShellError::InvalidPanelSize { .. } => format!("{INVALID_VALUE}: {error}"),
                semio_os_shell::ShellError::KeybindingConflict { .. } => format!("shell.keybinding-conflict: {error}"),
            })?;
        }
        match command {
            ShellCommand::SetActiveSession { session: None }
            | ShellCommand::SetDocumentSyncStatus { .. }
            | ShellCommand::SetDocumentInferencePort { .. }
            | ShellCommand::SetConflicts { .. }
            | ShellCommand::SetStorageScope { .. } => return Err(HOST_OWNED.into()),
            ShellCommand::RegisterLoadedPlugin { plugin } => {
                if !plugin.module_url.is_empty() || plugin.label.is_some() {
                    return Err(HOST_OWNED.into());
                }
                self.plugins.install_plugin(&plugin.plugin_id).await?;
            }
            ShellCommand::SetPluginStatus { plugin_id, status } => {
                let extension = self.plugins.extensions.iter().any(|extension| extension.record.extension_id == plugin_id);
                match status {
                    semio_os_shell::PluginPanelStatus::Errored { .. } => return Err(HOST_OWNED.into()),
                    status if extension => {
                        let enabled = matches!(status, semio_os_shell::PluginPanelStatus::Open);
                        self.dispatch_agent_framework_action("setExtensionEnabled", json!({ "extensionId": plugin_id, "enabled": enabled })).await?;
                    }
                    semio_os_shell::PluginPanelStatus::Open => self.plugins.install_plugin(&plugin_id).await?,
                    semio_os_shell::PluginPanelStatus::Collapsed => return Err(UNKNOWN_TARGET.into()),
                }
            }
            ShellCommand::SetPluginSupervisorState { plugin_id, state } => {
                if state.restart_count != 0 || state.last_signal_ms.is_some() {
                    return Err(HOST_OWNED.into());
                }
                if state.healthy {
                    self.plugins.install_plugin(&plugin_id).await?;
                } else {
                    if !self.plugins.plugins.iter().any(|program| program.plugin_id == plugin_id) {
                        return Err(UNKNOWN_TARGET.into());
                    }
                    self.dispatch_agent_framework_action("quarantinePlugin", json!({ "pluginId": plugin_id })).await?;
                }
            }
            ShellCommand::ClearDocumentInferencePort { document_id } => {
                let observed = self.observed_shell_state();
                if !observed.inference_port_by_document.contains_key(&document_id) {
                    return Err(UNKNOWN_TARGET.into());
                }
                #[cfg(not(target_arch = "wasm32"))]
                self.directory.cancel_inference_port();
            }
            ShellCommand::SetPanelPathMemory { panel_key, path } => {
                match path {
                    Some(child) => self.dock.panel_path_memory.insert(panel_key, child),
                    None => self.dock.panel_path_memory.remove(&panel_key),
                };
                self.dock.persist_dock_ui(self.chrome, self.docs);
            }
            ShellCommand::SetOpenWithFocusRole { role } => {
                self.prefs.open_with_focus_role = role.and_then(|role| serde_json::to_value(role).ok()?.as_str().map(str::to_string));
            }
            ShellCommand::UnregisterLoadedPlugin { plugin_id } => {
                if !self.docs.uninstall_plugin(&plugin_id, self.plugins, self.directory) {
                    return Err(UNKNOWN_TARGET.into());
                }
                #[cfg(not(target_arch = "wasm32"))]
                self.plugins.suppressed_native_plugins.insert(plugin_id);
            }
            ShellCommand::SetActiveSession { session: Some(session) } => self.as_actions().switch_to_managed_app(&session.app_id, None).await?,
            ShellCommand::SetSessionError { error } => self.chrome.error = error,
            ShellCommand::SetAppLabelOverride { app_id, label_key, value } => {
                if self.docs.session.as_ref().is_none_or(|session| session.app.id != app_id) {
                    return Err(UNKNOWN_TARGET.into());
                }
                let (group, id) = label_key.split_once('.').ok_or(UNKNOWN_TARGET)?;
                let mut overlay = serde_json::to_value(&self.docs.app_labels_overlay).map_err(|error| error.to_string())?;
                let labels = overlay.get_mut(format!("{group}Labels")).and_then(Value::as_object_mut).ok_or(UNKNOWN_TARGET)?;
                match value {
                    Some(text) => labels.insert(id.to_string(), Value::String(text)),
                    None => labels.remove(id),
                };
                self.docs.app_labels_overlay = typed(overlay)?;
            }
            ShellCommand::SetActionPaneFolded { window_id, folded } => {
                if self.dock.dock.window_kind_id(&window_id).is_none() { return Err(UNKNOWN_TARGET.into()); }
                self.windows.action_panel_folded.insert(window_id, folded);
            }
            ShellCommand::SetActionPaneExpanded { window_id, action_id } => {
                if !self.dock.accepts_action_draft(self.docs, self.plugins, &window_id, action_id.as_deref(), None) { return Err(UNKNOWN_TARGET.into()); }
                match action_id {
                    Some(action_id) => self.windows.action_panel_expanded.insert(window_id, action_id),
                    None => self.windows.action_panel_expanded.remove(&window_id),
                };
            }
            ShellCommand::StageActionArg { window_id, action_id, arg_id, value } => {
                if !self.dock.accepts_action_draft(self.docs, self.plugins, &window_id, Some(&action_id), Some(&arg_id)) { return Err(UNKNOWN_TARGET.into()); }
                self.commands.stage_arg(&window_id, &action_id, &arg_id, value);
            }
            ShellCommand::ResetActionArgs { window_id, action_id } => {
                if !self.dock.accepts_action_draft(self.docs, self.plugins, &window_id, Some(&action_id), None) { return Err(UNKNOWN_TARGET.into()); }
                self.commands.reset_staged_args(&window_id, &action_id);
            }
            ShellCommand::SetActiveUtility { window_id, utility_id } => {
                self.dock.utility_owner(self.docs, self.plugins, &window_id, utility_id.as_deref()).ok_or(UNKNOWN_TARGET)?;
                self.windows.set_active_utility(&window_id, utility_id.as_deref(), self.chrome, self.docs);
            }
            ShellCommand::SetActiveTool { tool_id } => self.set_agent_tool(tool_id.as_deref())?,
            ShellCommand::SetCommandExpanded { command_id } => {
                if command_id.as_deref().is_some_and(|key| self.docs.palette_command(self.windows.active_window_id.as_deref(), self.chrome, self.plugins, key, None).is_none()) { return Err(UNKNOWN_TARGET.into()); }
                self.commands.expanded_command_id = command_id;
            }
            ShellCommand::StageCommandArg { command_id, arg_id, value } => {
                if self.docs.palette_command(self.windows.active_window_id.as_deref(), self.chrome, self.plugins, &command_id, Some(&arg_id)).is_none() { return Err(UNKNOWN_TARGET.into()); }
                self.commands.staged_command_args.entry(command_id).or_default().insert(arg_id, value);
            }
            ShellCommand::ResetCommandArgs { command_id } => {
                if self.docs.palette_command(self.windows.active_window_id.as_deref(), self.chrome, self.plugins, &command_id, None).is_none() { return Err(UNKNOWN_TARGET.into()); }
                self.commands.staged_command_args.remove(&command_id);
            }
            ShellCommand::SetPanelVisible { anchor, visible } => {
                self.dock.anchor_state_mut(anchor_of(anchor)).visible = visible;
                self.dock.persist_dock_ui(self.chrome, self.docs);
            }
            ShellCommand::SetPanelSize { anchor, size } => {
                self.dock.anchor_state_mut(anchor_of(anchor)).size = size;
                self.dock.persist_dock_ui(self.chrome, self.docs);
            }
            ShellCommand::SetPanelPath { anchor, path } => self.set_agent_panel_path(anchor_of(anchor), path)?,
            ShellCommand::SetDockOverride { dock } => {
                self.dock.dock_override = dock.as_ref().map(store_dock);
                self.as_session().sync_dock_tabs();
            }
            ShellCommand::HydrateDockUi { dock } => {
                self.dock.dock_override = dock.as_ref().and_then(|state| state.dock.as_ref()).map(store_dock);
                self.as_session().sync_dock_tabs();
                if let Some(state) = dock {
                    for anchor in Anchor::ALL {
                        self.dock.anchor_state_mut(anchor_of(anchor)).visible = *state.panels_visible.get(anchor);
                    }
                }
                self.dock.persist_dock_ui(self.chrome, self.docs);
            }
            ShellCommand::SetTreeOpenState { tree_id, open } => self.input.set_canonical_tree_open(&tree_id, open),
            ShellCommand::ResetDock => self.as_actions().apply_os_command("os.resetDock", None).await?,
            ShellCommand::FocusWindow { window_id } => {
                if let Some(id) = window_id.as_deref() {
                    if self.dock.dock.window_kind_id(id).is_none() {
                        return Err(UNKNOWN_TARGET.into());
                    }
                }
                self.dock.dock.active_window_id.clone_from(&window_id);
                self.windows.active_window_id = window_id;
            }
            ShellCommand::SetShellLayout { layout } => {
                let layout = match layout {
                    Some(node) => {
                        let dock = &self.dock.dock;
                        let kinds = self.docs.session.as_ref().map(|session| session.app.window_kinds.iter().map(|kind| kind.id.clone()).collect::<Vec<_>>()).unwrap_or_default();
                        let kind_of = |id: &str| dock.window_kind_id(id).map(str::to_string).or_else(|| kinds.iter().find(|kind| *kind == id).cloned());
                        Some(WindowLayout { root: window_layout(&node, &kind_of).ok_or(UNKNOWN_TARGET)? })
                    }
                    None => None,
                };
                self.dock.layout_override = layout;
                self.as_session().sync_dock();
                self.dock.persist_dock_layout();
            }
            ShellCommand::SetActiveExample { example_id } => {
                let controller_id = self.docs.session.as_ref().map(|session| session.app.controller_id.clone()).ok_or(UNKNOWN_TARGET)?;
                self.as_actions().dispatch_action(ActionDescriptor { controller_id, action: "setActiveExample".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "exampleId": example_id.clone() }) }).await?;
                self.plugins.active_example_id = (!example_id.is_empty()).then_some(example_id);
            }
            ShellCommand::SetMobilePanelPath { path } => self.dock.mobile_panel_path = path,
            ShellCommand::SetMobilePanelVisible { visible } => self.dock.mobile_panel_visible = visible,
            ShellCommand::SetExtraWindows { windows } => self.set_agent_extra_windows(windows).await?,
            ShellCommand::SetWindowTitle { window_id, title } => {
                let (session, _) = self.dock.mounted_window(self.docs, self.plugins, &window_id).ok_or(UNKNOWN_TARGET)?;
                self.windows.window_title_overrides.insert(window_id, WindowTitleOverride { plugin_id: session.plugin_id.clone(), app_id: session.app.id.clone(), app_instance_id: session.instance_id, title });
            }
            ShellCommand::SetWindowIcon { window_id, icon } => {
                let (session, _) = self.dock.mounted_window(self.docs, self.plugins, &window_id).ok_or(UNKNOWN_TARGET)?;
                self.windows.window_icon_overrides.insert(window_id, WindowIconOverride { plugin_id: session.plugin_id.clone(), app_id: session.app.id.clone(), app_instance_id: session.instance_id, icon_id: icon.0 });
            }
            ShellCommand::SetSearchOpen { open } => self.commands.set_search_open(open, self.input),
            ShellCommand::SetFindOpen { open } => {
                self.commands.find_open = open;
                if open {
                    self.commands.set_search_open(false, self.input);
                }
            }
            ShellCommand::AutoStartIntroduction { key } => {
                let started = &mut self.chrome.chrome_build.introduction_auto_started_keys;
                if !started.contains(&key) {
                    started.push(key.clone());
                }
                if !self.chrome.chrome_build.introduction_was_seen(&key) {
                    self.chrome.chrome_build.start_introduction();
                }
            }
            ShellCommand::SetIntroductionStep { step_index: None } => self.chrome.chrome_build.skip_introduction(),
            ShellCommand::SetIntroductionStep { step_index: Some(step) } => {
                if !self.chrome.chrome_build.tour_is_open() {
                    self.chrome.chrome_build.start_introduction();
                }
                if let Some(tour) = self.chrome.chrome_build.tour_state.as_mut() {
                    tour.step_index = step as usize;
                    tour.completed_interactions.clear();
                }
            }
            ShellCommand::CompleteIntroductionInteraction { interaction_index } => {
                let tour = self.chrome.chrome_build.tour_state.as_mut().ok_or(UNKNOWN_TARGET)?;
                if !tour.completed_interactions.contains(&(interaction_index as usize)) {
                    tour.completed_interactions.push(interaction_index as usize);
                }
            }
            ShellCommand::OpenDialog { dialog_id, seed_args } => {
                let session = self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), self.plugins).ok_or("dialog.no-session")?;
                let window = self.windows.active_window_id.as_ref().map(|id| semio_renderer_wgpu_shell_chrome_state::ChromeDialogWindowOrigin {
                    id: id.clone(), mount: self.windows.window_control_mounts.get(id).map(str::to_owned),
                });
                let origin = DocumentState::dialog_origin(session, window);
                let seed = match seed_args {
                    None | Some(Value::Null) => None,
                    Some(value) if value.is_object() => Some(semio_framework_value::DslValue::from(value)),
                    Some(_) => return Err("dialog.seed-invalid".into()),
                };
                let request = self.docs.chrome_dialog_request(&dialog_id, seed, self.prefs, origin).ok_or_else(|| format!("dialog.unknown:{dialog_id}"))?;
                self.chrome.chrome_build.open_dialog(request);
            }
            ShellCommand::CloseDialog { dialog_id: None } => self.chrome.chrome_build.close_topmost_dialog(),
            ShellCommand::CloseDialog { dialog_id: Some(dialog_id) } => {
                let position = self.chrome.chrome_build.dialog_stack.iter().rposition(|dialog| dialog.id == dialog_id).ok_or(UNKNOWN_TARGET)?;
                self.chrome.chrome_build.dialog_stack.remove(position);
            }
            ShellCommand::ShowTransientNotice { notice } => {
                let severity = match notice.kind {
                    semio_os_shell::NoticeKind::Info | semio_os_shell::NoticeKind::Success => semio_framework::Severity::Info,
                    semio_os_shell::NoticeKind::Warning => semio_framework::Severity::Warning,
                    semio_os_shell::NoticeKind::Error => semio_framework::Severity::Error,
                };
                self.chrome.chrome_build.show_transient_notice(notice.message, severity, None, chrome_now_ms());
            }
            ShellCommand::DismissTransientNotice => self.chrome.chrome_build.dismiss_transient_notice(),
            ShellCommand::SetActiveTutorial { tutorial_id: Some(tutorial_id) } => {
                self.as_window_actions().tutorial_start(&tutorial_id);
                if self.tutorial.tutorial.as_ref().is_none_or(|runtime| runtime.definition.id != tutorial_id) {
                    return Err(UNKNOWN_TARGET.into());
                }
            }
            ShellCommand::SetActiveTutorial { tutorial_id: None } => self.as_window_actions().tutorial_stop(),
            ShellCommand::SetUiLocale { locale } => self.apply_agent_preference("os.setLocale", &locale).await?,
            ShellCommand::SetUiThemeId { theme_id } => self.as_actions().apply_os_command("os.setThemeId", Some(&theme_id)).await?,
            ShellCommand::SetUiLayout { layout } => self.dispatch_agent_framework_action("setLayout", json!(layout)).await?,
            ShellCommand::SetUiTerminology { terminology } => self.dispatch_agent_framework_action("setTerminology", json!(terminology)).await?,
            ShellCommand::SetOperationRevealDelay { delay_ms } => self.dispatch_agent_framework_action("setOperationRevealDelay", delay_ms.map_or_else(|| json!(""), |delay| json!(delay))).await?,
            ShellCommand::SetKeybinding { control_id, keys } => {
                self.chrome.chrome_build.preferences.keybinding_overrides.insert(control_id, keys);
            }
            ShellCommand::ResetKeybinding { control_id } => self.dispatch_agent_framework_action("resetKeybinding", json!(control_id)).await?,
            ShellCommand::SetUiAppearance { appearance } => self.apply_agent_preference("os.setAppearance", &appearance).await?,
            ShellCommand::SetUiDriverDraft { draft } => self.prefs.driver_draft = draft,
            ShellCommand::SetUiThemeDraft { draft } => {
                self.prefs.theme_draft = match draft {
                    Some(theme) => {
                        let wire = serde_json::to_value(&theme).map_err(|error| error.to_string())?;
                        let mut document = wire.get("config").and_then(Value::as_object).cloned().unwrap_or_default();
                        document.insert("id".into(), json!(theme.theme_id));
                        document.insert("label".into(), json!(theme.label));
                        Some(typed(Value::Object(document))?)
                    }
                    None => None,
                };
                self.chrome.chrome_build.preferences.theme_document_draft = self.prefs.theme_draft.clone();
            }
            ShellCommand::SetSyncBackboneUri { uri } => self.sync.sync_backbone_uri = uri,
            ShellCommand::SetSyncCardKind { kind } => self.sync.sync_card_kind = kind.and_then(|kind| serde_json::to_value(kind).ok()?.as_str().map(str::to_string)),
            ShellCommand::SetSyncDraftPath { path } => self.sync.sync_card_draft = path,
            ShellCommand::SetMergePolicy { policy } => {
                let value = serde_json::to_value(policy).map_err(|error| error.to_string())?;
                let value = value.as_str().ok_or(UNKNOWN_TARGET)?;
                self.as_actions().dispatch_action(ActionDescriptor { controller_id: "framework".into(), action: "setMergePolicy".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "value": value }) }).await?;
            }
            ShellCommand::SelectConflict { conflict_id } => {
                if let Some(id) = conflict_id.as_deref() {
                    if !self.prefs.open_conflicts.iter().any(|row| row.id == id) {
                        return Err(UNKNOWN_TARGET.into());
                    }
                }
                self.prefs.selected_conflict_id = conflict_id;
            }
            ShellCommand::ResolveConflict { conflict_id, accept } => {
                self.dispatch_agent_framework_action("resolveConflict", json!({ "conflictId": conflict_id, "accept": accept })).await?;
            }
            ShellCommand::SetOpeningPreference { role, dialect_id } => {
                match dialect_id {
                    Some(dialect) => self.plugins.default_app_pins.insert(role, dialect),
                    None => self.plugins.default_app_pins.remove(&role),
                };
            }
        }
        Ok(())
    }

    async fn dispatch_agent_framework_action(&mut self, action: &str, args: Value) -> Result<(), String> {
        self.as_actions().dispatch_action(ActionDescriptor { controller_id: "framework".into(), action: action.into(), args: Some(semio_framework_value::DslValue::from(args)) }).await
    }

    async fn apply_agent_preference(&mut self, command_id: &str, value: &impl serde::Serialize) -> Result<(), String> {
        let value = serde_json::to_value(value).map_err(|error| error.to_string())?;
        self.as_actions().apply_os_command(command_id, value.as_str()).await
    }

    fn set_agent_panel_path(&mut self, anchor: PanelAnchor, path: Vec<String>) -> Result<(), String> {
        if let Some(tab_id) = path.last() {
            let (located, resolved) = self.dock.dock_tabs.locate(tab_id).ok_or(UNKNOWN_TARGET)?;
            if located != anchor || resolved != path {
                return Err(UNKNOWN_TARGET.into());
            }
            if let Some(tool) = tab_id.strip_prefix(semio_renderer_wgpu_shell_docs::FRAMEWORK_TOOL_PANEL_TAB_PREFIX) {
                self.set_agent_tool(Some(tool))?;
            }
        }
        self.dock.remember_panel_path(&path);
        self.dock.anchor_state_mut(anchor).path = path;
        self.dock.persist_dock_ui(self.chrome, self.docs);
        Ok(())
    }

    /// 🛠️ Applies an explicit agent selection to the focused app register.
    fn set_agent_tool(&mut self, tool_id: Option<&str>) -> Result<(), String> {
        let owner = self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), self.plugins).ok_or(UNKNOWN_TARGET)?;
        if tool_id.is_some_and(|id| !owner.app.tools.iter().any(|tool| tool.id == id)) {
            return Err(UNKNOWN_TARGET.into());
        }
        let (plugin, app, instance) = (owner.plugin_id.clone(), owner.app.id.clone(), owner.instance_id);
        if let Some(scope) = self.docs.write_active_tool(|session| session.plugin_id == plugin && session.app.id == app && session.instance_id == instance, tool_id) {
            self.settle.owe_refresh(scope);
        }
        Ok(())
    }

    async fn set_agent_extra_windows(&mut self, windows: Vec<semio_os_shell::ExtraWindowInstance>) -> Result<(), String> {
        let open = self.dock.dock.window_instances();
        for (id, kind) in &open {
            if id == kind || windows.iter().any(|window| window.window_id == *id) { continue; }
            if let Some(close) = self.as_session().capture_dock_window_close(id, "ui.window.close") {
                if !self.as_actions().dispatch_dock_window_retirement(&close).await { return Err(UNKNOWN_TARGET.into()); }
            }
            if !self.as_session().close_dock_window(id) { return Err(UNKNOWN_TARGET.into()); }
        }
        for window in windows {
            if !open.iter().any(|(id, _)| *id == window.window_id) && !self.dock.open_display_window_as(&window.window_id, &window.kind, None, self.settle, self.docs, self.windows, self.prefs.locale_id == "de") {
                return Err(UNKNOWN_TARGET.into());
            }
            if let Some(title) = window.params.as_ref().and_then(|params| params.get("title")).and_then(Value::as_str) {
                let session = self.docs.session.as_ref().ok_or(UNKNOWN_TARGET)?;
                self.windows.window_title_overrides.insert(window.window_id.clone(), WindowTitleOverride { plugin_id: session.plugin_id.clone(), app_id: session.app.id.clone(), app_instance_id: session.instance_id, title: title.to_string() });
            }
            match window.params.filter(|params| !params.is_null()) {
                Some(params) => self.dock.extra_window_params.insert(window.window_id, params),
                None => self.dock.extra_window_params.remove(&window.window_id),
            };
        }
        Ok(())
    }
}
