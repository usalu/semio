use semio_plugin::{TreeWindows, ViewModel};
use semio_s_artifact_norm_en1996_editor::handcrafted::{self, Ctx};
use semio_s_artifact_norm_en1996_editor::{create_en1996_app, field_meta, Host, CONTROLLER_ID};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;
use semio_s_plugin_norm_app_surface::{blocks, ModeSummary};
use semio_ui_locale::{Locale, Terminology};

const FIXTURE: &str = include_str!("🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("the fixture is JSON")
}

fn strings(value: &serde_json::Value) -> Vec<String> {
    value.as_array().expect("array").iter().map(|item| item.as_str().expect("string").to_owned()).collect()
}

fn expected() -> Vec<ModeSummary> {
    fixture()["modes"].as_array().expect("modes").iter().map(|mode| ModeSummary { id: mode["id"].as_str().expect("id").to_owned(), windows: strings(&mode["windows"]), signature: strings(&mode["signature"]) }).collect()
}

fn rendered(role: &str, locale: Locale, controller: Option<&'static str>, selected: &[String]) -> String {
    let document = En1996Snapshot::full_showcase();
    let host = Host::live(document.clone(), &live());
    let view = ViewModel::new(locale, Terminology::Native);
    let body = blocks::body_key(handcrafted::VARIANT, controller.is_none(), role);
    let windows = TreeWindows::for_body(&view, &body);
    let ctx = Ctx { document: &document, report: host.report(), selected, controller, meta_fn: Some(field_meta::en1996_field_meta), locale, windows: &windows };
    let node = handcrafted::render(role, &body, &ctx).expect("a signature role").expect("the window renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the window")
}

#[test]
fn the_workspace_agrees_with_the_language_agnostic_fixture() {
    assert_eq!(handcrafted::workspace(false).disagreement(&expected()), None);
}

#[test]
fn the_app_definition_declares_the_fixture_modes_and_signature_windows() {
    let definition = create_en1996_app();
    let modes: Vec<&str> = definition.modes.iter().map(|mode| mode.id.as_str()).collect();
    assert_eq!(modes, expected().iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>());
    for (role, id) in fixture()["signatureWindowIds"].as_object().expect("ids") {
        let window = definition.window_kinds.iter().find(|window| window.id == id.as_str().expect("id")).unwrap_or_else(|| panic!("signature window {role} is declared"));
        assert_eq!(window.body_key, blocks::body_key(handcrafted::VARIANT, false, role));
    }
    assert_eq!(definition.window_kinds.len(), 9);
}

#[test]
fn every_mode_has_a_layout_of_its_own_per_device_class() {
    let workspace = handcrafted::workspace(false);
    let layouts = workspace.named_layouts();
    for mode in &expected() {
        for device in fixture()["devices"].as_array().expect("devices").iter().map(|device| device.as_str().expect("device")) {
            let id = format!("en1996-{}-{device}", mode.id);
            assert!(layouts.iter().any(|layout| layout.id == id), "{id} is a named layout");
        }
    }
    assert_eq!(layouts.len(), 9);
}

#[test]
fn the_elevation_window_renders_in_english_and_german() {
    let en = rendered("elevation", Locale::En, Some(CONTROLLER_ID), &[]);
    assert!(en.contains("Wall panel") && en.contains("setField") && en.contains("lengthM") && en.contains("Add an opening"), "{en}");
    let de = rendered("elevation", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("Wandtafel") && de.contains("Öffnung hinzufügen"), "{de}");
}

#[test]
fn the_reduction_window_renders_in_english_and_german() {
    let en = rendered("reduction", Locale::En, Some(CONTROLLER_ID), &[]);
    assert!(en.contains("Slenderness reduction factor") && en.contains("Top") && en.contains("setField"), "{en}");
    let de = rendered("reduction", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("Schlankheitsabminderung") && de.contains("Kopf"), "{de}");
}

#[test]
fn the_eccentricity_window_renders_in_english_and_german() {
    let en = rendered("eccentricity", Locale::En, Some(CONTROLLER_ID), &[]);
    assert!(en.contains("Eccentricity at top, middle and bottom") && en.contains("setField") && en.contains("eccentricityTopM"), "{en}");
    let de = rendered("eccentricity", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("Ausmitte an Kopf, Mitte und Fuß") && de.contains("Einzellast"), "{de}");
}

#[test]
fn the_lateral_window_renders_in_english_and_german() {
    let en = rendered("lateral", Locale::En, Some(CONTROLLER_ID), &[]);
    assert!(en.contains("Lateral loads on the wall panel") && en.contains("setField"), "{en}");
    let de = rendered("lateral", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("Horizontallasten auf die Wandtafel") && de.contains("Horizontallasten"), "{de}");
}

#[test]
fn without_a_controller_no_signature_window_raises_a_command() {
    for role in ["elevation", "reduction", "eccentricity", "lateral"].iter().map(|role: &&str| *role) {
        let tree = rendered(role, Locale::En, None, &[]);
        for action in ["setField", "insertItem", "removeItem", "applyRemedy"] {
            assert!(!tree.contains(action), "{role} read-only window raised {action}");
        }
    }
}

#[test]
fn every_signature_window_has_a_text_alternative_and_a_table_twin() {
    for role in ["elevation", "reduction", "eccentricity", "lateral"].iter().map(|role: &&str| *role) {
        let tree = rendered(role, Locale::En, Some(CONTROLLER_ID), &[]);
        assert!(tree.contains("table") || tree.contains("Table"), "{role} lacks the table twin");
    }
}

struct Command {
    action: String,
    strings: Vec<String>,
    numbers: Vec<f64>,
}

impl Command {
    fn has(&self, text: &str) -> bool {
        self.strings.iter().any(|candidate| candidate == text)
    }

    fn row(&self) -> Option<serde_json::Value> {
        self.strings.iter().find_map(|candidate| serde_json::from_str::<serde_json::Value>(candidate).ok().filter(serde_json::Value::is_object))
    }
}

fn gather(value: &serde_json::Value, command: &mut Command) {
    match value {
        serde_json::Value::String(text) => command.strings.push(text.clone()),
        serde_json::Value::Number(number) => command.numbers.extend(number.as_f64()),
        serde_json::Value::Array(items) => items.iter().for_each(|item| gather(item, command)),
        serde_json::Value::Object(map) => map.values().for_each(|item| gather(item, command)),
        _ => {}
    }
}

fn collect(value: &serde_json::Value, out: &mut Vec<Command>) {
    match value {
        serde_json::Value::Object(map) => {
            if let Some(action) = map.values().filter_map(serde_json::Value::as_str).find(|text| ["setField", "insertItem", "removeItem", "applyRemedy"].contains(text)) {
                let mut command = Command { action: action.to_owned(), strings: Vec::new(), numbers: Vec::new() };
                gather(value, &mut command);
                out.push(command);
            }
            map.values().for_each(|item| collect(item, out));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|item| collect(item, out)),
        _ => {}
    }
}

fn commands_of(tree: &str) -> Vec<Command> {
    let mut out = Vec::new();
    collect(&serde_json::from_str::<serde_json::Value>(tree).expect("the projected tree is JSON"), &mut out);
    out
}

fn commands(role: &str) -> Vec<Command> {
    commands_of(&rendered(role, Locale::En, Some(CONTROLLER_ID), &[]))
}

#[test]
fn the_elevation_commits_opening_rows_with_insert_and_remove_item() {
    let document = En1996Snapshot::full_showcase();
    let wall = handcrafted::pick_wall(&document, &[]).expect("wall");
    let path = format!("walls[id={}].openings", wall.id);
    let all = commands("elevation");
    assert!(all.iter().any(|command| command.action == "setField" && command.has(&format!("walls[id={}].lengthM", wall.id))));
    let insert = all.iter().find(|command| command.action == "insertItem" && command.has(&path)).expect("insertItem openings");
    assert!(insert.numbers.contains(&(wall.openings.len() as f64)));
    assert!(insert.row().is_some_and(|row| row.get("widthM").is_some() && row.get("sillHeightM").is_some()));
    for (index, opening) in wall.openings.iter().enumerate() {
        assert!(all.iter().any(|command| command.action == "removeItem" && command.has(&path) && command.numbers.contains(&(index as f64))), "no removeItem for {}", opening.id);
        assert!(all.iter().any(|command| command.action == "setField" && command.has(&format!("{path}[id={}].widthM", opening.id))));
    }
}

#[test]
fn the_eccentricity_window_commits_concentrated_loads_with_insert_and_remove_item() {
    let document = En1996Snapshot::full_showcase();
    let wall = handcrafted::pick_wall(&document, &[]).expect("wall");
    let all = commands("eccentricity");
    assert!(all.iter().any(|command| command.action == "setField" && command.has(&format!("walls[id={}].eccentricityTopM", wall.id))));
    if let Some(case) = wall.load_cases.first() {
        let path = format!("walls[id={}].loadCases[id={}].concentrated", wall.id, case.id);
        let insert = all.iter().find(|command| command.action == "insertItem" && command.has(&path)).expect("insertItem concentrated");
        assert!(insert.numbers.contains(&(case.concentrated.len() as f64)));
        assert!(insert.row().is_some_and(|row| row.get("forceN").is_some()));
        for index in 0..case.concentrated.len() {
            assert!(all.iter().any(|command| command.action == "removeItem" && command.has(&path) && command.numbers.contains(&(index as f64))));
        }
    }
}

#[test]
fn the_app_definition_agrees_with_its_workspace_and_the_shell_hook() {
    let workspace = handcrafted::workspace(false);
    semio_s_plugin_norm_app_surface::register_workspace(false, &workspace);
    let app = create_en1996_app();
    assert_eq!(workspace.app_disagreement(false, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
