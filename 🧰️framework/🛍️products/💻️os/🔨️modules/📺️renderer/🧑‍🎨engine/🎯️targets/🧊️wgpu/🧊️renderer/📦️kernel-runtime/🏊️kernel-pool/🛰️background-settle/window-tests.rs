use super::*;

#[test]
fn remounts_never_reuse_the_original_window_scope() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("window-remount-cases.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let registry = WindowRegistry::default();
        let old = registry.issue("plugin", 7, "editor", "pane").unwrap();
        match row["revoke"].as_str().unwrap() {
            "window" => registry.revoke_window("pane"),
            "program" => registry.revoke_program("plugin", 7, "editor"),
            "none" => {},
            _ => panic!("unknown remount case"),
        }
        let new = registry.issue("plugin", 7, "editor", "pane").unwrap();
        assert_eq!(old.is_live(), row["oldLive"].as_bool().unwrap(), "{}", row["id"]);
        assert_eq!(new.is_live(), row["newLive"].as_bool().unwrap(), "{}", row["id"]);
        assert_eq!(old.same_live_scope(&new), row["sameScope"].as_bool().unwrap(), "{}", row["id"]);
    }
}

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
    assert!(live.shares_issued_backing(&cloned));
    registry.revoke_program("block", 31, "viewer");
    assert!(live.is_live() && cloned.is_live());
    registry.revoke_window("world");
    assert!(!live.is_live() && !cloned.is_live());
}

#[test]
fn retirement_requires_the_same_issued_backing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("window-retirement-cases.json")).unwrap();
    let registry = WindowRegistry::default();
    for row in fixture["bindings"].as_array().unwrap() {
        let issued = registry.issue("block", 31, "editor", "world").unwrap();
        let other = registry.issue("block", 31, "editor", "world").unwrap();
        let bound = issued.clone().with_document(4, "local:panel", "panel-document").unwrap();
        let rebound = issued.clone().with_document(4, "local:panel", "panel-document").unwrap();
        let other_bound = other.clone().with_document(4, "local:panel", "panel-document").unwrap();
        let left = if row[2].is_null() { &issued } else { &bound };
        let right = match (row[3].as_u64().unwrap(), row[4].as_u64()) {
            (1, None) => &issued,
            (1, Some(1)) => &bound,
            (1, Some(2)) => &rebound,
            (2, Some(1)) => &other_bound,
            _ => panic!("invalid backing fixture {row}"),
        };
        if row[5].as_bool().unwrap() {
            registry.revoke_window("world");
            assert!(!left.same_live_scope(right));
        }
        assert_eq!(left.shares_issued_backing(right), row[6].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn funded_window_scope_follows_original_registry_and_source_through_last_release() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("window-funded-cases.json")).unwrap();
    let grant = RetainedCloneGrant {
        maximum_items: 10_000, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20, maximum_depth: 64,
    };
    let registry = WindowRegistry::default();
    let scope = &fixture["scope"];
    let plugin = scope["plugin"].as_str().unwrap();
    let app = scope["app"].as_str().unwrap();
    let window = scope["window"].as_str().unwrap();
    let instance = scope["instance"].as_u64().unwrap() as u32;

    for row in fixture["cases"].as_array().unwrap() {
        let closing = row[1].as_bool().unwrap();
        let revoked = row[2].as_bool().unwrap();
        let foreign = row[3].as_bool().unwrap();
        let aliases = row[4].as_u64().unwrap();
        let allowed = row[5].as_bool().unwrap();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), grant, || Some(0), u64::MAX, 1_000);
        caller.retain_dispatch().unwrap();
        let mut owner = None;
        let denied_start = caller.with_source_effect(grant, |effect| {
            let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..effect.grant() };
            let mut effect = effect.reborrow(denied, 1).unwrap();
            registry.begin_funded_window(plugin,instance,app,window,&mut owner,&mut effect).unwrap()
        }).ok().unwrap();
        assert_eq!(denied_start.progress(), Default::default());
        assert!(owner.is_none());
        let lock = registry.funded.lock().unwrap();
        let contended = caller.with_source_effect(grant, |effect|
            registry.begin_funded_window(plugin,instance,app,window,&mut owner,effect).unwrap()
        ).ok().unwrap();
        assert_eq!(contended.progress(), Default::default());
        assert!(owner.is_none());
        drop(lock);
        let start = caller.with_source_effect(grant, |effect|
            registry.begin_funded_window(plugin,instance,app,window,&mut owner,effect).unwrap()
        ).ok().unwrap();
        assert!(matches!(start,RetainedCloneStep::Complete(_)));
        let owner = owner.as_mut().unwrap();

        let allocation = caller.with_source_effect(grant, |effect| owner.advance(&registry,effect).unwrap()).ok().unwrap();
        let allocated = allocation.progress().retained_capacity_bytes;
        assert!(allocated > 0);
        let publication = caller.with_source_effect(grant, |effect| owner.advance(&registry,effect).unwrap()).ok().unwrap();
        assert!(matches!(publication,RetainedCloneStep::Progress(_)));
        if revoked && !closing { registry.revoke_window(window); }
        let registered = caller.with_source_effect(grant, |effect| owner.advance(&registry,effect)).ok().unwrap();
        if !closing { assert_eq!(registered.is_ok(),allowed,"{}",row[0]); }
        if registered.is_ok() {
            assert!(owner.witness().unwrap().matches(plugin,instance,app,window));
        } else { assert!(owner.witness().is_none()); }

        if foreign {
            let mut stranger = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), grant, || Some(0), u64::MAX, 1_000);
            stranger.retain_dispatch().unwrap();
            let refused = stranger.with_source_effect(grant, |effect| owner.begin_close(&registry,effect)).ok().unwrap();
            assert_eq!(refused.is_ok(),allowed,"{}",row[0]);
            assert!(owner.witness().is_some());
            stranger.retire(grant);
        }

        let alias = (aliases > 0).then(|| owner.witness().unwrap().clone());
        if revoked && closing { registry.revoke_window(window); }
        assert!(caller.with_source_effect(grant, |effect| owner.begin_close(&registry,effect).unwrap()).ok().unwrap());
        assert!(owner.witness().is_none());
        if registered.is_ok() {
            let remove = caller.with_source_effect(grant, |effect| owner.close(&registry,effect).unwrap()).ok().unwrap();
            assert_eq!(remove.progress().released_bytes,0);
        }
        let denied_close = caller.with_source_effect(grant, |effect| {
            let refuse_release = RetainedCloneGrant { maximum_release_bytes:0,..effect.grant() };
            let mut effect = effect.reborrow(refuse_release,1).unwrap();
            owner.close(&registry,&mut effect).unwrap()
        }).ok().unwrap();
        assert_eq!(denied_close.progress().released_bytes,0);
        if let Some(alias)=alias {
            assert!(!alias.is_live());
            let held = caller.with_source_effect(grant, |effect| owner.close(&registry,effect).unwrap()).ok().unwrap();
            assert_eq!(matches!(held,RetainedCloneStep::Complete(_)),allowed,"{}",row[0]);
            assert_eq!(held.progress().released_bytes,0);
            drop(alias);
        }
        let final_close = caller.with_source_effect(grant, |effect| owner.close(&registry,effect).unwrap()).ok().unwrap();
        assert!(matches!(final_close,RetainedCloneStep::Complete(_)));
        assert_eq!(final_close.progress().released_bytes,allocated);
        assert!(owner.terminal_is_empty());
        caller.retire(grant);
    }
}
