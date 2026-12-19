use super::*;
use semio_framework_repo_providers::{ManagementProviders, NullManagementProvider};

fn layout() -> TicketLayout {
    TicketLayout::new("/repo/.🧬semio/🦑️repo")
}

fn service<'a>(store: &'a MemoryTicketStore, tracker: &'a ManagementProviders, clock: &'a FixedClock, events: &'a RecordingEventSink) -> TicketService<'a, MemoryTicketStore, ManagementProviders, FixedClock, RecordingEventSink> {
    TicketService::new(layout(), store, tracker, clock, events)
}

#[test]
fn ticket_id_round_trips_through_both_spellings() {
    let id = TicketId::new(26, 9, 6, "SOME-TICKET");
    assert_eq!(id.id(), "26/09/06/SOME-TICKET");
    assert_eq!(id.rel_path(), "🎆️26/🌙️09/☀️06/SOME-TICKET");
    assert_eq!(TicketId::parse(&id.id()).unwrap(), id);
    assert_eq!(TicketId::parse(&id.rel_path()).unwrap(), id);
    assert_eq!(TicketId::parse("26/09/06/PARENT/CHILD").unwrap().slug, "PARENT/CHILD");
}

#[test]
fn a_title_becomes_an_upper_kebab_slug() {
    assert_eq!(ticket_slug_from_title("Tree Text Short IDs").unwrap(), "TREE-TEXT-SHORT-I-DS");
    assert!(ticket_slug_from_title("   ").is_err());
}

#[test]
fn a_slug_beyond_the_path_policy_is_refused_in_both_languages_and_the_schema_agrees() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).unwrap();
    let policy = &schema["$defs"]["TicketPathPolicy"]["const"];
    assert_eq!(policy["maximumSlugCharacters"].as_u64().unwrap() as usize, TICKET_SLUG_MAXIMUM_CHARACTERS);
    assert_eq!(schema["$defs"]["TicketId"]["properties"]["slug"]["maxLength"].as_u64().unwrap() as usize, TICKET_SLUG_MAXIMUM_CHARACTERS);
    assert!(ensure_ticket_slug_bound(&"A".repeat(TICKET_SLUG_MAXIMUM_CHARACTERS)).is_ok());
    let error = ensure_ticket_slug_bound(&"A".repeat(TICKET_SLUG_MAXIMUM_CHARACTERS + 1)).unwrap_err();
    assert_eq!(error.class, "invalid");
    assert!(error.message.contains("at most 80 are allowed") && error.message.contains("höchstens 80 sind erlaubt"));
    assert!(ticket_slug_from_title(&"word ".repeat(30)).is_err());
}

#[test]
fn the_encoder_html_escapes_the_way_go_does() {
    assert_eq!(go_json_string(">e-"), "\"\\u003ee-\"");
    assert_eq!(go_json_string("<e-"), "\"\\u003ce-\"");
    assert_eq!(go_json_string("a&b"), "\"a\\u0026b\"");
}

#[test]
fn a_document_without_a_status_is_refused() {
    let error = decode_ticket_document("{\"title\":\"x\"}").unwrap_err();
    assert_eq!(error.message, "ticket status must be explicitly \"open\" or \"closed\"");
}

#[test]
fn unknown_members_are_dropped_on_re_encoding() {
    let source = "{\n  \"title\": \"T\",\n  \"status\": \"open\",\n  \"note\": \"kept nowhere\"\n}";
    let ticket = decode_ticket_document(source).unwrap();
    assert_eq!(encode_ticket_document(&ticket), "{\n  \"title\": \"T\",\n  \"status\": \"open\"\n}");
}

#[test]
fn an_open_close_reopen_round_trip_emits_three_events() {
    let store = MemoryTicketStore::new();
    let tracker = ManagementProviders::Null(NullManagementProvider);
    let clock = FixedClock::new(26, 9, 6, "2026-09-06 12:00:00");
    let events = RecordingEventSink::new();
    let service = service(&store, &tracker, &clock, &events);
    let opened = service
        .open(&TicketOpenRequest { emoji: "🎫️".to_string(), title: "Some Ticket".to_string(), prompt: "do it".to_string(), client: "claude-code".to_string(), goal: "🎯g".to_string(), no_issue: true, no_management: true, ..Default::default() })
        .unwrap();
    assert_eq!(opened.id, "26/09/06/SOME-TICKET");
    let closed = service.close(&TicketCloseRequest { id: opened.id, summary: "done".to_string(), files: vec!["a/b.rs".to_string()], no_management: true, bulk: false }).unwrap();
    assert_eq!(closed.status, "closed");
    let id = TicketId::parse(&closed.id).unwrap();
    let reopened = service.reopen(&TicketReopenRequest { id: closed.id, prompt: "again".to_string(), client: "claude-code".to_string(), no_management: true, ..Default::default() }).unwrap();
    assert_eq!(reopened.status, "open");
    let folder = service.layout.ticket_dir(&id);
    assert_eq!(store.paths().into_iter().filter(|path| path.starts_with(&format!("{folder}/"))).collect::<Vec<String>>(), vec![service.layout.document_path(&id)]);
    assert_eq!(events.recorded().iter().map(|event| event.kind.clone()).collect::<Vec<String>>(), vec!["ticket.open.ended", "ticket.close.ended", "ticket.reopen.ended"]);
}

#[test]
fn a_failed_reopen_save_leaves_the_ticket_closed() {
    let store = MemoryTicketStore::new();
    let tracker = ManagementProviders::Null(NullManagementProvider);
    let clock = FixedClock::new(26, 9, 6, "2026-09-06 12:00:00");
    let events = RecordingEventSink::new();
    let service = service(&store, &tracker, &clock, &events);
    let opened = service
        .open(&TicketOpenRequest { emoji: "🎫️".to_string(), title: "Rollback".to_string(), prompt: "p".to_string(), client: "claude-code".to_string(), goal: "🎯g".to_string(), no_issue: true, no_management: true, ..Default::default() })
        .unwrap();
    let id = TicketId::parse(&opened.id).unwrap();
    service.close(&TicketCloseRequest { id: opened.id.clone(), summary: "s".to_string(), files: vec!["a.rs".to_string()], no_management: true, bulk: false }).unwrap();
    store.fail_write(&service.layout.document_path(&id), "disk is full");
    let error = service.reopen(&TicketReopenRequest { id: opened.id, prompt: "again".to_string(), client: "claude-code".to_string(), no_management: true, ..Default::default() }).unwrap_err();
    assert_eq!(error.message, "disk is full");
    assert_eq!(service.read(&id).unwrap().status, TicketStatus::Closed);
}

#[test]
fn a_hunk_stream_becomes_line_numbers() {
    let diff = "diff --git a/x.rs b/x.rs\n--- a/x.rs\n+++ b/x.rs\n@@ -1,2 +1,3 @@\n";
    let parsed = parse_diff_lines(diff);
    assert_eq!(parsed["x.rs"].removed, vec![1, 2]);
    assert_eq!(parsed["x.rs"].added, vec![1, 2, 3]);
}

#[test]
fn newest_ticket_ignores_invalid_documents_and_orders_historical_matches() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/newest-ticket.json")).unwrap();
    let store = MemoryTicketStore::new();
    let tracker = ManagementProviders::Null(NullManagementProvider);
    let clock = FixedClock::new(26, 2, 4, "2026-02-04 12:00:00");
    let events = RecordingEventSink::new();
    let service = service(&store, &tracker, &clock, &events);
    for row in fixture["rows"].as_array().unwrap() {
        let id = TicketId::parse(row["id"].as_str().unwrap()).unwrap();
        let data = if row["invalid"] == true { "{".into() } else { serde_json::json!({"title":row["title"],"status":"closed"}).to_string() };
        store.seed_file(&service.layout.document_path(&id), &data);
    }
    for query in fixture["queries"].as_array().unwrap() {
        let title = service.find_by_slug(query["slug"].as_str().unwrap()).ok().map(|ticket| ticket.title);
        assert_eq!(serde_json::json!(title), query["title"]);
    }
    assert_eq!(service.latest().unwrap().title, fixture["latest"]);
}

#[test]
fn opened_child_tickets_are_visible_and_ticket_artifacts_stay_opaque() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/child-tickets.json")).unwrap();
    let store = MemoryTicketStore::new();
    let tracker = ManagementProviders::Null(NullManagementProvider);
    let clock = FixedClock::new(26, 2, 3, "2026-02-03 12:00:00");
    let events = RecordingEventSink::new();
    let service = service(&store, &tracker, &clock, &events);
    let id = |slug: &str| TicketId::new(26, 2, 3, slug);
    for row in fixture["open"].as_array().unwrap() {
        let slug = row["slug"].as_str().unwrap();
        let outcome = service.open(&TicketOpenRequest {
            emoji: "🎫️".into(), title: row["title"].as_str().unwrap().into(), parent: row["parent"].as_str().unwrap().into(),
            client: "codex".into(), goal: "proof".into(), no_issue: true, no_management: true, ..Default::default()
        }).unwrap();
        assert_eq!(outcome.id, id(slug).id());
    }
    for row in fixture["hidden"].as_array().unwrap() {
        let candidate = id(row["slug"].as_str().unwrap());
        store.seed_file(&service.layout.document_path(&candidate), &serde_json::json!({"title":"Artifact","status":"open","parent":row["parent"]}).to_string());
        assert!(service.read_listed(&candidate).is_err());
    }
    let linked = fixture["linked"].as_array().unwrap();
    store.seed_symlink(&service.layout.ticket_dir(&id(linked[0].as_str().unwrap())));
    store.seed_symlink(&service.layout.document_path(&id(linked[1].as_str().unwrap())));
    for slug in linked.iter().map(|value| value.as_str().unwrap()) {
        assert!(service.read_listed(&id(slug)).is_err());
    }
    let slugs = |rows: Vec<Ticket>| serde_json::json!(rows.into_iter().map(|row| row.slug).collect::<Vec<_>>());
    assert_eq!(slugs(service.list(Some(26), Some(2), Some(3)).unwrap()), fixture["listed"]);
    assert_eq!(service.latest().unwrap().slug, fixture["latest"]);
    assert_eq!(service.find_by_slug("DEEP-PROOF").unwrap().parent, "FAMILY/WORK");
    assert_eq!(service.read_listed(&id("FAMILY/WORK")).unwrap().parent, "FAMILY");
    let mut scoped = Vec::new();
    service.visit_page([Some(26), Some(2), Some(4)], None, || true, |row| { scoped.push(row); true });
    assert!(scoped.is_empty());
    for (after, field) in [("FAMILY","afterParent"), ("FAMILY/WORK","afterChild"), ("FAMILY/WORK/DEEP-PROOF","afterGrandchild")] {
        let mut rows = Vec::new();
        service.visit_page([Some(26), Some(2), Some(3)], Some(&id(after)), || true, |row| { rows.push(row); true });
        assert_eq!(slugs(rows), fixture[field]);
    }

    store.remove_file(&service.layout.ticket_dir(&id(linked[0].as_str().unwrap()))).unwrap();
    store.remove_file(&service.layout.document_path(&id(linked[1].as_str().unwrap()))).unwrap();
    let rename = TicketChangeRequest { id: id("FAMILY").id(), title: Some(fixture["retitle"]["title"].as_str().unwrap().into()), no_management: true, ..Default::default() };
    let child = fixture["retitle"]["child"].as_str().unwrap();
    let grandchild = fixture["retitle"]["grandchild"].as_str().unwrap();
    let family = fixture["retitle"]["slug"].as_str().unwrap();
    let failed = service.layout.document_path(&id(grandchild));
    store.fail_write(&failed, "descendant write refused");
    assert!(service.change(&rename).unwrap_err().message.contains("descendant write refused"));
    assert_eq!(slugs(service.list(Some(26), Some(2), Some(3)).unwrap()), fixture["listed"]);
    store.clear_failure(&failed);
    assert_eq!(service.change(&rename).unwrap().id, id(family).id());
    assert_eq!(service.read_listed(&id(child)).unwrap().parent, family);
    assert_eq!(service.read_listed(&id(grandchild)).unwrap().parent, child);
    assert!(service.read_listed(&id("FAMILY/WORK")).is_err());
}

#[test]
fn whole_ticket_inventory_keeps_order_and_parent_laws() {
    struct Directory(std::path::PathBuf);
    impl Drop for Directory {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = Directory(artifacts.join(format!("ticket-day-list-{}", std::process::id())));
    std::fs::create_dir_all(&root.0).unwrap();
    let layout = TicketLayout::new(root.0.to_str().unwrap());
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/whole-ticket-list.json")).unwrap();
    for doc in fixture["documents"].as_array().unwrap() {
        let slug = doc["slug"].as_str().unwrap();
        let id = TicketId::new(doc["year"].as_i64().unwrap(), doc["month"].as_i64().unwrap(), doc["day"].as_i64().unwrap(), slug);
        let path = std::path::PathBuf::from(layout.document_path(&id));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let title = doc["title"].as_str().unwrap();
        let document = serde_json::json!({"title":title,"parent":doc["parent"],"status":"open"});
        std::fs::write(path, if title == "invalid" { "wrong".into() } else { document.to_string() }).unwrap();
    }
    let store = FileTicketStore::new();
    let service = TicketService::new(layout, &store, &NullIssueTracker, &SystemClock, &CoordinatorEventSink);
    let parallel = service.list_whole_while(|| true).unwrap();
    assert_eq!(parallel, service.list(None, None, None).unwrap());
    assert_eq!(serde_json::json!(parallel.iter().map(|ticket| &ticket.slug).collect::<Vec<_>>()), fixture["ordered"]);
    assert!(service.list_whole_while(|| false).is_none());
    let checks = std::sync::atomic::AtomicUsize::new(0);
    assert!(service.list_whole_while(|| checks.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 12).is_none());
    assert!(checks.load(std::sync::atomic::Ordering::Relaxed) >= 13);
}
