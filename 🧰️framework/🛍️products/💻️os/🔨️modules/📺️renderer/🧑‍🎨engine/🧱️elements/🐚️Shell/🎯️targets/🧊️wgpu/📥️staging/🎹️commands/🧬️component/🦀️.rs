//! 🎹️ `shell-commands` component structs: `CommandState` (RENDERER-WP4 step T1).
//!
//! Fields are cut from the former `ShellState` in declaration order and keep their names.

use super::*;

/// 🪪️ A mounted app instance owns its app, plugin and mode command drafts.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CommandDraftOwner {
    pub plugin_id: String,
    pub app_id: String,
    pub instance_id: u32,
}

impl From<&semio_renderer_wgpu_shell_prefs::ActiveSession> for CommandDraftOwner {
    fn from(session: &semio_renderer_wgpu_shell_prefs::ActiveSession) -> Self {
        Self { plugin_id: session.plugin_id.clone(), app_id: session.app.id.clone(), instance_id: session.instance_id }
    }
}

#[derive(Default)]
pub struct CommandDraft {
    expanded: Option<String>,
    arguments: HashMap<String, serde_json::Map<String, Value>>,
}

#[derive(Default)]
pub struct ParkedCommandDrafts {
    owner: Option<CommandDraftOwner>,
    generation: u64,
    apps: HashMap<CommandDraftOwner, CommandDraft>,
}

impl ParkedCommandDrafts {
    /// 🎫️ The generation of controls rendered for the visible draft.
    pub fn generation(&self) -> String {
        self.generation.to_string()
    }

    /// 🛡️ Only the generation that rendered the app command can change its draft.
    pub fn admits(&self, key: &str, generation: Option<&str>) -> bool {
        key.starts_with("os:") || (self.owner.is_some() && generation == Some(self.generation().as_str()))
    }

    /// 🪪️ Captures the owner of the command being dispatched.
    pub fn owner(&self) -> Option<CommandDraftOwner> {
        self.owner.clone()
    }

    /// 🪞️ Whether the projected draft belongs to this observer's app.
    pub fn projects(&self, session: Option<&semio_renderer_wgpu_shell_prefs::ActiveSession>) -> bool {
        self.owner == session.map(CommandDraftOwner::from)
    }

    /// 🗄️ Parks the outgoing draft and restores the incoming one. OS commands follow the shell.
    pub fn reconcile(&mut self, next: Option<CommandDraftOwner>, live: &[CommandDraftOwner], expanded: &mut Option<String>, arguments: &mut HashMap<String, serde_json::Map<String, Value>>) {
        self.apps.retain(|owner, _| live.contains(owner));
        if self.owner == next { return; }
        let shell_expanded = expanded.as_deref().is_some_and(|key| key.starts_with("os:"));
        let previous_expanded = if shell_expanded { None } else { expanded.take() };
        let previous_arguments = arguments.extract_if(|key, _| !key.starts_with("os:")).collect();
        if let Some(owner) = self.owner.take().filter(|owner| live.contains(owner)) {
            self.apps.insert(owner, CommandDraft { expanded: previous_expanded, arguments: previous_arguments });
        }
        if let Some(draft) = next.as_ref().and_then(|owner| self.apps.remove(owner)) {
            if !shell_expanded { *expanded = draft.expanded; }
            arguments.extend(draft.arguments);
        }
        self.generation = self.generation.checked_add(1).expect("command draft generations are never reused");
        self.owner = next;
    }
}

/// 🎹️ `CommandState`: search and find palette state and staged command arguments.
///
/// Fields keep the names they had on the former `ShellState`; the composer owns one value of this struct as `commands`.
pub struct CommandState {
    pub search_open: bool,
    pub find_open: bool,
    pub search_query: String,
    pub search_selected: usize,
    pub find_query: String,
    pub find_items: ShellFindItems,
    pub find_selected: usize,
    /// 📝️ Staged action argument values grouped by window and then action — edits buffer here
    /// and never dispatch until Execute (Architecture Decision 8, P2).
    pub staged_action_args: HashMap<String, HashMap<String, serde_json::Map<String, Value>>>,
    /// 🎛️ The command whose staged form the Commands panel should show expanded — the twin of
    /// React's `SET_COMMAND_EXPANDED`, set when an arg-carrying command is picked from the palette
    /// (`command-form:` in `activate_search_item`). Keyed by `command_address_stable_key`.
    pub expanded_command_id: Option<String>,
    /// 📝️ Staged command argument values keyed by `command_address_stable_key` — the twin of
    /// React's `STAGE_COMMAND_ARG`/`RESET_COMMAND_ARGS` buffer, which Execute reads and nothing else
    /// dispatches from.
    pub staged_command_args: HashMap<String, serde_json::Map<String, Value>>,
    pub parked_command_drafts: ParkedCommandDrafts,
    /// 🔎️ Per-window possibles-chevron state — React's `Search` `possiblesExpanded`
    /// (`🖱️ui/🎯️targets/⚛️react/🟦️.tsx:10771`), so absent = collapsed.
    pub search_possibles_open: HashMap<String, bool>,
    /// 🔦️ Per-window keyboard selection, scoped to the current query.
    pub search_highlight: HashMap<String, SearchChoice>,
}

impl CommandState {
    /// 🏁️ Clears the completed draft even when command dispatch switched the visible program.
    pub fn finish_command_draft(&mut self, dispatched: Option<CommandDraftOwner>, key: &str) {
        if key.starts_with("os:") || dispatched == self.parked_command_drafts.owner {
            self.staged_command_args.remove(key);
            if self.expanded_command_id.as_deref() == Some(key) {
                self.expanded_command_id = None;
            }
        } else if let Some(draft) = dispatched.as_ref().and_then(|owner| self.parked_command_drafts.apps.get_mut(owner)) {
            draft.arguments.remove(key);
            if draft.expanded.as_deref() == Some(key) {
                draft.expanded = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_drafts_park_by_instance_and_revoke_old_form_controls() {
        let fixture: Value = serde_json::from_str(include_str!("../../../../../../🏛️ShellHost/📸️present-values/🧪️tests/🧩️component/owners.json")).unwrap();
        let owner = |id: &str| {
            let item = fixture["spawned"].as_array().unwrap().iter().find(|row| row["id"] == id).unwrap_or(&fixture["primary"]);
            CommandDraftOwner {
                plugin_id: item["pluginId"].as_str().unwrap().into(),
                app_id: item["appId"].as_str().unwrap().into(),
                instance_id: item["instanceId"].as_u64().unwrap() as u32,
            }
        };
        let mut registry = ParkedCommandDrafts::default();
        let mut expanded = None;
        let mut arguments = HashMap::from([("os:preferences".into(), serde_json::Map::from_iter([("scale".into(), Value::from(2))]))]);
        let key = "app:draw:edit:resize";
        let live = [owner("root"), owner("one"), owner("other")];
        let mut previous_generation = None;
        for row in fixture["next"].as_array().unwrap() {
            let next = owner(row["active"].as_str().unwrap());
            let active: Vec<_> = live.iter().filter(|candidate| row["retire"].as_str().is_none_or(|id| **candidate != owner(id))).cloned().collect();
            registry.reconcile(Some(next), &active, &mut expanded, &mut arguments);
            if let Some(previous) = previous_generation.as_deref() {
                assert!(!registry.admits(key, Some(previous)));
            }
            let generation = registry.generation();
            assert!(registry.admits(key, Some(&generation)));
            assert!(registry.admits("os:preferences", None));
            let expected = row["typed"].as_u64().or_else(|| row["expected"].as_u64());
            if let Some(width) = row["typed"].as_u64() {
                expanded = Some(key.into());
                arguments.entry(key.into()).or_default().insert("width".into(), Value::from(width));
            }
            assert_eq!(arguments.get(key).and_then(|draft| draft["width"].as_u64()), expected);
            assert_eq!(expanded.as_deref(), expected.map(|_| key));
            assert_eq!(arguments["os:preferences"]["scale"], 2);
            previous_generation = Some(generation);
        }
    }
}
