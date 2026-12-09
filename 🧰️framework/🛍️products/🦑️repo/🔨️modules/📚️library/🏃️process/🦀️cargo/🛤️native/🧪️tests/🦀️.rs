//! 🧪 Proves the command helpers and the bilingual texts of the native Cargo session.
//! @see ../🧬️schema/🔣️.json

#[test]
fn commands_name_their_focus_profile_and_messages() {
    let words = |list: &[&str]| list.iter().map(|word| word.to_string()).collect::<Vec<_>>();
    assert_eq!(crate::focus(&words(&["check", "-p", "b@1.0.0", "--package=a", "-pc", "--", "-p", "z"])), words(&["a", "b", "c"]));
    assert!(crate::focus(&words(&["check"])).is_empty());
    assert_eq!(crate::profile_of(&words(&["build", "--release"])), "release");
    assert_eq!(crate::profile_of(&words(&["build", "--profile", "prototype"])), "prototype");
    assert_eq!(crate::profile_of(&words(&["build"])), "dev");
    let line = crate::message("lane", &[("lane", "p1".into()), ("choice", "warm".into()), ("live", "2".into()), ("maximum", "32".into())]);
    assert!(line.contains("lane p1 (warm), 2 of 32 lanes held / ") && line.contains("Spur p1 (warm), 2 von 32 Spuren belegt"));
}

#[test]
fn every_english_text_has_its_german_twin_with_the_same_fields() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).unwrap();
    let texts = &schema["definitions"]["Messages"]["const"];
    let fields = |text: &str| { let mut names: Vec<&str> = text.split('{').skip(1).filter_map(|rest| rest.split('}').next()).collect(); names.sort(); names.dedup(); names.join(",") };
    assert_eq!(texts["en"].as_object().unwrap().len(), texts["de"].as_object().unwrap().len());
    for (name, english) in texts["en"].as_object().unwrap() {
        let german = texts["de"][name].as_str().unwrap_or_else(|| panic!("{name} has no German text"));
        assert_eq!(fields(english.as_str().unwrap()), fields(german), "{name}");
    }
}

#[test]
fn the_lane_inputs_of_a_bound_and_an_explicit_manifest_request_are_the_same() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../🏗️build/⌨️command/🦀️cargo/📥️request/🧪️tests/🔣️.json")).expect("the request corpus is not JSON");
    let rows = corpus["arguments"].as_array().expect("the request corpus has no `arguments` list");
    let words = |row: &serde_json::Value, name: &str, key: &str, list: &serde_json::Value| -> Vec<String> {
        list.as_array().unwrap_or_else(|| panic!("row {name:?} of the request corpus has no `{key}` list: {row}")).iter().map(|word| word.as_str().unwrap_or_else(|| panic!("row {name:?}: `{key}` holds a non-string word: {word}")).to_owned()).collect()
    };
    let mut checked = 0;
    for row in rows {
        let name = row["name"].as_str().unwrap_or_else(|| panic!("a row of the request corpus has no `name`: {row}"));
        if row["request"].is_null() { continue; }
        let argv = words(row, name, "argv", &row["argv"]);
        let raw: Vec<String> = argv.iter().skip_while(|word| word.as_str() != "--").skip(1).cloned().collect();
        let bound = words(row, name, "request.cargo", &row["request"]["cargo"]);
        assert_eq!(crate::focus(&raw), crate::focus(&bound), "{name}");
        assert_eq!(crate::profile_of(&raw), crate::profile_of(&bound), "{name}");
        checked += 1;
    }
    assert!(checked > 0, "no admitted row of the request corpus was checked");
}
