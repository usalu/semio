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

#[test]
fn range_document_binding_obeys_neutral_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("window-document-cases.json")).unwrap();
    let binding = &fixture["binding"];
    let generation = binding["generation"].as_u64().unwrap();
    let actor = binding["actor"].as_str().unwrap();
    let document = binding["document"].as_str().unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let registry = WindowRegistry::default();
        let original = registry.issue("plugin", 7, "app", "world").unwrap();
        let original = if row["unbound"].as_bool().unwrap_or(false) {
            original
        } else {
            original.with_document(generation, actor, document).unwrap()
        };
        let held = original.clone();
        if row["revoked"].as_bool().unwrap_or(false) {
            registry.revoke_window("world");
        }
        let current_generation = row["generation"].as_u64().unwrap_or(generation);
        let current_actor = row["actor"].as_str().unwrap_or(actor);
        let current_document = row["document"].as_str().unwrap_or(document);
        assert_eq!(
            held.matches_document(current_generation, current_actor, current_document),
            row["accepted"].as_bool().unwrap(),
            "{row}",
        );
    }
    let registry = WindowRegistry::default();
    let window = || registry.issue("plugin", 7, "app", "world").unwrap();
    assert!(window().with_document(0, actor, document).is_none());
    assert!(window().with_document(4, "", document).is_none());
    assert!(window().with_document(4, actor, &"x".repeat(513)).is_none());
    assert!(window().with_document(generation, actor, document).unwrap()
        .with_document(generation + 1, actor, document).is_none());
}

#[test]
fn witness_clones_share_the_issued_window_identity() {
    let registry = WindowRegistry::default();
    let live = registry.issue("block", 31, "editor", "world").unwrap();
    let cloned = live.clone();
    assert!(Arc::ptr_eq(&live.window, &cloned.window));
    registry.revoke_program("block", 31, "viewer");
    assert!(live.is_live() && cloned.is_live());
    registry.revoke_window("world");
    assert!(!live.is_live() && !cloned.is_live());
}
