use super::*;

#[test]
fn owned_turn_custody_matches_neutral_cases() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("custody-cases.json")).unwrap();
    for case in cases {
        let owner = std::sync::Arc::new(());
        let mut custody = OperationCustody::default();
        assert!(custody.activate(7, &owner, "app"));
        let terminal = case["terminal"].as_str().unwrap();
        if terminal == "before" { custody.terminal(7, 42, 3); }
        assert!(custody.birth(7, &owner, "app", 42, 3));
        if terminal == "after" { custody.terminal(7, 42, 3); }
        if terminal == "foreign" { custody.terminal(8, 42, 3); }
        if terminal == "retire" { custody.retire(7, &owner); }
        assert_eq!(custody.live(7, &owner, 42, 3), case["expected"].as_bool().unwrap(), "{}", case["id"]);
    }
}

#[test]
fn retained_descriptor_is_a_terminal_lane() {
    assert!(terminal_lane(9));
    assert!(terminal_lane(10));
    assert!(terminal_lane(11));
    assert!(!terminal_lane(8));
    assert!(!terminal_lane(12));
}

#[test]
fn foreign_owner_cannot_birth_cancel_or_retire() {
    let owner = std::sync::Arc::new(());
    let foreign = std::sync::Arc::new(());
    let mut custody = OperationCustody::default();
    assert!(custody.activate(7, &owner, "app"));
    assert!(custody.owns(7, &owner));
    assert!(!custody.owns(7, &foreign));
    assert!(!custody.birth(7, &foreign, "app", 42, 3));
    assert!(!custody.birth(7, &owner, "other", 42, 3));
    assert!(custody.birth(7, &owner, "app", 42, 3));
    custody.cancel(7, &foreign, "app", 42, 3);
    custody.retire(7, &foreign);
    assert!(custody.live(7, &owner, 42, 3));
    custody.cancel(7, &owner, "app", 42, 3);
    assert!(!custody.live(7, &owner, 42, 3));
}

#[test]
fn range_owner_contract_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("range-authority.json")).unwrap();
    let rows = fixture["cases"].as_array().unwrap();
    assert!(rows.len() >= 4);
    for row in rows {
        let owner = &row["host"];
        let effect = &row["effect"];
        let accepted = owner["active"].as_bool().unwrap()
            && owner["instance"] == effect["instance"]
            && owner["operation"] == effect["operation"]
            && owner["generation"] == effect["generation"]
            && owner["registeredRequest"] == effect["request"];
        assert_eq!(accepted, row["accepted"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn issued_range_needs_birth_and_exact_live_window_custody() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("range-handoff-order.json")).unwrap();
    for row in rows {
        let owner = Arc::new(());
        let mut windows = WindowRegistry::default();
        let mut custody = OperationCustody::default();
        assert!(custody.activate(7, &owner, "app"));
        let stage = row["stage"].as_str().unwrap();
        if stage != "before" { assert!(custody.birth(7, &owner, "app", 42, 3)); }
        if !matches!(stage, "before" | "born") { assert!(custody.bind_window("plugin", 7, &owner, "app", 42, 3, windows.issue("plugin", 7, "app", "window").unwrap())); }
        match stage {
            "terminal" => custody.terminal(7, 42, 3),
            "window" => windows.revoke(),
            "retired" => custody.retire(7, &owner),
            _ => {}
        }
        assert_eq!(custody.capture(7, &owner, "app", 42, 3).is_some(), row["captured"].as_bool().unwrap(), "{}", row["name"]);
        assert_eq!(custody.capture_mounted(7, 42, 3).is_some(), row["captured"].as_bool().unwrap(), "{}", row["name"]);
        assert!(custody.capture_mounted(8, 42, 3).is_none());
        assert!(custody.capture_mounted(7, 42, 4).is_none());
    }
}

#[test]
fn witness_cannot_survive_terminal_or_activation_replacement() {
    let owner = std::sync::Arc::new(());
    let foreign = std::sync::Arc::new(());
    let mut registry = WindowRegistry::default();
    let mut custody = OperationCustody::default();
    assert!(custody.activate(7, &owner, "app"));
    assert!(custody.birth(7, &owner, "app", 42, 3));
    assert!(custody.capture(7, &owner, "app", 42, 3).is_none());
    assert!(custody.bind_window("plugin", 7, &owner, "app", 42, 3, registry.issue("plugin", 7, "app", "window").unwrap()));
    assert!(custody.capture(7, &foreign, "app", 42, 3).is_none());
    assert!(custody.capture(7, &owner, "other", 42, 3).is_none());
    let witness = custody.capture(7, &owner, "app", 42, 3).unwrap();
    assert!(custody.witness_live(&witness));
    custody.terminal(7, 42, 3);
    assert!(!custody.witness_live(&witness));
    custody.retire(7, &owner);
    assert!(custody.activate(7, &owner, "app"));
    assert!(custody.birth(7, &owner, "app", 42, 3));
    assert!(!custody.witness_live(&witness));
}

#[test]
fn witness_revokes_on_cancel_and_resync() {
    let owner = std::sync::Arc::new(());
    let mut registry = WindowRegistry::default();
    let mut custody = OperationCustody::default();
    assert!(custody.activate(7, &owner, "app"));
    assert!(custody.birth(7, &owner, "app", 42, 3));
    assert!(custody.bind_window("plugin", 7, &owner, "app", 42, 3, registry.issue("plugin", 7, "app", "window").unwrap()));
    let cancelled = custody.capture(7, &owner, "app", 42, 3).unwrap();
    custody.cancel(7, &owner, "app", 42, 3);
    assert!(!custody.witness_live(&cancelled));
    assert!(custody.birth(7, &owner, "app", 43, 3));
    assert!(custody.bind_window("plugin", 7, &owner, "app", 43, 3, registry.issue("plugin", 7, "app", "window").unwrap()));
    let resynced = custody.capture(7, &owner, "app", 43, 3).unwrap();
    custody.refuse(7);
    assert!(!custody.witness_live(&resynced));
}

#[test]
fn duplicate_birth_cannot_reuse_live_authority() {
    let owner = std::sync::Arc::new(());
    let mut registry = WindowRegistry::default();
    let mut custody = OperationCustody::default();
    assert!(custody.activate(7, &owner, "app"));
    assert!(custody.birth(7, &owner, "app", 42, 3));
    assert!(custody.bind_window("plugin", 7, &owner, "app", 42, 3, registry.issue("plugin", 7, "app", "window").unwrap()));
    let witness = custody.capture(7, &owner, "app", 42, 3).unwrap();
    assert!(!custody.birth(7, &owner, "app", 42, 3));
    assert!(!custody.witness_live(&witness));
}

#[test]
fn window_replacement_revokes_operation_witness() {
    let owner = std::sync::Arc::new(());
    let mut registry = WindowRegistry::default();
    let mut custody = OperationCustody::default();
    assert!(custody.activate(7, &owner, "app"));
    assert!(custody.birth(7, &owner, "app", 42, 3));
    assert!(custody.bind_window("plugin", 7, &owner, "app", 42, 3, registry.issue("plugin", 7, "app", "window").unwrap()));
    let witness = custody.capture(7, &owner, "app", 42, 3).unwrap();
    assert!(custody.witness_live(&witness));
    registry.revoke();
    assert!(!custody.witness_live(&witness));
}

#[test]
fn witness_identity_rejects_sibling_and_stale_scope() {
    let owner = std::sync::Arc::new(());
    let sibling = std::sync::Arc::new(());
    let registry = WindowRegistry::default();
    let mut custody = OperationCustody::default();
    assert!(custody.activate(7, &owner, "app"));
    assert!(custody.birth(7, &owner, "app", 42, 3));
    assert!(custody.bind_window("plugin", 7, &owner, "app", 42, 3, registry.issue("plugin", 7, "app", "window").unwrap()));
    let witness = custody.capture(7, &owner, "app", 42, 3).unwrap();
    assert!(witness.has_identity(7, &owner, 42, 3));
    assert!(!witness.has_identity(7, &sibling, 42, 3));
    assert!(!witness.has_identity(8, &owner, 42, 3));
    assert!(!witness.has_identity(7, &owner, 42, 4));
    custody.cancel(7, &owner, "app", 42, 3);
    assert!(!custody.witness_live(&witness));
}

#[test]
fn operation_witness_is_send_and_sync() {
    fn require_send_sync<T: Send + Sync>() {}
    require_send_sync::<OperationWitness>();
    require_send_sync::<RetainedTerminalWitness>();
}

#[test]
fn retained_terminal_handoff_obeys_neutral_cases() {
    use semio_renderer_wgpu_kernel_protocol::TypedOperationResultToken;
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("retained-terminal-cases.json")).unwrap();
    for row in rows {
        let owner = Arc::new(());
        let mut windows = WindowRegistry::default();
        let mut custody = OperationCustody::default();
        assert!(custody.activate(7, &owner, "app"));
        assert!(custody.birth(7, &owner, "app", 42, 3));
        assert!(custody.bind_window("plugin", 7, &owner, "app", 42, 3, windows.issue("plugin", 7, "app", "window").unwrap()));
        let action = row["action"].as_str().unwrap();
        if action == "cancel-before" { custody.cancel(7, &owner, "app", 42, 3); }
        let token = TypedOperationResultToken { receiver: 7, operation: 42, generation: if action == "foreign" { 4 } else { 3 }, sequence: 5, attempt: 2 };
        let witness = custody.retained_terminal(token);
        assert_eq!(witness.is_some(), row["issued"].as_bool().unwrap(), "{}", row["id"]);
        match action {
            "cancel-after" => custody.cancel(7, &owner, "app", 42, 3),
            "window" => windows.revoke(),
            "retire" => custody.retire(7, &owner),
            "refuse" => custody.refuse(7),
            "duplicate" => { assert!(custody.retained_terminal(token).is_none()); },
            _ => {}
        }
        assert_eq!(witness.as_ref().is_some_and(|w| custody.retained_live(w)), row["live"].as_bool().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn window_alias_anchor_survives_revocation_but_not_activation_retirement() {
    let owner = Arc::new(());
    let windows = WindowRegistry::default();
    let mut custody = OperationCustody::default();
    assert!(custody.activate(7, &owner, "app"));
    assert!(custody.birth(7, &owner, "app", 42, 3));
    assert!(custody.bind_window("plugin", 7, &owner, "app", 42, 3, windows.issue("plugin", 7, "app", "window").unwrap()));
    let epoch = custody.active.get(&7).unwrap().epoch;
    assert!(custody.has_window_alias_anchor(7, epoch, 42, 3));
    assert!(!custody.has_window_alias_anchor(7, epoch + 1, 42, 3));
    windows.revoke();
    assert!(custody.has_window_alias_anchor(7, epoch, 42, 3));
    custody.retire(7, &owner);
    assert!(!custody.has_window_alias_anchor(7, epoch, 42, 3));
}
