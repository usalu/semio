//! 🧭️ The command list offers user verbs only, against the neutral fixture.

use super::*;

#[test]
fn the_command_list_offers_no_verb_that_needs_an_object_id() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️palette.json")).unwrap();
    let definitions = edit_command_definitions();
    for (key, offered) in [("hidden", false), ("offered", true)] {
        for id in fixture[key].as_array().unwrap() {
            let id = id.as_str().unwrap();
            let definition = definitions.iter().find(|definition| definition.id == id).unwrap_or_else(|| panic!("{id}: undeclared"));
            assert_eq!(definition.in_palette, offered, "{id}");
        }
    }
}
