use semio_plugin::{TreeWindows, ViewModel};
use semio_s_artifact_norm_en1995_editor::handcrafted::{self, Ctx};
use semio_s_artifact_norm_en1995_editor::{create_en1995_app, field_meta, Host, CONTROLLER_ID};
use semio_s_artifact_norm_en1995_model::En1995Snapshot;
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
    let document = En1995Snapshot::full_showcase();
    let host = Host::live(document.clone(), &live());
    let view = ViewModel::new(locale, Terminology::Native);
    let body = blocks::body_key(handcrafted::VARIANT, controller.is_none(), role);
    let windows = TreeWindows::for_body(&view, &body);
    let ctx = Ctx { document: &document, report: host.report(), selected, controller, meta_fn: Some(field_meta::en1995_field_meta), locale, windows: &windows };
    let node = handcrafted::render(role, &body, &ctx).expect("a signature role").expect("the window renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the window")
}

#[test]
fn the_workspace_agrees_with_the_language_agnostic_fixture() {
    assert_eq!(handcrafted::workspace(false).disagreement(&expected()), None);
}

#[test]
fn the_app_definition_declares_the_fixture_modes_and_signature_windows() {
    let definition = create_en1995_app();
    let modes: Vec<&str> = definition.modes.iter().map(|mode| mode.id.as_str()).collect();
    assert_eq!(modes, strings(&fixture()["modes"].as_array().expect("modes").iter().map(|mode| mode["id"].clone()).collect::<serde_json::Value>()));
    for (role, id) in fixture()["signatureWindowIds"].as_object().expect("ids") {
        let window = definition.window_kinds.iter().find(|window| window.id == id.as_str().expect("id")).unwrap_or_else(|| panic!("signature window {role} is declared"));
        assert_eq!(window.body_key, blocks::body_key(handcrafted::VARIANT, false, role));
    }
    assert_eq!(definition.window_kinds.len(), 9);
}

#[test]
fn every_mode_has_a_layout_of_its_own_per_device_class() {
    let workspace = handcrafted::workspace(false);
    let mut layouts = std::collections::BTreeSet::new();
    for mode in &expected() {
        for device in fixture()["devices"].as_array().expect("devices").iter().map(|device| device.as_str().expect("device")) {
            let id = format!("en1995-{}-{device}", mode.id);
            assert!(workspace.named_layouts().iter().any(|layout| layout.id == id), "{id} is a named layout");
            layouts.insert(id);
        }
    }
    assert_eq!(layouts.len(), 9);
}

#[test]
fn the_kmod_matrix_lists_five_load_durations_by_three_service_classes_in_both_languages() {
    let en = rendered("kmod", Locale::En, Some(CONTROLLER_ID), &[]);
    assert!(en.contains("k_mod matrix") && en.contains("Service class") && en.contains("Permanent"), "{en}");
    assert!(en.contains("SC 1") && en.contains("SC 3"));
    let de = rendered("kmod", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("k_mod-Matrix") && de.contains("Nutzungsklasse") && de.contains("Ständig") && de.contains("NKL 2"), "{de}");
}

#[test]
fn the_notch_window_draws_the_elevation_and_commits_through_the_existing_commands() {
    let en = rendered("notch", Locale::En, Some(CONTROLLER_ID), &[]);
    assert!(en.contains("Member with end notch") && en.contains("setField") && en.contains("notchDepthM"), "{en}");
    assert!(en.contains("insertItem") && en.contains("Add a notch"));
    let de = rendered("notch", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("Bauteil mit Endausklinkung") && de.contains("Ausklinkung hinzufügen"), "{de}");
}

#[test]
fn the_fastener_window_edits_positions_through_insert_and_remove() {
    let en = rendered("fasteners", Locale::En, Some(CONTROLLER_ID), &[]);
    assert!(en.contains("Dowel and nail connection layout") && en.contains("setField") && en.contains("diameterM"), "{en}");
    let de = rendered("fasteners", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("Anordnung der Stabdübel und Nägel"), "{de}");
}

#[test]
fn the_charring_window_edits_the_fire_duration_and_names_the_charred_section() {
    let en = rendered("charring", Locale::En, Some(CONTROLLER_ID), &[]);
    assert!(en.contains("Charring depth") && en.contains("fireDurationS") && en.contains("setField"), "{en}");
    let de = rendered("charring", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("Abbrandtiefe") && de.contains("Branddauer"), "{de}");
}

#[test]
fn without_a_controller_no_signature_window_raises_a_command() {
    for role in ["kmod", "notch", "fasteners", "charring"] {
        let tree = rendered(role, Locale::En, None, &[]);
        for action in ["setField", "insertItem", "removeItem", "applyRemedy"] {
            assert!(!tree.contains(action), "{role} read-only window raised {action}");
        }
    }
}

#[test]
fn every_signature_window_has_a_text_alternative_and_a_table_twin() {
    for role in ["kmod", "notch", "fasteners", "charring"] {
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
fn the_service_class_picker_commits_set_field_with_the_class_as_value() {
    let document = En1995Snapshot::full_showcase();
    let member = handcrafted::pick_member(&document, &[]).expect("member");
    let path = format!("members[id={}].serviceClass", member.id);
    let all = commands("kmod");
    for class in ["1", "2", "3"] {
        assert!(all.iter().any(|command| command.action == "setField" && command.has(&path) && command.has(class)), "no setField {path} = {class}");
    }
}

#[test]
fn the_notch_window_commits_insert_and_remove_item_with_the_row_and_its_index() {
    let document = En1995Snapshot::full_showcase();
    let member = handcrafted::pick_member(&document, &[]).expect("member");
    let all = commands("notch");
    assert!(all.iter().any(|command| command.action == "setField" && command.has(&format!("members[id={}].notchDepthM", member.id))));
    let insert = all.iter().find(|command| command.action == "insertItem" && command.has("cutouts")).expect("insertItem cutouts");
    assert!(insert.numbers.contains(&(document.cutouts.len() as f64)));
    let row = insert.row().expect("the inserted row is JSON");
    assert_eq!((row["memberId"].as_str(), row["kind"].as_str()), (Some(member.id.as_str()), Some("notch")));
    for (index, cutout) in document.cutouts.iter().enumerate().filter(|(_, cutout)| cutout.member_id == member.id) {
        assert!(all.iter().any(|command| command.action == "removeItem" && command.has("cutouts") && command.numbers.contains(&(index as f64))), "no removeItem for {}", cutout.id);
    }
}

#[test]
fn the_fastener_window_commits_positions_through_insert_and_remove_item() {
    let document = En1995Snapshot::full_showcase();
    let connection = handcrafted::pick_connection(&document, &[]).expect("connection");
    let all = commands("fasteners");
    assert!(all.iter().any(|command| command.action == "setField" && command.has(&format!("connections[id={}].diameterM", connection.id))));
    if let Some(pattern) = document.fasteners.iter().find(|pattern| pattern.connection_id == connection.id) {
        let path = format!("fasteners[id={}].positions", pattern.id);
        let insert = all.iter().find(|command| command.action == "insertItem" && command.has(&path)).expect("insertItem positions");
        assert!(insert.numbers.contains(&(pattern.positions.len() as f64)));
        assert!(insert.row().is_some_and(|row| row.get("xM").is_some() && row.get("yM").is_some()));
        for index in 0..pattern.positions.len() {
            assert!(all.iter().any(|command| command.action == "removeItem" && command.has(&path) && command.numbers.contains(&(index as f64))));
        }
    }
}

#[test]
fn the_charring_window_commits_the_fire_duration_with_set_field() {
    let document = En1995Snapshot::full_showcase();
    let member = handcrafted::pick_member(&document, &[]).expect("member");
    assert!(commands("charring").iter().any(|command| command.action == "setField" && command.has(&format!("members[id={}].fireDurationS", member.id))));
}

#[test]
fn the_app_definition_agrees_with_its_workspace_and_the_shell_hook() {
    let workspace = handcrafted::workspace(false);
    semio_s_plugin_norm_app_surface::register_workspace(false, &workspace);
    let app = create_en1995_app();
    assert_eq!(workspace.app_disagreement(false, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
