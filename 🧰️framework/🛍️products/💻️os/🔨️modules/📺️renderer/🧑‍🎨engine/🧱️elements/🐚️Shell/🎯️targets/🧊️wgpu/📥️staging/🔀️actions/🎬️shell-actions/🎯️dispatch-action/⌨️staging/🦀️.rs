//! ⌨️ Command and action staging actions: keybindings, command and action staging, expansion, engagement input and search possibles. See [`super`].

use super::*;

impl<'ctx> ActionsCtx<'ctx> {
    /// 🖥 Runs the os command the action names.
    pub(super) async fn framework_run_os_command(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(value) = action.args.as_ref().and_then(|args| args.get("value")).and_then(|v| v.as_str()) {
            let command_id = value.to_string();
            self.apply_os_command(&command_id, None).await?;
        }
        Ok(())
    }

    /// ⌨ Starts capturing a keybinding for a command.
    pub(super) async fn framework_capture_keybinding(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(value) = action.args.as_ref().and_then(|args| args.get("value")).and_then(|v| v.as_str()) {
            let already = self.input.keybinding_capture_control_id.as_deref() == Some(value);
            self.input.keybinding_capture_control_id = (!already).then(|| value.to_string());
        }
        Ok(())
    }

    /// ↩ Resets the keybinding of a command.
    pub(super) async fn framework_reset_keybinding(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(value) = action.args.as_ref().and_then(|args| args.get("value")).and_then(|v| v.as_str()) {
            self.chrome.chrome_build.preferences.keybinding_overrides.remove(value);
        }
        Ok(())
    }

    /// 🪟️ A peer offer must still resolve to the original owner and the same mounted destination.
    pub(super) async fn framework_select_search_row(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let args = action.args.as_ref().map(dsl_value_as_json).unwrap_or(Value::Null);
        let (Some(window), Some(target), Some(id)) = (args["window"].as_str(), args["target"].as_str(), args["id"].as_str()) else { return Ok(()) };
        let (_, rows) = self.as_window_actions().window_search_options(window);
        let row_id = if action.action == "selectSearchTool" { format!("tool.{id}") } else { format!("window-action.{id}") };
        if !rows.iter().flatten().any(|row| row.id == row_id && row.action.as_ref() == Some(action)) { return Ok(()); }
        let Some((owner, kind)) = self.dock.mounted_window(self.docs, self.plugins, target) else { return Ok(()) };
        let identity = (owner.plugin_id.clone(), owner.instance_id);
        if action.action == "selectSearchTool" {
            let Some(mut choice) = self.windows.window_engagements.get(target).and_then(|entry| entry.possible_engagements.as_ref())
                .and_then(|rows| rows.iter().find(|row| row.id == id && row.action.is_some())).and_then(|row| row.action.clone()) else { return Ok(()) };
            if choice.controller_id != owner.app.controller_id { return Ok(()); }
            semio_renderer_wgpu_shell_window_actions::scope_action_to_window(&mut choice, target);
            self.reset_idle_search_after_command(window)?;
            self.windows.active_window_id = Some(target.to_string());
            self.dock.sync_window_focus(target);
            return self.dispatch_action_for_owner(choice, Some(identity)).await;
        }
        let staged = semio_framework::resolve_window_actions(&owner.app, kind).into_iter()
            .any(|entry| entry.id == id && semio_framework::args_require_staged_form(&entry.args));
        self.reset_idle_search_after_command(window)?;
        if staged {
            self.windows.action_panel_folded.insert(target.to_owned(), false);
            self.windows.action_panel_expanded.insert(target.to_owned(), id.to_owned());
            self.as_window_actions().republish_window_action_panes()
        } else {
            self.execute_staged_action(target, id).await
        }
    }

    /// 🔎️ Revalidates a window-bound Search command where it was offered.
    fn idle_search_command_window(&self, window_id: &str) -> bool {
        self.dock.mounted_window(self.docs, self.plugins, window_id).is_some()
            && self.windows.window_engagements.get(window_id).is_some_and(|entry| entry.input.is_some() && entry.session_active != Some(true))
    }

    fn accepts_search_command(&self, window: &str, action: &ActionDescriptor) -> bool {
        if !self.idle_search_command_window(window) { return false; }
        let Some((owner, _)) = self.dock.mounted_window(self.docs, self.plugins, window) else { return false };
        let mode = owner.view_state.active_mode_id.as_deref().unwrap_or(&owner.app.default_mode_id);
        let Some(args) = action.args.as_ref().map(dsl_value_as_json) else { return false };
        args["plugin"] == owner.plugin_id && args["app"] == owner.app.id && args["instance"].as_f64() == Some(f64::from(owner.instance_id)) && args["mode"] == mode
    }

    /// 🔽 Expands or collapses a command row.
    pub(super) async fn framework_set_command_expanded(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let search = action.args.as_ref().and_then(|args| args.get("searchWindow")).and_then(|value| value.as_str());
        if search.is_some_and(|window_id| !self.accepts_search_command(window_id, action)) { return Ok(()); }
        if let Some(key) = action.args.as_ref().and_then(|args| args.get("value")).and_then(|value| value.as_str()) {
            if !key.starts_with("os:") {
                if let Some(window) = search {
                    if !self.commands.parked_command_drafts.projects(self.dock.input_session(self.docs, Some(window), self.plugins)) { return Ok(()); }
                } else {
                    let generation = action.args.as_ref().and_then(|args| args.get("draftGeneration")).and_then(DslValue::as_str);
                    if !self.commands.parked_command_drafts.admits(key, generation) { return Ok(()); }
                }
            }
            let window = search.or(self.windows.active_window_id.as_deref());
            let command = self.docs.palette_command(window, self.chrome, self.plugins, key, None).filter(|entry| semio_framework::args_require_staged_form(&entry.definition.args));
            if let Some(entry) = command {
                if let Some(window_id) = search {
                    let tab = format!("{}{}", semio_renderer_wgpu_shell_docs::FRAMEWORK_COMMAND_CATEGORY_TAB_PREFIX, entry.definition.category);
                    let previous = self.commands.expanded_command_id.replace(key.to_string());
                    if let Err(error) = self.as_session().republish_shell_panel_document(&tab) {
                        self.commands.expanded_command_id = previous;
                        return Err(error);
                    }
                    self.dock.reveal_dock_tab(&tab);
                    self.reset_idle_search_after_command(window_id)?;
                } else {
                    self.commands.expanded_command_id = (self.commands.expanded_command_id.as_deref() != Some(key)).then(|| key.to_string());
                }
            }
        }
        Ok(())
    }

    /// ▶ Executes the command resolved from the action arguments.
    pub(super) async fn framework_execute_resolved_command(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let search = action.args.as_ref().and_then(|args| args.get("searchWindow")).and_then(|value| value.as_str());
        if search.is_some_and(|window_id| !self.accepts_search_command(window_id, action)) { return Ok(()); }
        if let Some(key) = action.args.as_ref().and_then(|args| args.get("value")).and_then(|value| value.as_str()) {
            if search.is_none() {
                let generation = action.args.as_ref().and_then(|args| args.get("draftGeneration")).and_then(DslValue::as_str);
                if !self.commands.parked_command_drafts.admits(key, generation) { return Ok(()); }
            }
            let window = search.or(self.windows.active_window_id.as_deref());
            if let Some(entry) = self.docs.palette_command(window, self.chrome, self.plugins, key, None).filter(|entry| !semio_framework::args_require_staged_form(&entry.definition.args)) {
                if let Some(window_id) = search { self.reset_idle_search_after_command(window_id)?; }
                match &entry.address.owner {
                    semio_framework::manifest::CommandOwnerAddress::Os => {
                        self.apply_os_command(&entry.definition.id, None).await?;
                    }
                    _ => {
                        let invocation = semio_framework::manifest::CommandInvocation { address: entry.address, arguments: Default::default() };
                        if let Some(window_id) = search {
                            let owner = self.dock.input_session(self.docs, Some(window_id), self.plugins).cloned().ok_or("command has no mounted app owner")?;
                            let view = self.as_session().live_view_state(&owner).for_window_instance(window_id).map(LiveViewState).ok_or("command.window-owner")?;
                            self.dispatch_session_command_with_view(invocation, owner, Some(view)).await?;
                        } else {
                            self.dispatch_command(invocation).await?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// 🧹️ Retires the idle draft and suggestions together after a command pick.
    fn reset_idle_search_after_command(&mut self, window_id: &str) -> Result<(), String> {
        self.windows.engagement_inputs.remove(window_id);
        self.commands.search_possibles_open.remove(window_id);
        self.commands.search_highlight.remove(window_id);
        self.as_window_actions().republish_window_action_panes()
    }

    /// 📝 Stages one command argument.
    pub(super) async fn framework_stage_command_arg(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let args = action.args.as_ref().map(dsl_value_as_json).unwrap_or(Value::Null);
        if let (Some(command), Some(arg)) = (args.get("command").and_then(Value::as_str), args.get("arg").and_then(Value::as_str)) {
            if !self.commands.parked_command_drafts.admits(command, args.get("draftGeneration").and_then(Value::as_str))
                || self.docs.palette_command(self.windows.active_window_id.as_deref(), self.chrome, self.plugins, command, Some(arg)).is_none() { return Ok(()); }
            let staged = self.commands.staged_command_args.entry(command.to_string()).or_default();
            let value = staged_arg_value(&args, staged.get(arg));
            staged.insert(arg.to_string(), value);
        }
        Ok(())
    }

    /// 🧽 Clears the staged command.
    pub(super) async fn framework_reset_staged_command(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(value) = action.args.as_ref().and_then(|args| args.get("value")).and_then(|v| v.as_str()) {
            if self.docs.palette_command(self.windows.active_window_id.as_deref(), self.chrome, self.plugins, value, None).is_none() { return Ok(()); }
            let generation = action.args.as_ref().and_then(|args| args.get("draftGeneration")).and_then(DslValue::as_str);
            if self.commands.parked_command_drafts.admits(value, generation) {
                self.commands.staged_command_args.remove(value);
            }
        }
        Ok(())
    }

    /// 🚀 Executes the staged command.
    pub(super) async fn framework_execute_staged_command(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(key) = action.args.as_ref().and_then(|args| args.get("value")).and_then(|v| v.as_str()).map(ToOwned::to_owned) {
            let generation = action.args.as_ref().and_then(|args| args.get("draftGeneration")).and_then(DslValue::as_str);
            if !self.commands.parked_command_drafts.admits(&key, generation) { return Ok(()); }
            if let Some(entry) = self.docs.palette_command(self.windows.active_window_id.as_deref(), self.chrome, self.plugins, &key, None) {
                let staged = self.commands.staged_command_args.get(&key).cloned().unwrap_or_default();
                let Some(effective) = resolved_execute_args(&entry.definition.args, &staged) else { return Ok(()) };
                let draft_owner = self.commands.parked_command_drafts.owner();
                match &entry.address.owner {
                    semio_framework::manifest::CommandOwnerAddress::Os => {
                        let command_id = entry.definition.id.clone();
                        let option = entry.definition.args.first().and_then(|arg| effective.get(&arg.id)).and_then(|value| value.as_str().map(ToOwned::to_owned));
                        self.apply_os_command(&command_id, option.as_deref()).await?;
                    }
                    _ => {
                        let arguments = effective.into_iter().filter_map(|(id, value)| serde_json::from_value::<DslValue>(value).ok().map(|value| (id, value))).collect();
                        self.dispatch_command(semio_framework::manifest::CommandInvocation { address: entry.address.clone(), arguments }).await?;
                    }
                }
                self.commands.finish_command_draft(draft_owner, &key);
            }
        }
        Ok(())
    }

    fn action_form_target<'a>(&self, args: &'a Value) -> Option<(&'a str, &'a str)> {
        let window = args.get("window")?.as_str()?;
        let mount = args.get("windowMount")?.as_str()?;
        let action = args.get("action")?.as_str()?;
        self.windows.window_control_mounts.accepts(window, Some(mount)).then_some((window, action))
    }

    /// 📂 Expands or collapses an action row.
    pub(super) async fn framework_set_action_expanded(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let args = action.args.as_ref().map(dsl_value_as_json).unwrap_or(Value::Null);
        let Some((window, action)) = self.action_form_target(&args) else { return Ok(()); };
        if !self.dock.accepts_action_draft(self.docs, self.plugins, window, Some(action), None) { return Ok(()); }
        if self.windows.action_panel_expanded.get(window).map(String::as_str) == Some(action) {
            self.windows.action_panel_expanded.remove(window);
        } else {
            self.windows.action_panel_expanded.insert(window.into(), action.into());
        }
        self.as_window_actions().republish_window_action_panes()
    }

    /// ✍ Stages one action argument.
    pub(super) async fn framework_stage_action_arg(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let args = action.args.as_ref().map(dsl_value_as_json).unwrap_or(Value::Null);
        let Some(((window, action), arg)) = self.action_form_target(&args).zip(args.get("arg").and_then(Value::as_str)) else { return Ok(()); };
        if !self.dock.accepts_action_draft(self.docs, self.plugins, window, Some(action), Some(arg)) { return Ok(()); }
        let value = staged_arg_value(&args, self.commands.staged_action_args.get(window).and_then(|actions| actions.get(action)).and_then(|draft| draft.get(arg)));
        self.commands.stage_arg(window, action, arg, value);
        self.as_window_actions().republish_window_action_panes()
    }

    /// 🧼 Clears the staged action arguments.
    pub(super) async fn framework_reset_action_args(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let args = action.args.as_ref().map(dsl_value_as_json).unwrap_or(Value::Null);
        let Some((window, action)) = self.action_form_target(&args) else { return Ok(()); };
        if !self.dock.accepts_action_draft(self.docs, self.plugins, window, Some(action), None) { return Ok(()); }
        self.commands.reset_staged_args(window, action);
        self.as_window_actions().republish_window_action_panes()
    }

    /// 🎯 Executes the staged action.
    pub(super) async fn framework_execute_staged_action(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let args = action.args.as_ref().map(dsl_value_as_json).unwrap_or(Value::Null);
        let Some((window, action)) = self.action_form_target(&args) else { return Ok(()); };
        self.execute_staged_action(window, action).await
    }

    /// 🔎️ Keeps what a catalogue's search field holds and shows the rows it keeps.
    pub(super) async fn framework_set_catalogue_query(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let args = action.args.as_ref().map(dsl_value_as_json).unwrap_or(Value::Null);
        if let Some(window_id) = args.get("window").and_then(Value::as_str) {
            let query = args.get("value").and_then(Value::as_str).unwrap_or_default().to_string();
            self.windows.window_catalogue_queries.insert(window_id.to_string(), query);
        }
        self.as_window_actions().republish_window_action_panes()
    }

    /// 👆 Stores the engagement input text.
    pub(super) async fn framework_set_engagement_input(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let args = action.args.as_ref().map(dsl_value_as_json).unwrap_or(Value::Null);
        if let Some(window_id) = args.get("window").and_then(Value::as_str) {
            let value = args.get("value").and_then(Value::as_str).unwrap_or_default().to_string();
            if self.windows.engagement_inputs.get(window_id) != Some(&value) {
                self.commands.search_highlight.remove(window_id);
            }
            self.windows.engagement_inputs.insert(window_id.to_string(), value);
            if self.commands.search_possibles_open.get(window_id) == Some(&true) && self.idle_search_command_window(window_id) {
                return self.as_window_actions().republish_window_action_panes();
            }
        }
        Ok(())
    }

    /// 🧹 Drops the stored engagement input text and shows what the program publishes.
    pub(super) async fn framework_release_engagement_input(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let args = action.args.as_ref().map(dsl_value_as_json).unwrap_or(Value::Null);
        let Some(window_id) = args.get("window").and_then(Value::as_str) else { return Ok(()) };
        let selection = self.commands.search_highlight.remove(window_id);
        let released = self.windows.engagement_inputs.remove(window_id).is_some() || selection.is_some();
        if released { self.as_window_actions().republish_window_action_panes() } else { Ok(()) }
    }

    /// 🔍 Toggles the search possibles panel.
    pub(super) async fn framework_toggle_search_possibles(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let args = action.args.as_ref().map(dsl_value_as_json).unwrap_or(Value::Null);
        if let Some(window_id) = args.get("window").and_then(Value::as_str) {
            let open = self.commands.search_possibles_open.get(window_id).copied().unwrap_or(false);
            self.commands.search_possibles_open.insert(window_id.to_string(), !open);
        }
        self.as_window_actions().republish_window_action_panes()
    }
}
