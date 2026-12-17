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
        assert_eq!(json!(detailed.iter().map(|row| row.slug.as_str()).collect::<Vec<_>>()), step["interactionTickets"], "{name}");
        let full: Vec<_> = service.list(None, None, None).unwrap().into_iter().filter(|row| !row.interactions.is_empty()).map(|row| (row.slug, row.goal, row.interactions)).collect();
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
    let full = service.list(None, None, None).unwrap().into_iter().filter(|row| !row.interactions.is_empty()).collect();
    assert_eq!(detailed(service.interactions_parallel_while(&cache, || true).unwrap()), detailed(full));
    assert!(service.interactions_parallel_while(&cache, || false).is_none());
}

#[test]
fn resolved_listings_discard_days_lost_after_enumeration() {
    struct Directory(std::path::PathBuf);
    impl Drop for Directory {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }

    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/listing-index-day-race.json")).unwrap();
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = Directory(artifacts.join(format!("tir-{}", std::process::id())));
    let store = FileTicketStore::new();
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let path = root.0.join(index.to_string());
        let layout = TicketLayout::new(path.to_str().unwrap());
        let cache = path.join("c.json").to_str().unwrap().replace('\\', "/");
        let service = TicketService::new(layout, &store, &NullIssueTracker, &SystemClock, &CoordinatorEventSink);
        for row in fixture["documents"].as_array().unwrap() {
            store.write(&service.layout.document_path(&id(&row["date"], row["slug"].as_str().unwrap())), &row["doc"].to_string()).unwrap();
        }
        let warm = service.summaries_while(&cache, None, None, None, |_| true, || true).unwrap();
        assert_eq!(warm.len(), fixture["documents"].as_array().unwrap().len());
        let before = store.read(&cache).unwrap();
        let date = id(&case["date"], "");
        let day = service.layout.day_dir(date.year, date.month, date.day);
        let change = case["change"].as_str().unwrap();
        let cancelled = change == "remove-and-cancel";
        let calls = std::sync::Mutex::new(0);
        let permit = || {
            let mut calls = calls.lock().unwrap();
            *calls += 1;
            if *calls == 2 {
                store.remove_tree(&day).unwrap();
                if change == "replace-with-file" { store.write(&day, "").unwrap(); }
            }
            !cancelled || *calls == 1
        };
        let year = (case["scope"] == "year").then_some(date.year);
        let listed = match case["mode"].as_str().unwrap() {
            "summaries" => service.summaries_while(&cache, year, None, None, |_| true, permit),
            "parallel-summaries" => service.summaries_parallel_while(&cache, year, None, None, |_| true, permit),
            "parallel-interactions" => service.interactions_parallel_while(&cache, permit),
            _ => panic!("unknown listing mode"),
        };
        let after = store.read(&cache).unwrap();
        assert_eq!(json!(listed.as_ref().map(|rows| rows.iter().map(|row| row.slug.as_str()).collect::<Vec<_>>())), case["listed"], "{case}");
        let saved: Value = serde_json::from_str(&after).unwrap();
        assert_eq!(json!(saved["days"].as_array().unwrap().iter().map(|row| &row["date"]).collect::<Vec<_>>()), case["retained"], "{case}");
        if cancelled {
            assert_eq!(before, after);
        } else if let Some(prompts) = case.get("prompts") {
            let rows = listed.unwrap();
            assert_eq!(json!(rows.iter().flat_map(|row| &row.interactions).map(|row| row.prompt.as_str()).collect::<Vec<_>>()), *prompts);
        } else {
            assert_eq!(listed.unwrap(), expected(&service));
        }
    }
}

#[test]
fn refused_index_publication_preserves_the_committed_listing() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/listing-index-publication.json")).unwrap();
    let cache = fixture["cache"].as_str().unwrap();
    let store = MemoryTicketStore::new();
    let (tracker, clock, events) = (NullIssueTracker, FixedClock::new(26, 12, 1, "2026-12-01 10:00:00"), RecordingEventSink::new());
    let service = TicketService::new(TicketLayout::new("/repo/.🧬semio/🦑️repo"), &store, &tracker, &clock, &events);
    let date = &fixture["date"];
    let document = service.layout.document_path(&id(date, "TICKET"));
    let list_title = || service.summaries_while(cache, None, None, None, |_| true, || true).unwrap().remove(0).title;
    store.seed_file(&document, &json!({"title": fixture["committed"], "status": "open"}).to_string());
    assert_eq!(json!(list_title()), fixture["committed"]);
    let published = store.read(cache).unwrap();
    let paths = store.paths();

    store.seed_file(&document, &json!({"title": fixture["replacement"], "status": "open"}).to_string());
    store.fail_write(cache, fixture["failure"].as_str().unwrap());
    assert_eq!(json!(list_title()), fixture["replacement"]);
    assert_eq!(store.read(cache).unwrap(), published);
    assert_eq!(store.paths(), paths);

    store.clear_failure(cache);
    assert_eq!(json!(list_title()), fixture["replacement"]);
    assert_ne!(store.read(cache).unwrap(), published);
    assert_eq!(store.paths(), paths);
}

#[test]
fn same_process_publishers_expose_only_complete_index_documents() {
    struct Directory(std::path::PathBuf);
    impl Drop for Directory {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }

    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/listing-index-publication.json")).unwrap();
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = Directory(artifacts.join(format!("tip-{}", std::process::id())));
    let cache = root.0.join("index.json");
    let cache = cache.to_str().unwrap();
    let store = FileTicketStore::new();
    let first = fixture["committed"].as_str().unwrap().repeat(8192);
    let second = fixture["replacement"].as_str().unwrap().repeat(8192);
    store.replace_file(cache, &first).unwrap();

    let start = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        for contents in [&first, &second] {
            let (store, start, first, second) = (&store, &start, &first, &second);
            let publish = move || {
                start.wait();
                for _ in 0..8 {
                    store.replace_file(cache, contents).unwrap();
                    let visible = store.read(cache).unwrap();
                    assert!(&visible == first || &visible == second);
                }
            };
            scope.spawn(publish);
        }
    });
    let reserved = root.0.join("reserved");
    std::fs::create_dir(&reserved).unwrap();
    assert!(store.replace_file(reserved.to_str().unwrap(), &second).is_err());
    assert!(reserved.is_dir());
    assert_eq!(std::fs::read_dir(&root.0).unwrap().count(), 2);
}

#[test]
fn existing_visible_subdirectories_can_acquire_ticket_documents() {
    let contract: Value = serde_json::from_str(include_str!("../🧫️fixtures/listing-index-negative-invalidation.json")).unwrap();
    let cache = contract["cache"].as_str().unwrap();
    let (tracker, clock, events) = (NullIssueTracker, FixedClock::new(26, 12, 1, "2026-12-01 10:00:00"), RecordingEventSink::new());
    let parent = id(&contract["date"], contract["parent"]["slug"].as_str().unwrap());
    let child = id(&contract["date"], contract["child"]["slug"].as_str().unwrap());
    for case in contract["cases"].as_array().unwrap() {
        let store = MemoryTicketStore::new();
        let service = TicketService::new(TicketLayout::new("/repo/.🧬semio/🦑️repo"), &store, &tracker, &clock, &events);
        let document = service.layout.document_path(&child);
        store.seed_file(&service.layout.document_path(&parent), &contract["parent"]["document"].to_string());
        store.seed_directory(&service.layout.ticket_dir(&child));
        let blocked = case["initial"].as_str().unwrap() == "nonfile";
        if blocked { store.seed_directory(&document); }

        let listing = || service.summaries_while(cache, None, None, None, |_| true, || true).unwrap();
        let slugs = |rows: Vec<Ticket>| json!(rows.into_iter().map(|ticket| ticket.slug).collect::<Vec<_>>());
        assert_eq!(slugs(listing()), case["before"]);
        let persisted: Value = serde_json::from_str(&store.read(cache).unwrap()).unwrap();
        let watch = persisted["days"][0]["nodes"].as_array().unwrap().iter()
            .find(|node| node["path"] == child.slug).unwrap();
        assert_eq!(watch, &contract["child"]["watch"]);

        if blocked { store.remove_directory(&document).unwrap(); }
        store.seed_file(&document, &contract["child"]["document"].to_string());
        assert_eq!(slugs(expected(&service)), case["after"]);
        assert_eq!(slugs(listing()), case["after"], "{}", case["initial"]);
        assert_eq!(slugs(listing()), case["after"]);
    }
}
