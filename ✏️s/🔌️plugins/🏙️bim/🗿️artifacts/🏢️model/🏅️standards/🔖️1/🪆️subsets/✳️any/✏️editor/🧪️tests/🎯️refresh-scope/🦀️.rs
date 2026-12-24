//! 🎯️ Refresh scopes of the mounted BIM editor over the command table of `🗂️fixtures`: the table names every registered command, and each command with arguments there asks the host for every body that
//! would differ under a full refresh, and for no full refresh unless it edited the model.

use semio_framework::kernel::{UiDirtyScope, UiDirtySection};
use semio_framework_pack_json::{JsonMemberPolicy, from_json_str};
use semio_plugin::{ArtifactEditor, DslValue, PluginApp as _};
use semio_s_artifact_bim_model_bim::editor::bim::fixture::context::{BimApp, bim_app_with_demo, dispatch_scoped, render_text, view};
use semio_s_artifact_bim_model_bim::editor::bim::{BIM_TOOL_IDS, BimModelApp};
use semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::{diagnostics, library, options, outliner};
use semio_s_artifact_bim_model_gestures::editor::bim::panels::{classification, families, properties};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, schedule, section, sheet, world};
use semio_ui_locale::Locale;
use std::collections::BTreeMap;

const TABLE: &str = include_str!("🗂️fixtures/🔣️.json");

const WINDOWS: [(&str, &str); 6] = [("plan", plan::WINDOW_KIND_ID), ("world", world::WINDOW_KIND_ID), ("section", section::WINDOW_KIND_ID), ("sheet", sheet::WINDOW_KIND_ID), ("schedule", schedule::WINDOW_KIND_ID), ("family", family::WINDOW_KIND_ID)];

const WINDOW_BODIES: [(&str, &str); 7] = [("plan", plan::BODY_KEY), ("world", world::BODY_KEY), ("section", section::BODY_KEY), ("sheet", sheet::BODY_KEY), ("schedule", schedule::BODY_KEY), ("family", family::BODY_KEY), ("family", family::VIEW_BODY_KEY)];

const PANEL_BODIES: [&str; 10] = [outliner::BODY_KEY, properties::BODY_KEY, library::BODY_KEY, families::BODY_KEY, classification::BODY_KEY, diagnostics::BODY_KEY, options::BODY_KEY, coordination::CLASHES_KEY, coordination::RULES_KEY, coordination::ISSUES_KEY];

const PANEL_NAMES: [&str; 10] = ["outliner", "properties", "library", "families", "classification", "diagnostics", "options", "clashes", "rules", "issues"];

fn rows() -> Vec<serde_json::Value> {
    serde_json::from_str::<serde_json::Value>(TABLE).expect("the table parses")["commands"].as_array().expect("commands").clone()
}

fn text<'a>(row: &'a serde_json::Value, key: &str) -> &'a str {
    row[key].as_str().expect(key)
}

struct Shown {
    windows: BTreeMap<&'static str, String>,
    panels: BTreeMap<&'static str, String>,
    engagements: BTreeMap<String, String>,
    measures: BTreeMap<String, String>,
}

async fn shown(app: &mut BimApp) -> Shown {
    let mut windows = BTreeMap::new();
    for (window, body) in WINDOW_BODIES {
        windows.insert(body, render_text(app, body, &view(Locale::En, &WINDOWS, Some(window))).await);
    }
    let mut panels = BTreeMap::new();
    for body in PANEL_BODIES {
        panels.insert(body, render_text(app, body, &view(Locale::En, &WINDOWS, None)).await);
    }
    let mut engagements = BTreeMap::new();
    let mut measures = BTreeMap::new();
    for (window, _) in WINDOWS {
        let addressed = view(Locale::En, &WINDOWS, Some(window));
        engagements.insert(window.to_string(), format!("{:?}", app.window_engagements(&addressed).await.get(window)));
        measures.insert(window.to_string(), format!("{:?}", app.window_measures(&addressed).await.get(window)));
    }
    Shown { windows, panels, engagements, measures }
}

fn stale(before: &Shown, after: &Shown, scope: &UiDirtyScope) -> Vec<String> {
    let mut stale: Vec<String> = Vec::new();
    stale.extend(before.windows.iter().filter(|(body, was)| after.windows[*body] != **was && !scope.wants_window_body(body)).map(|(body, _)| (*body).to_string()));
    stale.extend(before.panels.iter().filter(|(body, was)| after.panels[*body] != **was && !scope.wants_panel_body(body)).map(|(body, _)| (*body).to_string()));
    if before.engagements != after.engagements && !scope.wants_section(UiDirtySection::Engagements) {
        stale.push("engagements".to_string());
    }
    if before.measures != after.measures && !scope.wants_section(UiDirtySection::Measures) {
        stale.push("measures".to_string());
    }
    stale
}

fn exceeds(row: &serde_json::Value, scope: &UiDirtyScope, edited: bool) -> Option<&'static str> {
    let class = text(row, "class");
    let addressed: Vec<&str> = WINDOW_BODIES.iter().filter(|(window, _)| *window == text(row, "window")).map(|(_, body)| *body).collect();
    let foreign_window = WINDOW_BODIES.iter().any(|(_, body)| !addressed.contains(body) && scope.wants_window_body(body));
    let panels = PANEL_BODIES.iter().any(|body| scope.wants_panel_body(body));
    let chrome = [UiDirtySection::Engagements, UiDirtySection::Measures, UiDirtySection::Utilities, UiDirtySection::Tools].iter().any(|section| scope.wants_section(*section));
    if edited || class == "analysis" {
        return None;
    }
    if *scope == UiDirtyScope::Full {
        return Some("a full refresh without a model edit");
    }
    match class {
        "move" if foreign_window || panels || chrome => Some("more than the window under the pointer"),
        "view" if foreign_window || panels => Some("more than the addressed window"),
        "camera" if foreign_window || panels || chrome => Some("more than the camera's window"),
        "preference" if panels || WINDOW_BODIES.iter().any(|(_, body)| scope.wants_window_body(body)) => Some("a tool preference redraws more than the tool options and the status line"),
        "entry" | "utility" if !scope.wants_section(UiDirtySection::Engagements) => Some("the engagement is not refreshed"),
        _ => None,
    }
}

#[test]
fn the_table_names_every_registered_command_and_no_other() {
    let mut named: Vec<String> = rows().iter().map(|row| text(row, "command").to_string()).collect();
    named.sort();
    named.dedup();
    let mut registered: Vec<String> = BIM_TOOL_IDS.iter().map(|id| (*id).to_string()).collect();
    registered.sort();
    assert_eq!(named, registered);
}

#[semio_framework_async_macros::async_test]
async fn a_narrow_refresh_leaves_no_body_that_a_full_one_would_change() {
    let mut app = bim_app_with_demo().await;
    let mut before = shown(&mut app).await;
    let repeated = shown(&mut app).await;
    assert!(stale(&before, &repeated, &UiDirtyScope::None).is_empty(), "rendering is not deterministic, the comparison would mean nothing");
    let mut failures = Vec::new();
    for row in rows().iter().filter(|row| row.get("args").is_some()) {
        let command_id = text(row, "command");
        let args: DslValue = from_json_str(&row["args"].to_string(), JsonMemberPolicy::Reject).expect("args decode");
        let command = BimModelApp::command_from_action(command_id, &mut Some(args), &mut None).expect("the row's arguments build the command");
        let (scopes, edited) = dispatch_scoped(&mut app, command, &view(Locale::En, &WINDOWS, Some(text(row, "window")))).await.unwrap_or_else(|refusal| panic!("{command_id}: {refusal}"));
        let scope = scopes.into_iter().fold(UiDirtyScope::None, UiDirtyScope::merged_with);
        let after = shown(&mut app).await;
        failures.extend(stale(&before, &after, &scope).into_iter().map(|body| format!("{command_id}: stale {body}")));
        failures.extend(exceeds(row, &scope, edited).map(|reason| format!("{command_id}: {reason}: {scope:?}")));
        before = after;
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[semio_framework_async_macros::async_test]
async fn a_tool_key_and_a_finished_check_ask_for_exactly_the_bodies_they_change() {
    let table = serde_json::from_str::<serde_json::Value>(TABLE).expect("the table parses");
    let mut app = bim_app_with_demo().await;
    for row in table["redrawn"].as_array().expect("redrawn") {
        let command_id = text(row, "command");
        let command = BimModelApp::command_from_action(command_id, &mut Some(from_json_str(&row.get("args").map_or_else(|| "{}".to_string(), |args| args.to_string()), JsonMemberPolicy::Reject).expect("args decode")), &mut None).expect("the command builds");
        let (scopes, _) = dispatch_scoped(&mut app, command, &view(Locale::En, &WINDOWS, Some("plan"))).await.unwrap_or_else(|refusal| panic!("{command_id}: {refusal}"));
        let scope = scopes.into_iter().fold(UiDirtyScope::None, UiDirtyScope::merged_with);
        let listed = |key: &str, name: &str| row[key].as_array().expect("names").iter().any(|listed| listed.as_str() == Some(name));
        for (name, body) in WINDOW_BODIES {
            assert_eq!(scope.wants_window_body(body), listed("windows", name), "{command_id}: window {name}");
        }
        for (name, body) in PANEL_NAMES.iter().zip(PANEL_BODIES) {
            assert_eq!(scope.wants_panel_body(body), listed("panels", name), "{command_id}: panel {name}");
        }
    }
}

#[test]
fn a_library_selection_leaves_the_drawings_and_progress_refreshes_nothing() {
    use semio_s_artifact_bim_model_interaction::editor::bim::interaction::{BIM_ELEMENT_DOMAIN, BIM_LIBRARY_DOMAIN};
    let windows = |domain: &str| match <BimModelApp as ArtifactEditor>::interaction_scope(semio_framework::InteractionVerb::Select, &[domain]) {
        Some(UiDirtyScope::Partial { window_bodies, .. }) => window_bodies,
        other => panic!("a selection has a partial scope, not {other:?}"),
    };
    assert_eq!(windows(BIM_LIBRARY_DOMAIN), [family::BODY_KEY, family::VIEW_BODY_KEY]);
    assert_eq!(windows(BIM_ELEMENT_DOMAIN).len(), 7);
    assert!(matches!(<BimModelApp as ArtifactEditor>::operation_progress_scope(), UiDirtyScope::None), "no body shows the progress of an operation");
}
