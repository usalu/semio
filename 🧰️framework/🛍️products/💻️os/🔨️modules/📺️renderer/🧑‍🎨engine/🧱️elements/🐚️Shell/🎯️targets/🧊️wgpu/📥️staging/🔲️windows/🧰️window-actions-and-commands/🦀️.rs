//! 🔲️ `shell-windows` staging of `window-actions-and-commands`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ActionPanelAndUtilities
//#region 🎬️WindowActionsAndSearchPanes

impl WindowState {
    /// 🎬️ Whether this window carries React's `engagement` PROP — `windowEngagementToSpec`'s own
    /// `hasContent`: at least one option, a `control`, a `controls` row or a status line
    /// (`🛠️ShellHelpers/🟦️.tsx:1852`). An engagement carrying only an INPUT is a search spec and no
    /// engagement spec at all, which is why the two panes mount independently.
    pub fn window_has_engagement_spec(&self, window_id: &str) -> bool {
        self.window_engagements.get(window_id).is_some_and(|engagement| {
            engagement.options.as_ref().is_some_and(|options| !options.is_empty())
                || engagement.control.is_some()
                || engagement.controls.as_ref().is_some_and(|controls| !controls.is_empty())
                || engagement.status.as_ref().is_some_and(|status| !status.is_empty())
        })
    }

    /// 🔎️ Whether this window carries React's `search` PROP — `windowEngagementToSearchSpec`'s own
    /// `hasContent`: a typed input OR at least one autocomplete possible (`🛠️ShellHelpers/🟦️.tsx:1874`).
    /// The BODY still needs the input (React's `Search` returns `null` without one); the PANE mounts
    /// either way, which is why this is a separate question from [`Self::build_window_search_ui`].
    pub fn window_interaction_input(&self, window_id: &str, catalogue: bool) -> bool {
        catalogue && self.window_engagements.get(window_id).is_some_and(|engagement| engagement.session_active == Some(true))
    }

    pub fn window_has_search_spec(&self, window_id: &str) -> bool {
        self.window_engagements.get(window_id).is_some_and(|engagement| engagement.input.is_some() || engagement.possible_engagements.as_ref().is_some_and(|possibles| !possibles.is_empty()))
    }
}

//#endregion 🎬️WindowActionsAndSearchPanes
impl WindowState {
    // #endregion
    // #region active-utility
    /// 🎚️ Resolves an explicit selection or a toggle against the utility of one pane.
    pub fn resolve_utility_activation<'a>(current: Option<&str>, requested: &'a str, select: bool) -> Option<&'a str> {
        (!requested.is_empty() && (select || current != Some(requested))).then_some(requested)
    }

    /// 🧰️ Applies a user-driven `setActiveUtility`: re-selecting the active utility deactivates it, otherwise
    /// it becomes the active utility for that window instance.
    ///
    /// 🎓️ Advance-by-doing: only the activation branch counts as "the utility was activated" —
    /// see `chrome_tour_note_utility_performed`.
    pub fn toggle_active_utility(&mut self, window_id: &str, utility_id: &str, chrome: &mut ChromeState, docs: &mut DocumentState) {
        let next = Self::resolve_utility_activation(self.active_utility_for_window(window_id), utility_id, false);
        self.set_active_utility(window_id, next, chrome, docs);
    }

    /// 📄 Decode only the page number, preserving arbitrary window names.
    pub fn utility_page_target(id: &str) -> Option<(&str, usize)> {
        let (page, window) = id.strip_prefix("framework.utility.page.")?.split_once('.')?;
        if window.is_empty() || !page.as_bytes().iter().all(u8::is_ascii_digit) {
            return None;
        }
        Some((window, page.parse().ok()?))
    }

    /// ⌨️ Keep focus inside the activated page while leaving other windows alone.
    pub fn focus_utility_page(focus: &mut Option<String>, window: &str, start: usize, first: &str) {
        if focus.as_deref().and_then(Self::utility_page_target) == Some((window, start)) {
            *focus = Some(first.to_owned());
        }
    }

    /// 🏷 Frame a utility control by its window, including names with separators.
    pub fn utility_key(window_id: &str, id: &str) -> String {
        format!("{}:{window_id}{id}", window_id.len())
    }

    /// 🌅️ Resolves the authored initial utility for a newly mounted pane.
    pub fn initial_utility(window_id: &str, kind: &semio_framework::WindowKindDefinition, tool_id: Option<&str>) -> Option<String> {
        semio_framework::resolve_initial_window_utility(semio_framework::InitialWindowUtilityInput {
            window_id, utility_ids: &kind.utilities, initial_utility_id: kind.initial_utility_id.as_ref(),
            active_utility_by_window_id: &HashMap::new(), active_tool_id: tool_id,
        }).ok().and_then(|resolution| resolution.utility_id.map(str::to_owned))
    }

    /// 🧰️ Seeds a pane once, including a pane that starts without a utility.
    pub fn admit_window_utility(&mut self, window_id: &str, initial: impl FnOnce() -> Option<String>) {
        if self.utility_generations.contains_key(window_id) || self.active_utility_by_window.contains_key(window_id) {
            return;
        }
        self.utility_generations.insert(window_id.into(), 0);
        if let Some(id) = initial() {
            self.active_utility_by_window.insert(window_id.into(), id);
        }
    }

    /// 🪟 Keep the view and its active utility local to the program's live panes.
    pub fn project_window_utilities(&self, view_state: &mut ViewModel) {
        view_state.active_utility_by_window_id = view_state.window_instances.iter().filter_map(|window| {
            let utility = self.active_utility_by_window.get(&window.id);
            (utility.is_some() || self.utility_generations.contains_key(&window.id)).then(|| (window.id.clone(), utility.cloned()))
        }).collect();
        view_state.active_utility_id = view_state.window_id.as_deref().and_then(|id| self.active_utility_for_window(id)).map(str::to_owned);
    }

    /// 🔢 Only a changed assignment invalidates a previously rendered utility press.
    pub fn utility_generation(&self, window: &str) -> u64 {
        self.utility_generations.get(window).copied().unwrap_or_default()
    }

    /// 📸 Restore tutorial state without issuing user actions or rolling back input generations.
    pub fn restore_utility_assignments(&mut self, next: &HashMap<String, String>) {
        for (window, current) in &self.active_utility_by_window {
            if next.get(window) != Some(current) {
                *self.utility_generations.entry(window.clone()).or_default() += 1;
            }
        }
        for window in next.keys() {
            if !self.active_utility_by_window.contains_key(window) {
                *self.utility_generations.entry(window.clone()).or_default() += 1;
            }
        }
        self.active_utility_by_window.clone_from(next);
    }

    /// 🎯️ An explicit guest arm is idempotent and only a changed activation advances its tutorial.
    pub fn set_active_utility(&mut self, window_id: &str, utility_id: Option<&str>, chrome: &mut ChromeState, docs: &mut DocumentState) {
        if self.active_utility_for_window(window_id) == utility_id { return; }
        *self.utility_generations.entry(window_id.to_owned()).or_default() += 1;
        if let Some(utility_id) = utility_id { semio_renderer_wgpu_shell_chrome_state::announce_shell(semio_renderer_wgpu_shell_chrome_state::ShellAnnouncement::Utility(utility_id.to_string())); }
        match utility_id {
            Some(utility_id) => {
                self.active_utility_by_window.insert(window_id.into(), utility_id.into());
                docs.chrome_tour_note_utility_performed(utility_id, chrome);
            }
            None => { self.active_utility_by_window.remove(window_id); }
        }
    }

    /// 🧰️ The active utility id for a window instance, if any.
    pub fn active_utility_for_window(&self, window_id: &str) -> Option<&str> {
        self.active_utility_by_window.get(window_id).map(String::as_str)
    }

    /// 🚦️ Whether window-scoped actions stay enabled: `true` when no utility is active or the active utility
    /// declares `allows_actions_while_active` (P5 — replaces the old `UTILITY_ID_PREFIXES` whitelist).
    pub fn actions_enabled_for_window(&self, app: &AppDefinition, window_id: &str) -> bool {
        match self.active_utility_for_window(window_id) {
            None => true,
            Some(utility_id) => app.utilities.iter().find(|utility| utility.id == utility_id).map(|utility| utility.allows_actions_while_active).unwrap_or(true),
        }
    }

    //#region ShellCommandHistory
    /// 📨️ Arms `hostEvent{windowId, kind: blur}` for the pane that lost the activation — React's pane `onBlur` twin — so
    /// the program ends an open gesture there. The first observation of a session seeds the witness without a blur.
    pub fn arm_window_blur_host_event(&mut self, settle: &mut SettleState, plugins: &PluginState, docs: &DocumentState) {
        let Some(instance_id) = docs.session.as_ref().map(|session| session.instance_id) else {
            return;
        };
        let Some(active) = self.active_window_id.clone().filter(|id| !id.is_empty()) else {
            return;
        };
        let blurred = self.host_event_active_window.replace((instance_id, active.clone())).filter(|(seen, window)| *seen == instance_id && *window != active).map(|(_, window)| window);
        if let (Some(blurred), Some(controller_id)) = (blurred, docs.shell_command_controller_id(plugins)) {
            settle.deferred_actions.push(window_host_event_action(&controller_id, &blurred, semio_framework::HOST_EVENT_KIND_BLUR));
        }
    }
    //#endregion ShellCommandHistory
}

//#endregion ActionPanelAndUtilities

