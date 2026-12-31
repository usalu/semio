use super::*;

#[test]
fn replacement_revokes_storage_and_delivery() {
    for (before, storage, delivery) in [("none", true, true), ("storage", false, false), ("delivery", true, false)] {
        let registry = WindowRegistry::default();
        let witness = registry.issue("plugin", 7, "app", "window").unwrap();
        assert!(!witness.matches("plugin", 8, "app", "window"));
        assert!(!witness.matches("plugin", 7, "app", "foreign"));
        if before == "storage" { registry.revoke(); }
        let stored = witness.matches("plugin", 7, "app", "window");
        assert_eq!(stored, storage);
        if before == "delivery" { registry.revoke(); }
        let delivered = witness.matches("plugin", 7, "app", "window");
        assert_eq!(delivered, delivery);
        println!("LIFECYCLE|{before}|{stored}|{delivered}");
    }
}

#[test]
fn revocation_keeps_other_programs_with_the_same_receiver_live() {
    let registry = WindowRegistry::default();
    let first = registry.issue("plugin-a", 7, "editor", "first").unwrap();
    let second = registry.issue("plugin-b", 7, "editor", "second").unwrap();
    let other_app = registry.issue("plugin-a", 7, "viewer", "third").unwrap();
    assert!(!first.matches("plugin-b", 7, "editor", "first"));
    assert!(!first.matches("plugin-a", 7, "viewer", "first"));
    registry.revoke_program("plugin-a", 7, "editor");
    assert!(!first.matches("plugin-a", 7, "editor", "first"));
    assert!(second.matches("plugin-b", 7, "editor", "second"));
    assert!(other_app.matches("plugin-a", 7, "viewer", "third"));
    for (plugin, app, window, witness) in [("plugin-a", "editor", "first", &first), ("plugin-b", "editor", "second", &second), ("plugin-a", "viewer", "third", &other_app)] {
        println!("CUSTODY|{plugin}|7|{app}|{window}|{}", witness.is_live());
    }
    registry.revoke_window("second");
    assert!(!second.matches("plugin-b", 7, "editor", "second"));
    assert!(other_app.is_live());
}
