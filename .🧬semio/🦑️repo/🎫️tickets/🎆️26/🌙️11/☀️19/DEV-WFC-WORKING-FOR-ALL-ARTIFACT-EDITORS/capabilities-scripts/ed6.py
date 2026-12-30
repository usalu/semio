exec(open(__file__.replace('ed6.py','ed.py')).read().split('# ============ wfc2d')[0])
import json
base('🧱️grid3d')
I='📌️panels/🔍️inspection/🦀️.rs'
rep(I,'    let problem = vec![\n        Row::new("size"','    let mut problem = vec![\n        Row::new("size"')
after(I,'        Row::new("reroll", facts.text("Seed", "Startwert"), "").button("run", facts.text("Re-roll seed", "Startwert neu würfeln"), "reroll-seed", Vec::new()),\n    ];\n','    problem.extend(periodicity_rows(facts));\n')
before(I,'/// 🗝️ What the shapes in both windows mean','''/// 🔁️ One checkbox per axis the grid may wrap around; each change carries all three, so the other two stay as they are.
fn periodicity_rows(facts: &Facts<'_>) -> Vec<Row> {
    const AXES: [(&str, &str, &str, &str); 3] = [("x", "periodicX", "Wrap around X", "Entlang X umlaufend"), ("y", "periodicY", "Wrap around Y", "Entlang Y umlaufend"), ("z", "periodicZ", "Wrap around Z", "Entlang Z umlaufend")];
    let held = [facts.document.periodic_x, facts.document.periodic_y, facts.document.periodic_z];
    AXES.iter().zip(held).map(|(&(axis, name, en, de), on)| {
        let mut args = vec![("field", Arg::Text(name.to_owned()))];
        args.extend(AXES.iter().zip(held).map(|(&(_, other, ..), on)| (other, Arg::Flag(on))));
        Row::new(format!("wrap.{axis}"), facts.text(en, de), "").with(Control::Flag { on, command: "change-periodicity", args })
    })
    .collect()
}

''')
d=BASE+'📌️panels/🔍️inspection/🧪️tests/'
cases=[]
for held in ([False,False,False],[True,False,True]):
    for i,name in enumerate(["periodicX","periodicY","periodicZ"]):
        args={"field":name,"periodicX":held[0],"periodicY":held[1],"periodicZ":held[2],"value":not held[i]}
        next_=list(held); next_[i]=not held[i]
        cases.append({"name":f"{name} of {held}","args":args,"periodic":next_})
open(d+'🧫️fixtures/🔁️periodicity.json','w',encoding='utf-8').write(json.dumps({"rows":["wrap.x","wrap.y","wrap.z"],"cases":cases},indent=1)+'\n')
open(d+'🔬️unit/🟦️.ts','w',encoding='utf-8').write('''/** 🧪️ Independent model of the periodicity checkboxes checked against `🧫️fixtures/🔁️periodicity.json`: the edited axis takes the new value, the others keep theirs. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔁️periodicity.json";

test("every periodicity edit", () => {
  for (const row of fixture.cases) {
    const args: Record<string, unknown> = { ...row.args, [row.args.field]: row.args.value };
    expect([args.periodicX, args.periodicY, args.periodicZ], row.name).toEqual(row.periodic);
  }
});
''')
open(d+'🔬️unit/🦀️.rs','a',encoding='utf-8').write('''
#[test]
fn the_summary_offers_one_wrap_checkbox_per_axis_and_each_changes_only_its_own() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔁️periodicity.json")).expect("fixture");
    let document = crate::examples::blocks::snapshot();
    for locale in Locale::ALL {
        let _arena = semio_ui_contract::testkit::UiArenaFixture::new();
        let tree = render(&document, &Grid3dWindowConfig::default(), &[], None, &ViewModel::new(locale, Terminology::Native)).expect("the inspector builds");
        let mut found = Vec::new();
        keys(&tree, &mut found);
        for row in fixture["rows"].as_array().expect("rows") {
            let row = format!("{ROOT}.{}", row.as_str().expect("row"));
            assert!(found.contains(&row), "row {row} in {found:?}");
        }
        retire(tree);
    }
    for case in fixture["cases"].as_array().expect("cases") {
        let args = semio_framework_pack_json::parse(&case["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map(|value| semio_framework_pack_json::to_dsl_value(&value)).expect("argument bag");
        let command = crate::editor::grid3d::command_from_action("change-periodicity", Some(&args)).expect("the checkbox bridges");
        let held: [bool; 3] = serde_json::from_value(case["periodic"].clone()).expect("periodic");
        assert_eq!(command, crate::editor::grid3d::Grid3dEditorCommand::ChangePeriodicity { periodic_x: held[0], periodic_y: held[1], periodic_z: held[2] }, "{}", case["name"]);
    }
}
''')

# run keys: the framework reserves them; each editor proves its windows have them and binds none of them itself
for a,create in [('◻️2d','crate::editor::wfc2d::create_wfc2d_editor'),('🧱️grid3d','crate::editor::grid3d::create_grid3d_editor'),('🧊️3d','crate::editor::wfc3d::create_wfc3d_editor')]:
    base(a)
    open(BASE+'👯️duplicate-tile/🧪️tests/🔬️unit/🦀️.rs','a',encoding='utf-8').write('''
#[test]
fn every_window_has_the_run_keys_and_no_editor_binding_takes_them() {
    let definition = %s();
    let keys = [("toolRunPause", "mod+alt+enter"), ("toolRunStep", "mod+alt+arrowright"), ("toolRunAbort", "mod+.")];
    for window in &definition.window_kinds {
        let actions = semio_framework::window_kind_actions(&definition, window);
        for (id, chord) in keys {
            let action = actions.iter().find(|action| action.id == id).unwrap_or_else(|| panic!("{} has no {id}", window.id));
            assert_eq!(action.keys.as_deref(), Some(chord), "{id} in {}", window.id);
            for locale in semio_ui_locale::Locale::ALL {
                assert!(!action.label.resolve(semio_ui_locale::Terminology::Native, locale).trim().is_empty(), "{id} lacks a {locale:?} label");
            }
        }
    }
    for binding in &definition.keybindings {
        assert!(keys.iter().all(|(id, chord)| binding.keys != *chord || binding.action.action == *id), "{} is taken by {}", binding.keys, binding.action.action);
    }
}
''' % create)
