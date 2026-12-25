//! 🧭️ App scopes of the window model: which app-wide Tool owns an interaction domain's selection, which Tool or status surface a panel tab belongs to, and the always-on Tools no mode lists. See [`super`].

use super::*;
use std::fmt::Formatter;

// #region 🛂️Manifest
//#region 🔖️Scopes
/// 👑️ The slot that owns one interaction domain: its selection is app-wide state every window referencing the domain shares, so exactly one Tool produces it, or one window-specific Utility.
/// `InteractionSpec.broadcast` is a different axis: it decides whether peers see the selection as presence, never which windows share it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase", tag = "kind", content = "id")]
#[value(rename_all = "camelCase", tag = "kind", content = "id")]
pub enum InteractionOwner {
    /// 🛠️ An app-wide Tool, an exclusive mode tool or an ambient tool.
    Tool(String),
    /// 🪛️ A window-specific Utility.
    Utility(String),
}

/// 🔗️ Declares the owner slot of one interaction domain.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct InteractionOwnerDefinition {
    pub interaction_id: String,
    pub owner: InteractionOwner,
}

/// 🗂️ The slot a custom panel tab belongs to: the UI of one app-wide Tool, or the app-wide shell status surface (operation progress and cancellation).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase", tag = "kind", content = "id")]
#[value(rename_all = "camelCase", tag = "kind", content = "id")]
pub enum PanelSlot {
    /// 🛠️ Hosts the UI of this app-wide Tool.
    Tool(String),
    /// 📶️ App-wide shell status: operation progress and cancellation.
    Status,
}

/// 🔗️ Declares the slot of one custom panel tab.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct PanelSlotDefinition {
    pub panel_tab_id: String,
    pub slot: PanelSlot,
}

/// 🧭️ The scope declarations of one app. `ambient_tools` are app-wide Tools that are always on and listed by no mode, so they never appear in a toolbar; mode tools stay in `AppDefinition.tools`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppScopes {
    #[serde(default)]
    #[value(default)]
    pub ambient_tools: Vec<ToolDefinition>,
    #[serde(default)]
    #[value(default)]
    pub interaction_owners: Vec<InteractionOwnerDefinition>,
    #[serde(default)]
    #[value(default)]
    pub panel_slots: Vec<PanelSlotDefinition>,
    /// 🗂️ Whether the windows' Actions panels show the grouped catalogue the app publishes as a window measure
    /// (`CATALOGUE_MEASURE_ID`) instead of the declared action roster.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub window_catalogue: bool,
}

impl AppScopes {
    /// 🫙️ True while the app declares no scope at all.
    pub fn is_empty(&self) -> bool {
        self.ambient_tools.is_empty() && self.interaction_owners.is_empty() && self.panel_slots.is_empty() && !self.window_catalogue
    }
}

/// 🚨️ One broken scope declaration: a stable machine code and the offending id.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScopeViolation {
    pub code: &'static str,
    pub subject: String,
}

impl std::fmt::Display for ScopeViolation {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}:{}", self.code, self.subject)
    }
}

/// 🧱️ Body keys with this prefix are rendered by the framework itself and need no app slot.
pub const FRAMEWORK_BODY_KEY_PREFIX: &str = "framework.body.";

impl AppDefinition {
    /// 🔎️ Every taxonomy gap of this definition: an interaction without exactly one owner, a custom panel tab without exactly one slot, a dangling reference, or an ambient tool that owns and hosts nothing.
    pub fn scope_violations(&self) -> Vec<ScopeViolation> {
        let mut found = Vec::new();
        let mut add = |code: &'static str, subject: &str| found.push(ScopeViolation { code, subject: subject.to_string() });
        let mode_tools: std::collections::BTreeSet<&str> = self.tools.iter().map(|tool| tool.id.as_str()).collect();
        let ambient: std::collections::BTreeSet<&str> = self.scopes.ambient_tools.iter().map(|tool| tool.id.as_str()).collect();
        let utilities: std::collections::BTreeSet<&str> = self.utilities.iter().map(|utility| utility.id.as_str()).collect();
        let interactions: std::collections::BTreeSet<&str> = self.interactions.iter().map(|interaction| interaction.id.as_str()).collect();
        let mut panels = BTreeMap::new();
        fn collect<'a>(tabs: &'a [PanelTabDefinition], into: &mut BTreeMap<&'a str, bool>) {
            for tab in tabs {
                if matches!(tab.kind, PanelTabKind::App(_)) {
                    let framework_rendered = tab.body_key.as_deref().is_some_and(|key| key.starts_with(FRAMEWORK_BODY_KEY_PREFIX));
                    into.insert(tab.id(), !framework_rendered && tab.body_key.is_some());
                }
                collect(&tab.children, into);
            }
        }
        collect(&self.panel_tabs, &mut panels);
        for tool in &self.scopes.ambient_tools {
            if mode_tools.contains(tool.id.as_str()) || utilities.contains(tool.id.as_str()) {
                add("ambient-tool-collides", &tool.id);
            }
        }
        if ambient.len() != self.scopes.ambient_tools.len() {
            add("ambient-tool-duplicate", &self.id);
        }
        let mut owned = BTreeMap::<&str, usize>::new();
        let mut used_tools = std::collections::BTreeSet::new();
        for entry in &self.scopes.interaction_owners {
            *owned.entry(entry.interaction_id.as_str()).or_default() += 1;
            if !interactions.contains(entry.interaction_id.as_str()) {
                add("interaction-owner-dangling", &entry.interaction_id);
            }
            match &entry.owner {
                InteractionOwner::Tool(id) if mode_tools.contains(id.as_str()) || ambient.contains(id.as_str()) => {
                    used_tools.insert(id.as_str());
                }
                InteractionOwner::Tool(id) => add("interaction-owner-tool-missing", id),
                InteractionOwner::Utility(id) if utilities.contains(id.as_str()) => {}
                InteractionOwner::Utility(id) => add("interaction-owner-utility-missing", id),
            }
        }
        for interaction in &interactions {
            match owned.get(interaction).copied().unwrap_or(0) {
                0 => add("interaction-unowned", interaction),
                1 => {}
                _ => add("interaction-owner-duplicate", interaction),
            }
        }
        let mut slotted = BTreeMap::<&str, usize>::new();
        for entry in &self.scopes.panel_slots {
            *slotted.entry(entry.panel_tab_id.as_str()).or_default() += 1;
            if !panels.contains_key(entry.panel_tab_id.as_str()) {
                add("panel-slot-dangling", &entry.panel_tab_id);
            }
            if let PanelSlot::Tool(id) = &entry.slot {
                if mode_tools.contains(id.as_str()) || ambient.contains(id.as_str()) {
                    used_tools.insert(id.as_str());
                } else {
                    add("panel-slot-tool-missing", id);
                }
            }
        }
        for (panel, rendered_by_app) in &panels {
            match slotted.get(panel).copied().unwrap_or(0) {
                0 if *rendered_by_app => add("panel-unslotted", panel),
                0 | 1 => {}
                _ => add("panel-slot-duplicate", panel),
            }
        }
        for tool in &self.scopes.ambient_tools {
            if !used_tools.contains(tool.id.as_str()) {
                add("ambient-tool-unused", &tool.id);
            }
        }
        found.sort();
        found
    }
}
//#endregion 🔖️Scopes
// #endregion 🛂️Manifest
