//! 🌳️ The artifact panel tree law: the rendered body of an editor's artifact panel (the panel tab of kind `FRAMEWORK_PANEL_TAB_ARTIFACT_ID`) is one `tree` holding only `treeSection`/`treeItem` entity rows, whose activation is a view or interaction verb of the app's definition addressed with entity arguments. See [`super`].

use super::*;
use std::collections::BTreeMap;

/// 🔤️ The stable wire name of one action kind.
fn artifact_panel_kind_name(kind: ActionKind) -> &'static str {
    match kind {
        ActionKind::Mutation => "mutation",
        ActionKind::View => "view",
        ActionKind::History => "history",
        ActionKind::Clipboard => "clipboard",
        ActionKind::Shell => "shell",
        ActionKind::Interaction => "interaction",
    }
}

/// 📜️ Every verb the app definition declares (app roster, window kinds and framework-injected interaction verbs) with its kind.
pub fn artifact_panel_verbs(definition: &semio_framework::AppDefinition) -> BTreeMap<String, ActionKind> {
    let injected = semio_framework::interaction_action_definitions(definition);
    definition.actions.iter().chain(definition.window_kinds.iter().flat_map(|window| window.actions.iter())).chain(injected.iter()).map(|action| (action.id.clone(), action.kind)).collect()
}

/// 🔖️ The body keys of every panel tab of kind `FRAMEWORK_PANEL_TAB_ARTIFACT_ID`, branches walked.
pub fn artifact_panel_body_keys(definition: &semio_framework::AppDefinition) -> Vec<String> {
    fn walk(tab: &semio_framework::PanelTabDefinition, out: &mut Vec<String>) {
        if matches!(&tab.kind, semio_framework::PanelTabKind::App(id) if id.as_str() == semio_ui_layout::layout::FRAMEWORK_PANEL_TAB_ARTIFACT_ID) {
            out.extend(tab.body_key.iter().cloned());
        }
        tab.children.iter().for_each(|child| walk(child, out));
    }
    let mut out = Vec::new();
    definition.panel_tabs.iter().for_each(|tab| walk(tab, &mut out));
    out
}

fn artifact_panel_has_entity_args(args: &serde_json::Value) -> bool {
    match args {
        serde_json::Value::Object(map) => !map.is_empty(),
        serde_json::Value::Array(items) => !items.is_empty(),
        serde_json::Value::Null => false,
        _ => true,
    }
}

/// ⚖️ Every breach of the artifact panel tree law in one projected body (`path: rule: detail`, document order): the root is a `tree`, every descendant a `treeSection`/`treeItem`, every row activation resolves in `verbs` to a view or interaction verb and carries entity arguments.
pub fn artifact_panel_tree_findings(projection: &serde_json::Value, verbs: &BTreeMap<String, ActionKind>) -> Vec<String> {
    let mut findings = Vec::new();
    let root_type = projection["component"]["type"].as_str().unwrap_or("");
    if root_type != "tree" {
        findings.push(format!("{}: root-not-tree: the body root is {root_type:?}", projection["key"].as_str().unwrap_or("")));
    }
    let mut stack = vec![(projection, projection["key"].as_str().unwrap_or("").to_string(), true)];
    while let Some((node, path, is_root)) = stack.pop() {
        let kind = node["component"]["type"].as_str().unwrap_or("");
        if !is_root && !matches!(kind, "treeSection" | "treeItem") {
            findings.push(format!("{path}: foreign-component: {kind:?} is not a tree row"));
        }
        if kind == "treeItem" {
            let target = &node["component"]["target"];
            if let Some(verb) = target["activation"].as_str() {
                match verbs.get(verb) {
                    None => findings.push(format!("{path}: activation-unresolved: {verb:?} is not declared by the app definition")),
                    Some(ActionKind::View | ActionKind::Interaction) => {}
                    Some(other) => findings.push(format!("{path}: activation-kind: {verb:?} is a {} verb", artifact_panel_kind_name(*other))),
                }
                if !artifact_panel_has_entity_args(&target["args"]) {
                    findings.push(format!("{path}: activation-without-entity-args: {verb:?} fires without entity arguments"));
                }
            }
        }
        for child in node["children"].as_array().into_iter().flatten().rev() {
            stack.push((child, format!("{path}/{}", child["key"].as_str().unwrap_or("")), false));
        }
    }
    findings
}

/// ‼️ LAW over an explicit verb table: panics listing every breach of [`artifact_panel_tree_findings`].
pub fn assert_artifact_panel_tree_over(verbs: &BTreeMap<String, ActionKind>, projection: &str) {
    let tree: serde_json::Value = serde_json::from_str(projection).unwrap_or_else(|error| panic!("artifact panel tree: the rendered body is not a projection: {error}"));
    let findings = artifact_panel_tree_findings(&tree, verbs);
    assert!(findings.is_empty(), "artifact panel tree: the artifact panel holds only the artifact tree, but:\n{}", findings.join("\n"));
}

/// ‼️ LAW: the rendered `projection` of an editor's artifact panel body is judged against `definition`: a `tree` of only `treeSection`/`treeItem` rows, each activation a view or interaction verb of the definition with entity arguments, never a mutation, shell, history or clipboard verb nor an undeclared (command) one.
pub fn assert_artifact_panel_tree(definition: &semio_framework::AppDefinition, projection: &str) {
    assert_artifact_panel_tree_over(&artifact_panel_verbs(definition), projection);
}

/// 🪝️ The automatic gate of every fixture render: when `body_key` is the artifact panel body of the app's own definition, `projection` must satisfy [`assert_artifact_panel_tree`].
pub fn gate_artifact_panel_render(definition: Option<&semio_framework::AppDefinition>, body_key: &str, projection: &str) {
    if let Some(definition) = definition.filter(|definition| artifact_panel_body_keys(definition).iter().any(|key| key == body_key)) {
        assert_artifact_panel_tree(definition, projection);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(name: &str) -> ActionKind {
        match name {
            "mutation" => ActionKind::Mutation,
            "view" => ActionKind::View,
            "history" => ActionKind::History,
            "clipboard" => ActionKind::Clipboard,
            "shell" => ActionKind::Shell,
            "interaction" => ActionKind::Interaction,
            other => panic!("unknown kind {other}"),
        }
    }

    fn corpus() -> serde_json::Value {
        serde_json::from_str(include_str!("🔣️.json")).expect("the artifact panel tree corpus parses")
    }

    fn verbs_of(case: &serde_json::Value) -> BTreeMap<String, ActionKind> {
        case["verbs"].as_object().into_iter().flatten().map(|(verb, name)| (verb.clone(), kind(name.as_str().unwrap()))).collect()
    }

    /// 🧪️ Every corpus case yields exactly its expected findings, and a passing case asserts clean.
    #[test]
    fn corpus_cases_yield_exactly_their_findings() {
        for case in corpus()["cases"].as_array().unwrap() {
            let findings = artifact_panel_tree_findings(&case["tree"], &verbs_of(case));
            let expected: Vec<String> = case["findings"].as_array().unwrap().iter().map(|finding| finding.as_str().unwrap().to_string()).collect();
            assert_eq!(findings, expected, "case {}", case["id"]);
        }
    }

    /// 🧪️ NEGATIVE: the assertion itself fails on a planted mutating row, naming the row and the verb.
    #[test]
    fn the_assertion_fails_on_a_planted_mutating_row() {
        let case = corpus()["cases"].as_array().unwrap().iter().find(|case| case["id"] == "mutating-row-behind-an-entity-target").cloned().unwrap();
        let outcome = std::panic::catch_unwind(|| assert_artifact_panel_tree_over(&verbs_of(&case), &case["tree"].to_string()));
        let message = *outcome.expect_err("a planted mutating row must fail the law").downcast::<String>().unwrap();
        assert!(message.contains("activation-kind") && message.contains("addBlock") && message.contains("add-row"), "{message}");
    }

    /// 🧪️ POSITIVE: the passing corpus cases assert clean.
    #[test]
    fn passing_cases_assert_clean() {
        for case in corpus()["cases"].as_array().unwrap().iter().filter(|case| case["findings"].as_array().unwrap().is_empty()) {
            assert_artifact_panel_tree_over(&verbs_of(case), &case["tree"].to_string());
        }
    }
}
