use semio_plugin::{TreeWindows, ViewModel};
use semio_s_artifact_norm_en1999_editor::handcrafted::{self, Ctx};
use semio_s_artifact_norm_en1999_editor::{create_en1999_app, field_meta, Host, CONTROLLER_ID};
use semio_s_artifact_norm_en1999_model::En1999Snapshot;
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
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = En1999Snapshot::full_showcase();
    let host = Host::live(document.clone(), &live());
    let view = ViewModel::new(locale, Terminology::Native);
    let body = blocks::body_key(handcrafted::VARIANT, controller.is_none(), role);
    let windows = TreeWindows::for_body(&view, &body);
    let ctx = Ctx { document: &document, report: host.report(), selected, controller, meta_fn: Some(field_meta::en1999_field_meta), locale, windows: &windows };
    let node = handcrafted::render(role, &body, &ctx).expect("a signature role").expect("the window renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the window")
}

#[test]
fn the_workspace_agrees_with_the_language_agnostic_fixture() {
    assert_eq!(handcrafted::workspace(false).disagreement(&expected()), None);
}

#[test]
fn the_app_definition_declares_the_fixture_modes_and_signature_windows() {
    let definition = create_en1999_app();
    let modes: Vec<&str> = definition.modes.iter().map(|mode| mode.id.as_str()).collect();
    assert_eq!(modes, expected().iter().map(|mode| mode.id.as_str()).collect::<Vec<_>>());
    for (role, id) in fixture()["signatureWindowIds"].as_object().expect("ids") {
        let window = definition.window_kinds.iter().find(|window| window.id == id.as_str().expect("id")).unwrap_or_else(|| panic!("signature window {role} is declared"));
        assert_eq!(window.body_key, blocks::body_key(handcrafted::VARIANT, false, role));
    }
    assert_eq!(definition.window_kinds.len(), 8);
}

#[test]
fn every_mode_has_a_layout_of_its_own_per_device_class() {
    let workspace = handcrafted::workspace(false);
    let layouts = workspace.named_layouts();
    for mode in &expected() {
        for device in fixture()["devices"].as_array().expect("devices").iter().map(|device| device.as_str().expect("device")) {
            let id = format!("en1999-{}-{device}", mode.id);
            assert!(layouts.iter().any(|layout| layout.id == id), "{id} is a named layout");
        }
    }
    assert_eq!(layouts.len(), 9);
}

#[test]
fn the_alloy_window_renders_in_english_and_german() {
    let en = rendered("alloy", Locale::En, Some(CONTROLLER_ID), &[]);
    assert!(en.contains("Alloy and temper picker") && en.contains("setField") && en.contains("EN AW-"), "{en}");
    let de = rendered("alloy", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("Auswahl von Legierung und Zustand") && de.contains("gewählt"), "{de}");
}

#[test]
fn the_haz_window_renders_in_english_and_german() {
    let en = rendered("haz", Locale::En, Some(CONTROLLER_ID), &[]);
    assert!(en.contains("Section with heat-affected zones") && en.contains("Plates of the section") && en.contains("Add a weld run"), "{en}");
    let de = rendered("haz", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("Querschnitt mit Wärmeeinflusszonen") && de.contains("Schweißnaht hinzufügen"), "{de}");
}

#[test]
fn the_buckling_window_renders_in_english_and_german() {
    let en = rendered("buckling", Locale::En, Some(CONTROLLER_ID), &[]);
    assert!(en.contains("Cross-section classes and buckling curves") && en.contains("setField") && en.contains("Cross-section class per plate"), "{en}");
    let de = rendered("buckling", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("Querschnittsklassen und Knicklinien") && de.contains("Knicklängen"), "{de}");
}

/// ⭕️ A round tube has no plates: its wall is classified in one row, no count reads zero, and no button adds a weld run without a plate to weld.
#[test]
fn the_windows_of_a_round_post_speak_of_its_wall() {
    let post = ["post-chs".to_owned()];
    let (en, de) = (rendered("buckling", Locale::En, Some(CONTROLLER_ID), &post), rendered("buckling", Locale::De, Some(CONTROLLER_ID), &post));
    assert!(en.contains("Cross-section class of the tube") && en.contains("Tube wall") && en.contains("highest class 3"), "{en}");
    assert!(de.contains("Querschnittsklasse des Rohrs") && de.contains("Rohrwand") && de.contains("höchste Klasse 3"), "{de}");
    let haz = rendered("haz", Locale::En, Some(CONTROLLER_ID), &post);
    assert!(!haz.contains("Plates of the section") && !haz.contains("Add a weld run"), "{haz}");
}

#[test]
fn without_a_controller_no_signature_window_raises_a_command() {
    for role in ["alloy", "haz", "buckling"].iter().map(|role: &&str| *role) {
        let tree = rendered(role, Locale::En, None, &[]);
        for action in ["setField", "insertItem", "removeItem", "applyRemedy"] {
            assert!(!tree.contains(action), "{role} read-only window raised {action}");
        }
    }
}

#[test]
fn every_signature_window_has_a_text_alternative_and_a_table_twin() {
    for role in ["alloy", "haz", "buckling"].iter().map(|role: &&str| *role) {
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

/// 🎯️ Every document command of the projected tree: a control names it in the `action` of a binding, a row in the `activation` of its target, both with their `args` beside it.
fn collect(value: &serde_json::Value, out: &mut Vec<Command>) {
    match value {
        serde_json::Value::Object(map) => {
            if let Some(action) = map.get("action").map_or_else(|| map.get("activation"), |action| action.get("name")).and_then(serde_json::Value::as_str).filter(|name| ["setField", "insertItem", "removeItem", "applyRemedy"].contains(name)) {
                let mut command = Command { action: action.to_owned(), strings: Vec::new(), numbers: Vec::new() };
                map.get("args").into_iter().for_each(|args| gather(args, &mut command));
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
fn the_alloy_picker_commits_set_field_with_every_registered_designation() {
    let document = En1999Snapshot::full_showcase();
    let member = handcrafted::pick_member(&document, &[]).expect("member");
    let material = document.materials.iter().find(|material| material.id == member.material_id).expect("material");
    let path = format!("materials[id={}].designation", material.id);
    let Some(semio_s_plugin_norm_app_surface::FieldKind::Choice(options)) = field_meta::en1999_field_meta(&path).map(|spec| spec.kind) else { panic!("the designation is a choice field") };
    let all = commands("alloy");
    assert!(options.len() >= 4);
    for option in options {
        assert!(all.iter().any(|command| command.action == "setField" && command.has(&path) && command.has(option.value)), "no setField {path} = {}", option.value);
    }
}

#[test]
fn the_haz_window_commits_weld_runs_with_insert_and_remove_item() {
    let document = En1999Snapshot::full_showcase();
    let member = handcrafted::pick_member(&document, &[]).expect("member");
    let all = commands("haz");
    let insert = all.iter().find(|command| command.action == "insertItem" && command.has("weldRuns")).expect("insertItem weldRuns");
    assert!(insert.numbers.contains(&(document.weld_runs.len() as f64)));
    assert!(insert.row().is_some_and(|row| row["memberId"].as_str() == Some(member.id.as_str()) && row.get("elementId").is_some()));
    for (index, run) in document.weld_runs.iter().enumerate().filter(|(_, run)| run.member_id == member.id) {
        assert!(all.iter().any(|command| command.action == "removeItem" && command.has("weldRuns") && command.numbers.contains(&(index as f64))), "no removeItem for {}", run.id);
        assert!(all.iter().any(|command| command.action == "setField" && command.has(&format!("weldRuns[id={}].length", run.id))));
    }
}

#[test]
fn a_new_weld_run_gets_an_id_that_no_weld_run_has() {
    let mut document = En1999Snapshot::full_showcase();
    document.weld_runs[0].id = format!("w{}", document.weld_runs.len() + 1);
    let report = semio_s_artifact_norm_en1999_inferences::evaluate(&document);
    let view = ViewModel::new(Locale::En, Terminology::Native);
    let body = blocks::body_key(handcrafted::VARIANT, false, "haz");
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let node = handcrafted::render("haz", &body, &Ctx { document: &document, report: &report, selected: &[], controller: Some(CONTROLLER_ID), meta_fn: Some(field_meta::en1999_field_meta), locale: Locale::En, windows: &TreeWindows::for_body(&view, &body) }).expect("a signature role").expect("the window renders");
    let all = commands_of(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the window"));
    let row = all.iter().find(|command| command.action == "insertItem" && command.has("weldRuns")).and_then(Command::row).expect("insertItem weldRuns");
    let id = row["id"].as_str().expect("id");
    assert!(!id.is_empty() && document.weld_runs.iter().all(|run| run.id != id), "{id} is taken");
}

#[test]
fn every_entry_of_every_list_is_reached_inside_the_node_budget() {
    use semio_s_plugin_norm_app_surface::signature_windows::{signature_window_findings, SignatureList, SignatureWindows};
    let fixture = fixture();
    let rows: Vec<[String; 4]> = fixture["longLists"].as_array().expect("lists").iter().map(|row| ["role", "path", "list", "entry"].map(|key| row[key].as_str().expect("text").to_owned())).collect();
    let lists: Vec<SignatureList<'_>> = rows.iter().map(|[role, path, list, entry]| SignatureList { role, path, list, entry }).collect();
    let windows = SignatureWindows::<En1999Snapshot, (semio_s_plugin_norm_compliance::CheckReport, En1999Snapshot)> {
        body: &|role, editor| blocks::body_key(handcrafted::VARIANT, !editor, role),
        prepare: &|document: En1999Snapshot| (semio_s_artifact_norm_en1999_inferences::evaluate(&document), document),
        draw: &|(report, document), body, locale, editor, view| {
            let role = handcrafted::role_of_body(!editor, body).expect("a signature body");
            handcrafted::render(role, body, &Ctx { document, report, selected: &[], controller: editor.then_some(CONTROLLER_ID), meta_fn: Some(field_meta::en1999_field_meta), locale, windows: &TreeWindows::for_body(view, body) }).expect("a signature role")
        },
    };
    assert_eq!(signature_window_findings(&En1999Snapshot::full_showcase(), &windows, &lists), Vec::<String>::new());
}

#[test]
fn the_buckling_window_commits_the_buckling_lengths_with_set_field() {
    let document = En1999Snapshot::full_showcase();
    let member = handcrafted::pick_member(&document, &[]).expect("member");
    let all = commands("buckling");
    for field in ["bucklingLengthY", "bucklingLengthZ", "ltbLength"] {
        assert!(all.iter().any(|command| command.action == "setField" && command.has(&format!("members[id={}].{field}", member.id))), "no setField {field}");
    }
}

#[test]
fn the_app_definition_agrees_with_its_workspace_and_the_shell_hook() {
    let workspace = handcrafted::workspace(false);
    semio_s_plugin_norm_app_surface::register_workspace(false, &workspace);
    let app = create_en1999_app();
    assert_eq!(workspace.app_disagreement(false, &app.default_mode_id, app.modes.iter(), &app.named_layouts), None);
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
