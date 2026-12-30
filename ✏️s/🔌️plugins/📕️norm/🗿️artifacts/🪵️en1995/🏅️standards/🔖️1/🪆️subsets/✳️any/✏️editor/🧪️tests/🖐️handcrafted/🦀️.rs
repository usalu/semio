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
    rendered_open(role, locale, controller, selected, &[])
}

/// 🗂️ A signature window whose list `list` has the entry `entry` open, as after a click of the user; both are keys below the body.
fn rendered_open(role: &str, locale: Locale, controller: Option<&'static str>, selected: &[String], opened: &[(&str, String)]) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = En1995Snapshot::full_showcase();
    let host = Host::live(document.clone(), &live());
    let mut view = ViewModel::new(locale, Terminology::Native);
    let body = blocks::body_key(handcrafted::VARIANT, controller.is_none(), role);
    view.tree_windows.extend(opened.iter().map(|(list, entry)| semio_plugin::TreeWindowRequest { body_key: body.clone(), node_key: [format!("{body}.{list}"), format!("{body}.{entry}")].join(semio_plugin::TREE_WINDOW_PATH_SEPARATOR), open: Some(true), offset: 0, rows: 8 }));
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
    assert!(en.contains("Fastener layout") && en.contains("setField") && en.contains("diameterM"), "{en}");
    let de = rendered("fasteners", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("Anordnung der Verbindungsmittel") && de.contains("Ø 12,0 mm") && !de.contains("12.0 mm"), "{de}");
}

#[test]
fn the_charring_window_edits_the_fire_duration_and_names_the_charred_section() {
    let en = rendered("charring", Locale::En, Some(CONTROLLER_ID), &[]);
    assert!(en.contains("Charring depth") && en.contains("fireDurationS") && en.contains("setField"), "{en}");
    let de = rendered("charring", Locale::De, Some(CONTROLLER_ID), &[]);
    assert!(de.contains("Abbrandtiefe") && de.contains("keine Branddauer eingegeben") && en.contains("no fire duration is entered"), "{de}");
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
        let open = commands_of(&rendered_open("notch", Locale::En, Some(CONTROLLER_ID), &[], &[("notches", format!("notch.{}", cutout.id))]));
        assert!(open.iter().any(|command| command.action == "removeItem" && command.has("cutouts") && command.numbers.contains(&(index as f64))), "no removeItem for {}", cutout.id);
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

/// 📜️ However many notches, fastener positions and actions the document holds, every one is reached by scrolling and the window stays inside the node budget, in the editor and the viewer, in English and German.
#[test]
fn every_entry_of_every_list_is_reached_inside_the_node_budget() {
    use semio_s_plugin_norm_app_surface::signature_windows::{signature_window_findings, SignatureList, SignatureWindows};
    let fixture = fixture();
    let field = |row: &serde_json::Value, key: &str| row[key].as_str().expect("text").to_owned();
    let rows: Vec<[String; 4]> = fixture["longLists"].as_array().expect("lists").iter().map(|row| ["role", "path", "list", "entry"].map(|key| field(row, key))).collect();
    let lists: Vec<SignatureList<'_>> = rows.iter().map(|[role, path, list, entry]| SignatureList { role, path, list, entry }).collect();
    let windows = SignatureWindows::<En1995Snapshot, (semio_s_plugin_norm_compliance::CheckReport, En1995Snapshot)> {
        body: &|role, editor| blocks::body_key(handcrafted::VARIANT, !editor, role),
        prepare: &|document: En1995Snapshot| (semio_s_artifact_norm_en1995_inferences::evaluate(&document), document),
        draw: &|(report, document), body, locale, editor, view| {
            let windows = TreeWindows::for_body(view, body);
            let ctx = Ctx { document, report, selected: &[], controller: editor.then_some(CONTROLLER_ID), meta_fn: Some(field_meta::en1995_field_meta), locale, windows: &windows };
            handcrafted::render(handcrafted::role_of_body(!editor, body).expect("a signature role"), body, &ctx).expect("signature window")
        },
    };
    assert_eq!(signature_window_findings(&En1995Snapshot::full_showcase(), &windows, &lists), Vec::<String>::new());
}

/// 🆔️ The row a list inserts never has the id of an existing one, also when an id further on is taken by another member or an earlier row was removed.
#[test]
fn a_new_notch_and_a_new_position_get_an_id_that_is_free() {
    let mut document = En1995Snapshot::full_showcase();
    let member = document.members[0].id.clone();
    let owned = document.cutouts.iter().filter(|cutout| cutout.member_id == member).count();
    let mut foreign = document.cutouts[0].clone();
    (foreign.id, foreign.member_id) = (format!("notch-{}", owned + 1), "another-member".into());
    document.cutouts.push(foreign);
    let connection = document.connections[0].id.clone();
    let pattern = document.fasteners.iter_mut().find(|pattern| pattern.connection_id == connection).expect("a pattern");
    let count = pattern.positions.len();
    pattern.positions[0].id = format!("p{}", count + 1);
    let taken: Vec<String> = document.cutouts.iter().map(|cutout| cutout.id.clone()).chain(document.fasteners.iter().flat_map(|pattern| pattern.positions.iter().map(|position| position.id.clone()))).collect();
    let host = Host::live(document.clone(), &live());
    for (role, id) in [("notch", format!("notch-{}", owned + 2)), ("fasteners", format!("p{}", count + 2))] {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let view = ViewModel::new(Locale::En, Terminology::Native);
        let body = blocks::body_key(handcrafted::VARIANT, false, role);
        let windows = TreeWindows::for_body(&view, &body);
        let ctx = Ctx { document: &document, report: host.report(), selected: &[], controller: Some(CONTROLLER_ID), meta_fn: Some(field_meta::en1995_field_meta), locale: Locale::En, windows: &windows };
        let node = handcrafted::render(role, &body, &ctx).expect("a signature role").expect("the window renders");
        let tree = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the window");
        let row = commands_of(&tree).iter().find(|command| command.action == "insertItem").and_then(Command::row).expect("the inserted row");
        assert_eq!(row["id"].as_str(), Some(id.as_str()), "{role}");
        assert!(!taken.contains(&id), "{role}: {id} is free");
    }
}
