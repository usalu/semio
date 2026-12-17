use super::*;
use semio_framework::{GranularityDefinition, HierarchyProvider, HoverSpec, MergeMode, SelectionMethod, SelectionMode, SelectionSpec};
use serde_json::Value;

const FIXTURE: &str = include_str!("../../../../../../🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🧭️app-scopes.json");

fn ids(case: &Value, key: &str) -> Vec<String> {
    case[key].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect()
}

fn tool(id: &str) -> ToolDefinition {
    ToolDefinition { id: id.into(), label: LocalizedLabel::data(id), icon_id: "pen-tool".into(), keys: None, run: None }
}

fn interaction(id: &str) -> InteractionDefinition {
    InteractionDefinition {
        id: id.into(),
        label: LocalizedLabel::data(id),
        granularities: vec![GranularityDefinition { id: "item".into(), label: LocalizedLabel::data("Item"), icon_id: "circle".into() }],
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec::default(),
        selection: SelectionSpec { modes: vec![SelectionMode::Single], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: false, broadcast: true },
    }
}

fn owner(value: &Value) -> InteractionOwner {
    let id = value["id"].as_str().unwrap().to_string();
    if value["kind"] == "tool" { InteractionOwner::Tool(id) } else { InteractionOwner::Utility(id) }
}

fn slot(value: &Value) -> PanelSlot {
    if value["kind"] == "tool" { PanelSlot::Tool(value["id"].as_str().unwrap().to_string()) } else { PanelSlot::Status }
}

async fn authored(case: &Value) -> AppBuilder {
    let dialect = ArtifactDialect { artifact_kind: "s.test.scope-rejection".into(), standard: "1".into(), subset: "*".into() };
    let mut app = AppBuilder::new(surface_app_id(&dialect, AppRole::Editor), LocalizedLabel::data("Scopes"))
        .await
        .document(["semio", "scopes"])
        .mode("edit", LocalizedLabel::data("Edit"), "pencil")
        .await
        .window_kind("main", LocalizedLabel::data("Main"), "scopes.main", SurfaceKind::Canvas2d, IconName::AppWindow)
        .await;
    for id in ids(case, "tools") { app = app.tool(tool(&id)).await }
    for id in ids(case, "ambientTools") { app = app.ambient_tool(tool(&id)).await }
    for id in ids(case, "utilities") { app = app.utility(UtilityDefinition::new(id.as_str(), LocalizedLabel::data(&id), "hand")).await }
    for id in ids(case, "interactions") { app = app.interaction(interaction(&id)).await }
    for panel in case["panels"].as_array().unwrap() { app = app.panel_tab(panel["id"].as_str().unwrap(), LocalizedLabel::data("Panel"), PanelGroup::Workbench, panel["bodyKey"].as_str().unwrap()).await }
    for entry in case["interactionOwners"].as_array().unwrap() { app = app.interaction_owner(entry["interactionId"].as_str().unwrap(), owner(&entry["owner"])).await }
    for entry in case["panelSlots"].as_array().unwrap() { app = app.panel_slot(entry["panelTabId"].as_str().unwrap(), slot(&entry["slot"])).await }
    app
}

#[semio_framework_async_macros::async_test]
async fn the_builder_rejects_exactly_the_dangling_and_duplicate_scope_cases_of_the_shared_fixture() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let mut rejected = 0;
    for case in fixture["cases"].as_array().unwrap() {
        let mut violations = ids(case, "violations");
        violations.sort();
        let broken = violations.iter().find(|violation| BUILDER_SCOPE_CODES.iter().any(|code| violation.starts_with(&format!("{code}:"))));
        let outcome = authored(case).await.try_build_definition();
        match (broken, outcome) {
            (Some(violation), Err(failure)) => {
                rejected += 1;
                assert!(failure.message.ends_with(violation.as_str()), "{}: {}", case["name"], failure.message);
            }
            (Some(violation), Ok(_)) => panic!("{}: the builder accepted {violation}", case["name"]),
            (None, Err(failure)) => assert!(!BUILDER_SCOPE_CODES.iter().any(|code| failure.message.contains(code)), "{}: {}", case["name"], failure.message),
            (None, Ok(_)) => {}
        }
    }
    assert!(rejected >= 5, "the fixture keeps dangling, duplicate and colliding scope cases");
}
