use super::*;

fn claim(session: &str, handles: &[&str]) -> ExtensionClaim {
    ExtensionClaim { session: session.to_string(), handles: handles.iter().map(|handle| handle.to_string()).collect() }
}

#[test]
fn many_changes_in_two_sessions_stay_bounded_and_keep_every_live_object() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🔣️extension-claims.json")).unwrap();
    let ledger_row = &fixture["ledger"];
    let sessions: Vec<&str> = ledger_row["sessions"].as_array().unwrap().iter().map(|session| session.as_str().unwrap()).collect();
    let (mut ledger, mut store) = (ExtensionClaimLedger::default(), BTreeSet::<String>::new());
    let mut shown: BTreeMap<&str, String> = BTreeMap::new();
    for change in 0..ledger_row["changes"].as_u64().unwrap() {
        for session in &sessions {
            ledger.begin(session, || store.clone());
            let made = format!("{session}:{change}");
            store.insert(made.clone());
            let other = sessions.iter().find(|other| *other != session).unwrap();
            if let Some(held) = shown.get(other) {
                let kept = ledger.claim(&claim(other, &[held]), &store);
                store.retain(|handle| kept.contains(handle));
                assert!(store.contains(&made), "an unfinished evaluation keeps what it made");
            }
            let kept = ledger.claim(&claim(session, &[&made]), &store);
            store.retain(|handle| kept.contains(handle));
            shown.insert(session, made);
            assert!(shown.values().all(|handle| store.contains(handle)));
            assert!(store.len() <= ledger_row["maximumKept"].as_u64().unwrap() as usize, "change {change}");
        }
    }
    for (closed, session) in sessions.iter().enumerate() {
        let kept = ledger.claim(&claim(session, &[]), &store);
        store.retain(|handle| kept.contains(handle));
        assert_eq!(store.len(), sessions.len() - closed - 1);
    }
}

#[test]
fn the_reserved_payload_is_read_or_refused() {
    assert_eq!(ExtensionClaim::parse(br#"{"session":"flow#1","handles":["a"]}"#).unwrap(), claim("flow#1", &["a"]));
    for bad in [&br#"{"handles":[]}"#[..], br#"{"session":"","handles":[]}"#, br#"{"session":"flow#1"}"#, br#"{"session":"flow#1","handles":[1]}"#] {
        assert_eq!(ExtensionClaim::parse(bad).unwrap_err().code.0, "extension.claims.bad-request");
    }
}
