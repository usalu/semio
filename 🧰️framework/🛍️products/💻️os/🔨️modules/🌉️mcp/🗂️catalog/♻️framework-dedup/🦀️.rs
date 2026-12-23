//! ♻️ Framework dedup of the catalog: the framework-injected shell actions, the app action verbs and the framework capability definitions. See [`super`].

use super::*;

//#region 🔖️FrameworkDedup
/// 🕹️ The 6 framework-injected action ids that carry `ActionKind::View`/`🐚️Shell` (not
/// `History`/`Clipboard`/`Interaction`, which are already unambiguous by kind) — see
/// `🛂️manifest/🦀️.rs` `history_action_definitions`/`clipboard_command_definitions`/
/// `set_active_utility_action_definition`/etc.'s own doc comments for the full auto-injection story.
const FRAMEWORK_VIEW_SHELL_ACTION_IDS: [&str; 6] = ["setActiveUtility", "setActiveTool", "startIntroduction", "setHistoryCommandFilter", "noteShellCommand", manifest::NODE_GRAPH_FIT_ACTION_ID];

/// 🕹️ Whether `action` is one of the 21 framework-auto-injected ids (`📓️luna-actions-audit.md` §1) —
/// these are walked ONCE per distinct id across every app (see `framework_capabilities`) rather than
/// once per plugin/app declaration, so they compile into `framework.*`, never `<plugin>.<app>.*`.
pub(super) fn is_framework_injected_action(action: &manifest::ActionDefinition) -> bool {
    matches!(action.kind, manifest::ActionKind::History | manifest::ActionKind::Clipboard | manifest::ActionKind::Interaction) || FRAMEWORK_VIEW_SHELL_ACTION_IDS.contains(&action.id.as_str())
}

/// 🧰️ Every framework-injected command, walked once under `framework.*`: the document transfer pair and the natural file Save/Open pair.
pub(super) fn framework_command_definitions() -> Vec<manifest::CommandDefinition> {
    manifest::document_transfer_command_definitions().into_iter().chain(manifest::natural_file_command_definitions(Vec::new())).chain(manifest::history_command_definitions()).chain(manifest::clipboard_command_definitions()).collect()
}

/// 🪪️ Whether `command` is a framework-injected command (the document transfer pair) — walked once under `framework.*`, never per app.
pub(super) fn is_framework_injected_command(command: &manifest::CommandDefinition) -> bool {
    framework_command_definitions().iter().any(|framework| framework.id == command.id)
}

/// 🎬️ One entry per distinct verb an app declares across all of its window kinds, in declaration [Design notes](README.md#source-notes-19).
pub(super) fn app_action_verbs(app: &manifest::AppDefinition) -> Result<Vec<(&manifest::ActionDefinition, &str)>, CatalogError> {
    let mut verbs: Vec<(&manifest::ActionDefinition, &str)> = Vec::new();
    let mut seen: BTreeMap<&str, &manifest::ActionDefinition> = BTreeMap::new();
    for window_kind in app.window_kinds.iter() {
        for action in &window_kind.actions {
            match seen.get(action.id.as_str()) {
                Some(declared) if *declared == action => continue,
                Some(_) => return Err(CatalogError::DuplicateCapabilityId(format!("{}.{}", app.id, action.id))),
                None => {
                    seen.insert(action.id.as_str(), action);
                    verbs.push((action, window_kind.id.as_str()));
                }
            }
        }
    }
    for action in &app.actions {
        if seen.contains_key(action.id.as_str()) {
            continue;
        }
        seen.insert(action.id.as_str(), action);
        verbs.push((action, "*"));
    }
    Ok(verbs)
}

/// 🧰️ The framework-injected actions one app receives — the framework's own definitions and the actions of every
/// framework reserved contribution, never the copies a descriptor serialized, so a gateway built from this tree
/// publishes this tree's text.
pub(super) fn framework_action_definitions(app: &manifest::AppDefinition) -> Vec<manifest::ActionDefinition> {
    let mut actions = manifest::history_action_definitions();
    actions.extend(manifest::reserved_app_actions(&semio_framework::FRAMEWORK_RESERVED_CONTRIBUTIONS));
    actions.extend(manifest::interaction_action_definitions(app));
    actions.extend(manifest::reserved_window_actions(&semio_framework::FRAMEWORK_RESERVED_CONTRIBUTIONS, app));
    actions.push(manifest::set_history_command_filter_action_definition());
    actions.push(manifest::note_shell_command_action_definition());
    if app.window_kinds.iter().any(|window| window.actions.iter().any(|action| action.id == manifest::NODE_GRAPH_VIEWPORT_ACTION_ID)) {
        actions.push(manifest::node_graph_fit_action_definition());
    }
    if !app.utilities.is_empty() {
        actions.push(manifest::set_active_utility_action_definition());
    }
    if !app.tools.is_empty() {
        actions.push(manifest::set_active_tool_action_definition());
    }
    if app.introduction.is_some() {
        actions.push(semio_framework_onboarding::start_introduction_action_definition());
    }
    actions
}

/// 🕹️ Every framework-injected action reachable from `apps`, deduped by id (first occurrence wins —
/// every app resolves the identical `ActionDefinition` for a given framework id, since none of these
/// take app-specific data into their manifest shape) — compiled into `framework.<action.id>`
/// capabilities owned by `CapabilityOwner::Framework`.
pub(super) fn framework_capabilities(apps: &[&manifest::AppDefinition], locale: Locale, terminology: Terminology) -> BTreeMap<String, CapabilityDefinition> {
    let mut map = BTreeMap::new();
    for app in apps {
        for action in framework_action_definitions(app) {
            let id = format!("framework.{}", action.id);
            map.entry(id.clone()).or_insert_with(|| {
                let mut capability = capability_from_action(
                    &id,
                    CapabilityOwner::Framework,
                    None,
                    &action,
                    CapabilitySource::Action { plugin_id: "framework".into(), app_id: "framework".into(), window_kind_id: "*".into(), action_id: action.id.clone() },
                    locale,
                    terminology,
                );
                let requirement = if matches!(locale, Locale::De) { "Wirkt auf genau ein Artefakt: bei action_prepare `target.artifactRef` angeben." } else { "Runs on one artifact: pass `target.artifactRef` with action_prepare." };
                capability.description = if capability.description.is_empty() { requirement.to_string() } else { format!("{} {requirement}", capability.description) };
                capability
            });
        }
    }
    for command in framework_command_definitions() {
        let id = format!("framework.{}", command.id);
        map.entry(id.clone()).or_insert_with(|| {
            let source = CapabilitySource::Command { plugin_id: None, app_id: None, mode_id: None, command_id: command.id.clone() };
            let mut capability = capability_from_command(&id, CapabilityOwner::Framework, None, &command, source, locale, terminology);
            let requirement = if matches!(locale, Locale::De) { "Wirkt auf genau ein Artefakt: bei action_prepare `target.artifactRef` angeben." } else { "Runs on one artifact: pass `target.artifactRef` with action_prepare." };
            capability.description = if capability.description.is_empty() { requirement.to_string() } else { format!("{} {requirement}", capability.description) };
            capability
        });
    }
    for command in manifest::clipboard_command_definitions() {
        if let Some(capability) = map.get_mut(&format!("framework.{}", command.id)) {
            carry_clipboard_payload(capability, &command.id, locale);
        }
    }
    map
}

/// 📋️ The typed clipboard payload a `copy` or `cut` answers and a `paste` takes — the one schema of both directions.
pub const CLIPBOARD_FRAGMENT_SCHEMA: &str = include_str!("../../../../../../🔨️modules/🎠️kernel/📋️clipboard/🧬️schema/📋️fragment/🔣️.json");

/// 📋️ Publishes a clipboard verb as the agent runs it: the fragment travels in the call, never through a person's
/// clipboard, so the verb needs the document scope of what it does instead of `shell.clipboard`.
fn carry_clipboard_payload(capability: &mut CapabilityDefinition, verb: &str, locale: Locale) {
    let fragment: serde_json::Value = serde_json::from_str(CLIPBOARD_FRAGMENT_SCHEMA).expect("the clipboard fragment schema is JSON");
    capability.policy.scopes = vec![kernel::CapabilityId(if verb == "copy" { "artifacts.read" } else { "artifacts.write" }.into())];
    if verb == "paste" {
        capability.input_schema["properties"]["fragment"] = fragment;
        capability.input_schema["required"] = serde_json::json!(["fragment"]);
    } else {
        capability.output_schema["properties"] = serde_json::json!({ "clipboard": fragment });
    }
    let payload = match (verb == "paste", matches!(locale, Locale::De)) {
        (false, false) => "Answers the copied fragment as `clipboard` in the result; no person's clipboard is read or written.",
        (false, true) => "Liefert den kopierten Ausschnitt als `clipboard` im Ergebnis; keine Zwischenablage einer Person wird gelesen oder geschrieben.",
        (true, false) => "Pass the fragment a copy or cut answered as `fragment`; no person's clipboard is read or written.",
        (true, true) => "Den von Kopieren oder Ausschneiden gelieferten Ausschnitt als `fragment` übergeben; keine Zwischenablage einer Person wird gelesen oder geschrieben.",
    };
    capability.description = format!("{} {payload}", capability.description);
}
//#endregion 🔖️FrameworkDedup
