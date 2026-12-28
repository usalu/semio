//! 🧪️ Every key a command source refuses with has its own notice in both languages.

use super::*;

#[test]
fn every_refusal_of_the_command_sources_has_a_translated_notice() {
    let sources = [
        include_str!("../../../../../✏️editor/🎮️commands/🦀️.rs"),
        include_str!("../../../../../✏️editor/🎮️commands/🎚️properties/🦀️.rs"),
        include_str!("../../../../../✏️editor/🎮️commands/📥️import/🦀️.rs"),
        include_str!("../../../../../✏️editor/🎮️commands/🧰️records/🦀️.rs"),
        include_str!("../../../👓️view/🦀️.rs"),
        include_str!("../../../../../✏️editor/🧭️edit-rules/🦀️.rs"),
    ];
    for key in sources.iter().flat_map(|source| source.split("refuse(\"").skip(1)).filter_map(|rest| rest.split('"').next()) {
        assert!(REFUSALS.iter().any(|row| row.1 == key), "{key}");
    }
    assert!(REFUSALS.iter().all(|row| row.2 != row.3 && !row.3.is_empty()));
    assert_eq!(notices().len(), REFUSALS.iter().map(|row| row.0).collect::<std::collections::BTreeSet<_>>().len());
}
