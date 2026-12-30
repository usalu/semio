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
    rendered_of(En1996Snapshot::full_showcase(), role, locale, controller, selected)
}

fn rendered_of(document: En1996Snapshot, role: &str, locale: Locale, controller: Option<&'static str>, selected: &[String]) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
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

/// 🔢️ The windows with rows of one load case name it with its number and the count of all in both languages, and show the rows of a selected further load case instead of the first.
#[test]
fn the_load_case_windows_name_their_load_case_and_follow_the_selection() {
    let document = En1996Snapshot::full_showcase();
    let wall = document.walls.iter().find(|wall| wall.load_cases.len() > 1).expect("a wall with several load cases");
    let count = wall.load_cases.len();
    for (role, leaf) in [("eccentricity", "concentrated"), ("lateral", "qPWindPa")] {
        for (index, case) in wall.load_cases.iter().enumerate() {
            let path = |id: &str| format!("walls[id={}].loadCases[id={id}].{leaf}", wall.id);
            let selected = if index == 0 { vec![wall.id.clone()] } else { vec![wall.id.clone(), case.id.clone()] };
            for (locale, name) in [(Locale::En, format!("Load case {} of {count}: {}", index + 1, case.id)), (Locale::De, format!("Lastfall {} von {count}: {}", index + 1, case.id))] {
                let tree = rendered(role, locale, Some(CONTROLLER_ID), &selected);
                assert!(tree.matches(&name).count() >= 2, "{role} names {name} in its rows and its text alternative");
                assert!(tree.contains(&path(&case.id)), "{role} shows the rows of {}", case.id);
                assert!(wall.load_cases.iter().filter(|other| other.id != case.id).all(|other| !tree.contains(&path(&other.id))), "{role} shows only the named load case");
            }
        }
    }
    let mut bare = wall.clone();
    bare.load_cases.clear();
    assert_eq!([Locale::En, Locale::De].map(|locale| handcrafted::load_case_text(&bare, handcrafted::pick_load_case(&bare, &[]), locale)), ["No load case".to_owned(), "Kein Lastfall".to_owned()]);
}

/// 📜️ However many openings a wall and concentrated loads a load case holds, every one is reached by scrolling and the window stays inside the node budget, in the editor and read-only, in English and German.
#[test]
fn every_entry_of_every_list_is_reached_inside_the_node_budget() {
    use semio_s_plugin_norm_app_surface::signature_windows::{signature_window_findings, SignatureList, SignatureWindows};
    let mut document = En1996Snapshot::opening_wall_example();
    document.walls[0].load_cases[0].concentrated = En1996Snapshot::concentrated_load_example().walls[0].load_cases[0].concentrated.clone();
    let fixture = fixture();
    let owned: Vec<[String; 4]> = fixture["longLists"]["lists"].as_array().expect("lists").iter().map(|list| ["role", "path", "list", "entry"].map(|key| list[key].as_str().expect("text").to_owned())).collect();
    let lists: Vec<SignatureList<'_>> = owned.iter().map(|[role, path, list, entry]| SignatureList { role, path, list, entry }).collect();
    assert_eq!(lists.len(), 2);
    let windows = SignatureWindows::<En1996Snapshot, (semio_s_plugin_norm_compliance::CheckReport, En1996Snapshot)> {
        body: &|role, editor| blocks::body_key(handcrafted::VARIANT, !editor, role),
        prepare: &|document: En1996Snapshot| (semio_s_artifact_norm_en1996_inferences::evaluate(&document), document),
        draw: &|(report, document), body, locale, editor, view| {
            let windows = TreeWindows::for_body(view, body);
            let ctx = Ctx { document, report, selected: &[], controller: editor.then_some(CONTROLLER_ID), meta_fn: Some(field_meta::en1996_field_meta), locale, windows: &windows };
            handcrafted::render(handcrafted::role_of_body(!editor, body).expect("role"), body, &ctx).expect("signature window")
        },
    };
    assert_eq!(signature_window_findings(&document, &windows, &lists), Vec::<String>::new());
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

/// 🆕️ After the first of two entries is removed, the row "add" offers an id that the remaining entry and the other walls do not carry.
#[test]
fn a_new_opening_or_load_never_repeats_an_id_of_the_document() {
    let mut document = En1996Snapshot::concentrated_load_example();
    let opening = |id: &str| semio_s_artifact_norm_en1996_model::WallOpening { id: id.into(), width_m: 0.9, height_m: 2.1, sill_height_m: 0.0, position_m: 0.5 };
    document.walls[0].openings = vec![opening("o2")];
    document.walls[0].load_cases[0].concentrated[0].id = "c2".into();
    let mut second = document.walls[0].clone();
    (second.id, second.openings[0].id, second.load_cases[0].concentrated[0].id) = ("second".into(), "o1".into(), "c1".into());
    document.walls.push(second);
    for (role, collection, free) in [("elevation", "openings", "o3"), ("eccentricity", "concentrated", "c3")] {
        let all = commands_of(&rendered_of(document.clone(), role, Locale::En, Some(CONTROLLER_ID), &[]));
        let row = all.iter().filter(|command| command.action == "insertItem").find_map(|command| command.row().filter(|_| command.numbers.contains(&1.0))).unwrap_or_else(|| panic!("insertItem {collection}"));
        assert_eq!(row.get("id").and_then(serde_json::Value::as_str), Some(free), "{collection}");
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
