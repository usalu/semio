//! 🧪️ The declared raster definition binds exactly the shared shortcut table, each command labelled in English and German.
use semio_ui_locale::LocalizedLabel;

#[test]
fn keyboard_shortcuts_match_the_shared_table() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("shortcuts.json")).unwrap();
    let definition = super::create_raster_app();
    let rows = fixture["shortcuts"].as_array().unwrap();
    for row in rows.iter().chain(fixture["framework"].as_array().unwrap()) {
        let (keys, action) = (row["keys"].as_str().unwrap(), row["action"].as_str().unwrap());
        let bound: Vec<&str> = definition.keybindings.iter().filter(|binding| binding.keys == keys).map(|binding| binding.action.action.as_str()).collect();
        assert_eq!(bound, [action], "{keys}");
    }
    for row in rows {
        let command = definition.commands.iter().find(|command| command.id == row["action"].as_str().unwrap()).expect("a shortcut names a declared command");
        assert_eq!(command.label, LocalizedLabel::native(row["en"].as_str().unwrap(), row["de"].as_str().unwrap()), "{}", command.id);
    }
}

#[test]
fn example_command_requires_the_declared_choice() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("example-command.json")).unwrap();
    let definition = super::create_raster_app();
    let command = definition.commands.iter().find(|command| command.id == fixture["command"].as_str().unwrap()).unwrap();
    let argument = command.args.iter().find(|argument| argument.id == fixture["argument"].as_str().unwrap()).unwrap();
    assert!(argument.required);
}
