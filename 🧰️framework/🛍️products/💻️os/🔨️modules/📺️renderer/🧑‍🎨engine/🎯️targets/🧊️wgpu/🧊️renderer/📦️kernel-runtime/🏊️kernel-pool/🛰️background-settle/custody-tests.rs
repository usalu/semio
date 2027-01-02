use super::*;

#[test]
fn quoted_activation_authorization_observes_original_source_and_remount() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;
    let law: serde_json::Value = serde_json::from_str(include_str!("activation-quoted-cases.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 100, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    let registry = Mutex::new(OperationCustody::default());
    let owner = Arc::new(()); let foreign = Arc::new(());
    assert!(registry.lock().unwrap().activate(31, &owner, "editor"));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), grant, || Some(0), u64::MAX, 10_000);
    caller.retain_dispatch().unwrap();
    let denied = caller.with_source_effect(grant, |effect| {
        let mut narrow = effect.reborrow(grant, 1).unwrap();
        try_owns_quoted_in(&registry, 31, &owner, "editor", &mut narrow).unwrap()
    }).ok().unwrap();
    assert_eq!(denied, None);
    let lock = registry.lock().unwrap();
    let contended = caller.with_source_effect(grant, |effect| try_owns_quoted_in(&registry, 31, &owner, "editor", effect).unwrap()).ok().unwrap();
    assert_eq!(contended, None); drop(lock);
    for row in law["cases"].as_array().unwrap() {
        let selected = if row["owner"].as_str().unwrap() == "original" { &owner } else { &foreign };
        let actual = caller.with_source_effect(grant, |effect| try_owns_quoted_in(&registry, row["instance"].as_u64().unwrap() as u32, selected, row["app"].as_str().unwrap(), effect).unwrap()).ok().unwrap();
        assert_eq!(actual, Some(row["allowed"].as_bool().unwrap()), "{}", row["id"]);
    }
    { let mut held = registry.lock().unwrap(); held.retire(31, &owner); assert!(held.activate(31, &foreign, "editor")); }
    assert_eq!(caller.with_source_effect(grant, |effect| try_owns_quoted_in(&registry, 31, &owner, "editor", effect).unwrap()).ok().unwrap(), Some(false));
    assert_eq!(caller.with_source_effect(grant, |effect| try_owns_quoted_in(&registry, 31, &foreign, "editor", effect).unwrap()).ok().unwrap(), Some(true));
}

#[test]
fn old_preview_activation_stays_retired_when_the_instance_id_is_reused() {
    let instance = 9_181;
    let previous = Arc::new(());
    let current = Arc::new(());
    assert!(activate(instance, &previous, "acoustic"));
    let old = preview_activation(instance).unwrap();
    assert!(old.is_live());
    retire(instance, &previous);
    assert!(!old.is_live());
    assert!(activate(instance, &current, "acoustic"));
    let new = preview_activation(instance).unwrap();
    assert!(new.is_live());
    assert!(!old.is_live());
    retire(instance, &current);
    assert!(!new.is_live());
}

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

#[test]
fn inline_terminal_cannot_be_recovered_by_post_return_birth() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("early-terminal-cases.json")).unwrap();
    for row in rows {
        let owner = Arc::new(());
        let windows = WindowRegistry::default();
        let mut custody = OperationCustody::default();
        assert!(custody.activate(7, &owner, "app"));
        let order = row["order"].as_str().unwrap();
        if order == "before-birth" { custody.terminal(7, 42, 3); }
        if order == "foreign" { custody.terminal(7, 42, 4); }
        assert!(custody.birth(7, &owner, "app", 42, 3));
        let bound = custody.bind_window("plugin", 7, &owner, "app", 42, 3, windows.issue("plugin", 7, "app", "window").unwrap());
        assert_eq!(bound, row["bind"].as_bool().unwrap(), "{}", row["id"]);
        if order == "after-bind" { custody.terminal(7, 42, 3); }
        assert_eq!(custody.capture(7, &owner, "app", 42, 3).is_some(), row["live"].as_bool().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn staged_activation_lookup_preserves_contention_and_exact_scope() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("staged-activation-cases.json")).unwrap();
    let owner = Arc::new(());
    let other = Arc::new(());
    for row in rows.as_array().unwrap() {
        let local = Mutex::new(OperationCustody::default());
        assert!(local.lock().unwrap().activate(31, &owner, "editor"));
        if row[5].as_bool().unwrap() { local.lock().unwrap().retire(31, &owner); }
        let held = row[4].as_bool().unwrap().then(|| local.lock().unwrap());
        let offered = if row[3].as_bool().unwrap() { &owner } else { &other };
        let observed = match try_owns_in(&local, row[1].as_u64().unwrap() as u32, offered, row[2].as_str().unwrap()) {
            Some(true) => "owned",
            Some(false) => "refused",
            None => "pending",
        };
        assert_eq!(observed, row[6].as_str().unwrap(), "{}", row[0]);
        drop(held);
    }
}
