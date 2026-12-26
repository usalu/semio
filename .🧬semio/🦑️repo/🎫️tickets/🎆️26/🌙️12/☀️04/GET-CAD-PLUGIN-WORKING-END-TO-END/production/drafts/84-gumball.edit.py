import sys, re
ROOT = sys.argv[1] + "/"
E = ROOT + "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/"
def read(p): return open(E + p).read()
def write(p, s): open(E + p, "w").write(s)
def sub(p, old, new, count=1):
    s = read(p)
    assert s.count(old) == count, (p, old[:90], s.count(old))
    write(p, s.replace(old, new))
def cut(p, start, end, new):
    s = read(p)
    a = s.index(start); b = s.index(end, a)
    write(p, s[:a] + new + s[b:])

M = "🎭️modes/✏️edit/🦀️.rs"
s = read(M)
s = s.replace("CAD_DISLOCATE_UTILITY_ID, ", "").replace(", CAD_DISLOCATE_UTILITY_ID", "")
s = s.replace("active_utility: Option<&str>, ", "").replace("active_utility, ", "")
old = '''        if active_utility == Some(CAD_DISLOCATE_UTILITY_ID) {
            if options.move_enabled || options.rotate_enabled {'''
a = s.index(old); b = s.index('        dsl_object_upsert(entries, "gumballActive"', a)
block = s[a:b]
config = block[block.index('            dsl_object_upsert(entries, "transformMode"'):block.rindex("        }\n")]
config = "\n".join(line[4:] if line.startswith("    ") else line for line in config.split("\n"))
s = s[:a] + '''        let running = runtime.engagement_session.as_ref().is_some_and(|session| session.pane == pane);
        if !running && (options.move_enabled || options.rotate_enabled) {
            gumball_objects.extend(ids.iter().filter_map(|id| held.get(id.as_str()).copied().filter(|object| object.is_pickable(&view.document.layers))));
        }
''' + config + s[b:]
s = s.replace("/// objects, plus the dislocate gumball and engagement flags.", "/// objects, plus the gumball and engagement flags. The gumball stands on the movable selected objects of a pane where no tool\n/// runs, until its handles are switched off.")
s = s.replace("/// objects, plus the dislocate gumball", "/// objects, plus the gumball")
assert "active_utility" not in s and "CAD_DISLOCATE" not in s, "mode"
write(M, s)

for window in ["📐️shape", "🏢️building", "🔥️energy", "🏛️structure-classic"]:
    p = f"🎭️modes/✏️edit/🪟️windows/{window}/🦀️.rs"
    s = read(p).replace("active_utility: Option<&str>, ", "").replace("active_utility, ", "")
    assert "active_utility" not in s, p
    write(p, s)

L = "🦀️.rs"
s = read(L)
s = s.replace("        let active_utility = view_state.active_utility_id.as_deref();\n", "")
s = s.replace("active_utility, ", "")
assert "active_utility" not in s, "lib"
write(L, s)

I = "📌️panels/🔍️inspection/🦀️.rs"
sub(I, "active_utility: Option<&str>, ", "")
s = read(I)
a = s.index('    push(&mut rows, tree_item("cad-play-inspector.utility"'); b = s.index("\n", a) + 1
write(I, s[:a] + s[b:])

K = "🧰️kit/🦀️.rs"
s = read(K)
a = s.index("pub const CAD_DISLOCATE_UTILITY_ID")
head = s.rfind("\n", 0, a - 1)
while s[head + 1:a].lstrip().startswith("///"):
    a = head + 1
    head = s.rfind("\n", 0, a - 1)
b = s.index("\n", s.index("pub const CAD_DISLOCATE_UTILITY_ID")) + 1
write(K, s[:a] + s[b:])

O = "🎭️modes/✏️edit/☑️options/🕹️dislocate/🦀️.rs"
s = read(O)
s = s[s.index("use semio_s_artifact_cad_cad_config"):]
s = "//! 🕹️ Edit-mode window option — the gumball of the selected objects: on or off, and which of its Move and Rotate handles it has.\n\n" + s
s = s.replace("cad_window_action, CAD_DISLOCATE_UTILITY_ID}", "cad_window_action}")
s = s.replace("/// 🎛️ Move and Rotate handle groups shown only while this window owns the Dislocate utility.", "/// 🎛️ The gumball switch of a window and its handle groups.")
s = s.replace('label: String::new(),\n        default_open', 'label: "Gumball".into(),\n        default_open')
s = s.replace("active_utility_id: Some(CAD_DISLOCATE_UTILITY_ID.into()),", "active_utility_id: None,")
s = s.replace('''        children: vec![
            WindowMeasure::Toggle {''', '''        children: vec![
            WindowMeasure::Toggle {
                id: "cad-gumball".into(),
                icon_id: "move-3d".into(),
                label: Some(if is_de { "Gumball anzeigen" } else { "Show gumball" }.into()),
                pressed: options.move_enabled || options.rotate_enabled,
                text: None,
                on_change: cad_window_action("setDislocateOption", Some(dislocate_option_args("gumball"))),
            },
            WindowMeasure::Toggle {''')
write(O, s)

U = "🎮️commands/🧰️utility/🦀️.rs"
sub(U, '''            "rotate" => options.rotate_enabled = payload.pressed.unwrap_or(!options.rotate_enabled),''', '''            "rotate" => options.rotate_enabled = payload.pressed.unwrap_or(!options.rotate_enabled),
            "gumball" => {
                let shown = payload.pressed.unwrap_or(!(options.move_enabled || options.rotate_enabled));
                (options.move_enabled, options.rotate_enabled) = (shown, shown);
            }''')

A = "🧭️app-manifest/🦀️.rs"
sub(A, "use semio_s_artifact_cad_cad_kit::CAD_DISLOCATE_UTILITY_ID;\n", "")
cut(A, "/// 🧰️ The window-scoped CAD Dislocate utility", "/// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM", "")
sub(A, '.action_with(ActionDefinition::bounded_catalog("setDislocateOption", LocalizedLabel::native("Set Dislocate Option", "Versetzen-Option festlegen"), ActionKind::View).in_palette(false))',
    '.action_with(ActionDefinition::new("setDislocateOption", LocalizedLabel::native("Gumball", "Gumball"), ActionKind::View, "move-3d"))\n            .action_args("setDislocateOption", vec![cad_view_choice("option", LocalizedLabel::native("Switch", "Schalten"), &[("gumball", "Show or hide the gumball", "Gumball ein- oder ausblenden"), ("move", "Move handles", "Verschiebegriffe"), ("rotate", "Rotate handles", "Drehgriffe")])])')
s = read(A)
s = re.sub(r"\n            \.utility\(cad_dislocate_utility\(\)\)", "", s)
s = re.sub(r"\n            \.window_kind_utilities\([^\n]*cad_dislocate_utility_refs\(\)\)", "", s)
s = s.replace("UtilityCategory, UtilityDefinition};", "};").replace(", UtilityCategory, UtilityDefinition", "")
assert "dislocate_utility" not in s and "Utility" not in s, "manifest"
write(A, s)

F = "🧪️tests/🧰️fixture/🎮️dispatch/🦀️.rs"
s = read(F)
s = s.replace("        active_utility_id: Some(semio_s_artifact_cad_cad_kit::CAD_DISLOCATE_UTILITY_ID.into()),\n", '        active_utility_id: Some("armed".into()),\n')
s = s.replace("Some(semio_s_artifact_cad_cad_kit::CAD_DISLOCATE_UTILITY_ID.into())", 'Some("armed".into())')
assert "CAD_DISLOCATE" not in s
write(F, s)
P = "🧪️tests/🧷️prelude/🦀️.rs"
s = read(P).replace(", CAD_DISLOCATE_UTILITY_ID", "").replace("CAD_DISLOCATE_UTILITY_ID, ", "")
write(P, s)

V = "🧪️tests/🔬️unit/👁️view-model/🦀️.rs"
s = read(V).replace("Some(CAD_DISLOCATE_UTILITY_ID), ", "")
s = s.replace("async fn gumball_config_fields_present_regardless_of_dislocate_activation()", "async fn gumball_config_fields_are_present_by_default()")
s = s.replace("and the Dislocate gumball shows for a live selection.", "and the gumball shows for a live selection.")
s = s.replace('"dislocate + selection arms the gumball: {selection}"', '"a selection arms the gumball: {selection}"')
a = s.index("    let idle = edit::world_selection_json(&view, CadPaneId::Building, &scene.building_objects, None,")
b = s.index("\n}\n", a)
s = s[:a] + '''    let off = CadDislocateOptions { move_enabled: false, rotate_enabled: false };
    let hidden = edit::world_selection_json(&view, CadPaneId::Building, &scene.building_objects, off);
    assert!(hidden.contains("\\"gumballActive\\":false") && !hidden.contains("\\"gumballTarget\\""), "a gumball switched off stays off: {hidden}");
    let mut runtime = view.runtime.clone();
    assert!(start_interaction_session(&mut runtime, CadPaneId::Building, "building.building.placeWall"));
    let drawing = view_with_interaction(forest_play_scene(), runtime, selecting(&[first.as_str()]));
    let running = edit::world_selection_json(&drawing, CadPaneId::Building, &scene.building_objects, CadDislocateOptions::default());
    assert!(running.contains("\\"gumballActive\\":false"), "no gumball while a tool runs: {running}");''' + s[b:]
a = s.index("#[semio_framework_async_macros::async_test]\nasync fn active_utility_flows_from_the_host_view_into_scene()")
b = s.index("#[semio_framework_async_macros::async_test]\nasync fn context_menu_resolves_labels_from_the_registry()")
s = s[:a] + '''/// 🕹️ LAW: a window shows its gumball without anything to arm first.
#[semio_framework_async_macros::async_test]
async fn a_window_offers_the_gumball_without_an_armed_utility() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let config = CadConfig::default();
    let history = empty_history();
    let doc = ArtifactView::new(&scene, &history);
    let view_state = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let selection = scene_lane(&render_direct(&app, shape::BODY_KEY, &doc, &config, &view_state).expect("CAD UI assembly"), "selection");
    assert!(selection.contains(r#""transformMode":"transform""#) && selection.contains(r#""moveAxes":true"#), "{selection}");
}

''' + s[b:]
assert "CAD_DISLOCATE" not in s, "view-model"
write(V, s)

R = "🧪️tests/🔬️unit/🖼️rendered-scene-and-manifest/🦀️.rs"
s = read(R)
a = s.index("#[semio_framework_async_macros::async_test]\nasync fn app_definition_declares_one_window_scoped_dislocate_utility()")
b = s.index("\n}\n", a) + 3
s = s[:a] + '''/// 🕹️ LAW: the gumball is a view command with a name in English and German, not a utility to arm.
#[semio_framework_async_macros::async_test]
async fn the_gumball_is_a_view_command_in_both_languages() {
    let definition = create_cad_app();
    assert!(definition.utilities.is_empty() && definition.window_kinds.iter().all(|window| window.utilities.is_empty()));
    for window in &definition.window_kinds {
        let action = semio_framework::window_kind_actions(&definition, window).into_iter().find(|action| action.id == "setDislocateOption").expect("the gumball command");
        assert!(action.in_palette, "found by search");
        assert_eq!(action.kind, ActionKind::View);
        for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
            assert_eq!(action.label.resolve(semio_ui_locale::Terminology::Native, locale), "Gumball");
        }
    }
}
''' + s[b:]
s = s.replace('        "setDislocateOption",\n    ];\n    for action_id in hidden_actions', '    ];\n    for action_id in hidden_actions')
s = s.replace('let palette_user_actions = ["startTool", ', 'let palette_user_actions = ["setDislocateOption", "startTool", ')
write(R, s)

import os
T = "🧪️tests/🔬️unit/"
for p in ["📌️panels/🔍️inspection/" + T + "🦀️.rs"] + [T + n + "/🦀️.rs" for n in ["🧩️component-picks", "⏪️history-and-convergence", "🧠️caches-and-faults", "🎚️engagement-commit-and-render-probes", "🌲️forest-mesh-and-schema", "📋️visibility-and-clipboard"]]:
    s = read(p)
    before = s
    s = re.sub(r'(build_properties_panel\(.*?), (?:None|Some\("dislocate"\)), (&TreeWindows)', r"\1, \2", s)
    s = re.sub(r'(world_selection_json\(.*?), None, (CadDislocateOptions)', r"\1, \2", s)
    s = re.sub(r'((?:build|publish)_world_scene_for_pane\(.*?), None, (CadDislocateOptions::default\(\)|Default::default\(\)|options), ', r"\1, \2, ", s)
    assert s != before, p
    write(p, s)
for p in [V, R]:
    s = read(p)
    s = re.sub(r'(world_selection_json\(.*?), None, (CadDislocateOptions)', r"\1, \2", s)
    s = re.sub(r'((?:build|publish)_world_scene_for_pane\(.*?), None, (CadDislocateOptions::default\(\)), ', r"\1, \2, ", s)
    write(p, s)
