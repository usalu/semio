use super::*;
use serde_json::{json, Value};

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/listing-index.json")).unwrap()
}

fn expected(service: &TicketService<'_, impl TicketStore, impl IssueTracker, impl Clock, impl EventSink>) -> Vec<Ticket> {
    service.list(None, None, None).unwrap().into_iter().map(|ticket| {
        let prompt = if ticket.description.is_empty() { ticket.interactions.first().map(|row| row.prompt.clone()).unwrap_or_default() } else { ticket.description.clone() };
        Ticket { description: prompt, summary: String::new(), management: None, plan: None, sessions: Vec::new(), interactions: Vec::new(), agents: Vec::new(), ..ticket }
    }).collect()
}

fn id(date: &Value, slug: &str) -> TicketId {
    TicketId::new(date[0].as_i64().unwrap(), date[1].as_i64().unwrap(), date[2].as_i64().unwrap(), slug)
}

#[test]
fn the_listing_index_answers_exactly_the_full_listing_through_every_change() {
    let fixture = fixture();
    let cache = fixture["cache"].as_str().unwrap();
    let store = MemoryTicketStore::new();
    let (tracker, clock, events) = (NullIssueTracker, FixedClock::new(26, 12, 1, "2026-12-01 10:00:00"), RecordingEventSink::new());
    let service = TicketService::new(TicketLayout::new("/repo/.🧬semio/🦑️repo"), &store, &tracker, &clock, &events);
    for step in fixture["steps"].as_array().unwrap() {
        for row in step["write"].as_array().into_iter().flatten() {
            let date = row.get("date").unwrap_or(&fixture["date"]);
            store.seed_file(&service.layout.document_path(&id(date, row["slug"].as_str().unwrap())), &row["doc"].to_string());
        }
        for slug in step["remove"].as_array().into_iter().flatten() {
            store.remove_tree(&service.layout.ticket_dir(&id(&fixture["date"], slug.as_str().unwrap()))).unwrap();
        }
        let before = store.metadata(cache).map(|row| row.modified);
        let listed = service.summaries_while(cache, None, None, None, |_| true, || true).unwrap();
        let name = step["name"].as_str().unwrap();
        assert_eq!(json!(listed.iter().map(|row| &row.slug).collect::<Vec<_>>()), step["listed"], "{name}");
        assert_eq!(listed, expected(&service), "{name}");
        assert_eq!(store.metadata(cache).map(|row| row.modified) != before, step["written"] == true, "{name}");
        for slug in ["ALPHA", "BETA", "GAMMA", "DELTA", "ALPHA/BETA", "EPSILON", "MISSING"] {
            let direct = service.find_by_slug(slug);
            assert_eq!(service.find_by_slug_indexed(cache, slug).map_err(|error| error.class), direct.map_err(|error| error.class), "{name} {slug}");
        }
        let again = service.summaries_while(cache, None, None, None, |_| true, || true).unwrap();
        assert_eq!(again, listed, "{name}");
        let detailed = service.interactions_while(cache, || true).unwrap();
        let full: Vec<_> = service.list(None, None, None).unwrap().into_iter().map(|row| (row.slug, row.goal, row.interactions)).collect();
        assert_eq!(detailed.into_iter().map(|row| (row.slug, row.goal, row.interactions)).collect::<Vec<_>>(), full, "{name} interactions");
    }
    let listed = service.summaries_while(cache, None, None, None, |_| true, || true).unwrap();
    for (slug, prompt) in fixture["prompts"].as_object().unwrap() {
        if let Some(row) = listed.iter().find(|row| &row.slug == slug) { assert_eq!(&row.description, prompt); }
    }
    let narrowed = service.summaries_while(cache, Some(26), Some(12), Some(2), |_| true, || true).unwrap();
    assert_eq!(narrowed.iter().map(|row| row.slug.as_str()).collect::<Vec<_>>(), ["EPSILON"]);
    assert_eq!(service.summaries_while(cache, None, None, None, |slug| slug.starts_with('E'), || true).unwrap().len(), 1);
    assert!(service.summaries_while(cache, None, None, None, |_| true, || false).is_none());
    store.write(cache, "not json").unwrap();
    assert_eq!(service.summaries_while(cache, None, None, None, |_| true, || true).unwrap(), expected(&service));
}

#[test]
fn lifecycle_events_refresh_the_day_they_touch() {
    let fixture = fixture();
    let cache = fixture["cache"].as_str().unwrap();
    let store = MemoryTicketStore::new();
    let (tracker, clock, events) = (NullIssueTracker, FixedClock::new(26, 12, 1, "2026-12-01 10:00:00"), RecordingEventSink::new());
    let service = TicketService::new(TicketLayout::new("/repo/.🧬semio/🦑️repo"), &store, &tracker, &clock, &events).with_index(cache);
    let opened = service.open(&TicketOpenRequest { emoji: "🎫️".into(), title: "Index Proof".into(), client: "codex".into(), goal: "proof".into(), prompt: "prove it".into(), no_issue: true, no_management: true, ..Default::default() }).unwrap();
    let stamp = store.metadata(cache).unwrap().modified;
    let listed = service.summaries_while(cache, None, None, None, |_| true, || true).unwrap();
    assert_eq!(listed, expected(&service));
    assert_eq!(listed[0].description, "prove it");
    assert_eq!(store.metadata(cache).unwrap().modified, stamp);
    service.close(&TicketCloseRequest { id: opened.id.clone(), summary: "done".into(), files: vec!["a.rs".into()], no_management: true, ..Default::default() }).unwrap();
    let stamp = store.metadata(cache).unwrap().modified;
    let listed = service.summaries_while(cache, None, None, None, |_| true, || true).unwrap();
    assert_eq!(listed[0].status, TicketStatus::Closed);
    assert_eq!(listed, expected(&service));
    assert_eq!(store.metadata(cache).unwrap().modified, stamp);
}

#[test]
fn parallel_summaries_on_the_filesystem_equal_the_full_listing_and_follow_edits() {
    struct Directory(std::path::PathBuf);
    impl Drop for Directory {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/whole-ticket-list.json")).unwrap();
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = Directory(artifacts.join(format!("tix-{}", std::process::id())));
    std::fs::create_dir_all(&root.0).unwrap();
    let layout = TicketLayout::new(root.0.to_str().unwrap());
    let cache = root.0.join("c").join("t.json").to_str().unwrap().replace('\\', "/");
    let write = |doc: &Value| {
        let path = std::path::PathBuf::from(layout.document_path(&TicketId::new(doc["year"].as_i64().unwrap(), doc["month"].as_i64().unwrap(), doc["day"].as_i64().unwrap(), doc["slug"].as_str().unwrap())));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let title = doc["title"].as_str().unwrap();
        std::fs::write(path, if title == "invalid" { "wrong".into() } else { json!({"title": title, "parent": doc["parent"], "status": "open"}).to_string() }).unwrap();
    };
    for doc in fixture["documents"].as_array().unwrap() { write(doc); }
    let store = FileTicketStore::new();
    let service = TicketService::new(layout.clone(), &store, &NullIssueTracker, &SystemClock, &CoordinatorEventSink);
    let slugs = |rows: &[Ticket]| json!(rows.iter().map(|row| row.slug.as_str()).collect::<Vec<_>>());
    for round in 0..2 {
        let rows = service.summaries_parallel_while(&cache, None, None, None, |_| true, || true).unwrap();
        assert_eq!(slugs(&rows), fixture["ordered"], "round {round}");
        assert_eq!(rows, expected(&service), "round {round}");
    }
    let mut changed = fixture["documents"][0].clone();
    changed["title"] = json!("Edited late ticket");
    std::thread::sleep(std::time::Duration::from_millis(20));
    write(&changed);
    let rows = service.summaries_parallel_while(&cache, None, None, None, |_| true, || true).unwrap();
    assert_eq!(rows.last().unwrap().title, "Edited late ticket");
    assert_eq!(rows, expected(&service));
    std::fs::remove_dir_all(service.layout.day_dir(26, 12, 3)).unwrap();
    let rows = service.summaries_parallel_while(&cache, None, None, None, |_| true, || true).unwrap();
    assert_eq!(slugs(&rows), json!(["END", "PARENT", "PARENT/CHILD", "PREFIX/MIDDLE"]));
    assert!(service.summaries_parallel_while(&cache, None, None, None, |_| true, || false).is_none());
    let detailed = |rows: Vec<Ticket>| rows.into_iter().map(|row| (row.slug, row.interactions)).collect::<Vec<_>>();
    let full = service.list(None, None, None).unwrap();
    assert_eq!(detailed(service.interactions_parallel_while(&cache, || true).unwrap()), detailed(full));
    assert!(service.interactions_parallel_while(&cache, || false).is_none());
}
