use super::*;

#[test]
fn identity_state_and_budget_match_neutral_fixtures() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in rows(&fixture["identity"]) {
        let (derived, _) = derive(&case["seed"]).unwrap();
        let found = json!({
            "agent":derived["agent"]["id"],"client":derived["agent"]["client"],"origin":derived["agent"]["origin"],
            "session":derived["id"],"lane":derived["resources"]["cargo"]["lane"],"testsRoot":derived["resources"]["tests"]["root"],
            "bazel":derived["resources"]["bazel"]["preference"],"nx":derived["resources"]["nx"]["namespace"],"leaseOwner":derived["lease"]["owner"]
        });
        let expected = case["expected"].as_object().unwrap();
        for name in found.as_object().unwrap().keys() { assert_eq!(found[name], expected[name], "{}", case["name"]); }
    }
    for case in rows(&fixture["clientProcess"]) {
        assert_eq!(client_process(text(&case["command"])), case["client"].as_str(), "{}", case["command"]);
    }
    for case in rows(&fixture["state"]) {
        assert_eq!(state(case["facts"]["ageSeconds"].as_f64().unwrap(), case["facts"]["anchorAlive"] == true), text(&case["state"]));
    }
    for case in rows(&fixture["shares"]) {
        let inputs: Vec<_> = rows(&case["rows"]).iter().map(|row| (text(&row["id"]), number(&row["weight"]))).collect();
        assert_eq!(json!(shares(&inputs)), case["shares"]);
    }
}

#[test]
fn store_attaches_without_overwriting_capability_or_open_event() {
    let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let registry = output.join(format!("ns-{}-{}", std::process::id(), now()));
    struct Cleanup(PathBuf);
    impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    let _cleanup = Cleanup(registry.clone());
    let tree = "001122334455";
    let (derived, anchor) = derive(&json!({"agent":"reviewer","ownerPid":23})).unwrap();
    let mut record = open(&registry, tree, derived.clone(), anchor, None, 1000).unwrap();
    let id = record["id"].as_str().unwrap().to_owned();
    record["capability"] = json!({"scopes":["query"],"projects":["dashboard"],"expiresAtMs":4000});
    let file = registry.join(tree).join(format!("{id}.json"));
    atomic(&file, record.to_string().as_bytes(), 0o600).unwrap();
    let reattached = open(&registry, tree, derived, Some(json!({"pid":24,"started":""})), Some(4), 2000).unwrap();
    assert_eq!(reattached["openedAtMs"], 1000);
    assert_eq!(reattached["anchors"], json!([{"pid":23,"started":""},{"pid":24,"started":""}]));
    assert_eq!(reattached["capability"], record["capability"]);
    assert_eq!(reattached["budget"]["weight"], 4);
    assert_eq!(attach(&registry, &format!("{tree}.{id}"), 3000, None).as_ref(), Some(&reattached));
    assert_eq!(attach(&registry, &format!("{tree}.{id}"), 3000, Some("someone-else")), None);
    assert!(attach(&registry, &format!("{tree}.{id}"), 3000, reattached["agent"]["id"].as_str()).is_some());
    assert_eq!(fs::read_to_string(registry.join(tree).join("ledger.jsonl")).unwrap().lines().count(), 1);
    assert_eq!(list(&registry, tree, 3000, |_| false)[0]["shareBasisPoints"], 10000);
    assert_eq!(list(&registry, "001122334456", 3000, |_| false), Vec::<Value>::new());
}

#[test]
fn concurrent_reattaches_preserve_each_owner_anchor() {
    let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let registry = output.join(format!("nc-{}-{}", std::process::id(), now()));
    struct Cleanup(PathBuf);
    impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    let _cleanup = Cleanup(registry.clone());
    let tree = "001122334455";
    std::thread::scope(|scope| {
        for pid in 4000..4004 {
            let registry = &registry;
            scope.spawn(move || {
                let (derived, anchor) = derive(&json!({"agent":"parallel","ownerPid":pid})).unwrap();
                open(registry, tree, derived, anchor, None, 1000).unwrap();
            });
        }
    });
    let rows = list(&registry, tree, 1000, |_| false);
    assert_eq!(rows.len(), 1);
    let mut pids: Vec<_> = super::rows(&rows[0]["session"]["anchors"]).iter().map(|anchor| number(&anchor["pid"])).collect();
    pids.sort_unstable();
    assert_eq!(pids, [4000, 4001, 4002, 4003]);
    assert_eq!(fs::read_to_string(registry.join(tree).join("ledger.jsonl")).unwrap().lines().count(), 1);
}

#[test]
fn close_refuses_live_owners_and_collects_only_gone_records() {
    let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let registry = output.join(format!("nd-{}-{}", std::process::id(), now()));
    struct Cleanup(PathBuf);
    impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    let _cleanup = Cleanup(registry.clone());
    let tree = "001122334455";
    let (derived, anchor) = derive(&json!({"agent":"keeper","ownerPid":23})).unwrap();
    let session = open(&registry, tree, derived, anchor, None, 1000).unwrap();
    let id = text(&session["id"]);
    let live = |pid| pid == 23;
    let token = registry.join(tree).join(format!("{id}.token"));
    fs::write(&token, "fixture").unwrap();
    assert!(matches!(close(&registry, tree, id, 1000, false, false, live, |_| unreachable!()).unwrap(), Close::Busy("live", 23)));
    assert!(matches!(close(&registry, tree, id, 1000, false, true, live, |_| unreachable!()).unwrap(), Close::Absent));
    assert!(token_exists(&registry, &session));
    assert!(matches!(close(&registry, tree, id, 4_000_000, false, true, |_| false, |_| (1, 1)).unwrap(), Close::Complete { released: 1, kept: 1, closed: false, .. }));
    assert!(matches!(close(&registry, tree, id, 4_000_001, false, true, |_| false, |_| (1, 0)).unwrap(), Close::Complete { released: 1, kept: 0, closed: true, .. }));
    assert!(!token_exists(&registry, &session));
    assert!(read(&registry, tree, id).is_none());
    let events: Vec<Value> = fs::read_to_string(registry.join(tree).join("ledger.jsonl")).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(events.iter().map(|event| text(&event["event"])).collect::<Vec<_>>(), ["open", "close", "collect"]);
    assert_eq!(events[2]["reason"], "dead");
}

#[test]
fn last_seen_uses_the_shared_javascript_millisecond_projection() {
    assert_eq!(registry_milliseconds(Duration::new(1_796_246_390, 789_999_961)), 1_796_246_390_790);
    assert_eq!(registry_milliseconds(Duration::new(1_796_246_390, 789_999_000)), 1_796_246_390_789);
}
