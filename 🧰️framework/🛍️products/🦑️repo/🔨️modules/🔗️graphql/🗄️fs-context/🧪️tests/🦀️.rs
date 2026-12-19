//! 🧭️ The analyze scope vectors: every raw scope string parses to the scope kind and operand the reference `ParseScope` reads.

use super::*;

const VECTORS: &str = include_str!("🧫️fixtures/🧭️analyze-scope.csv");

/// 📁️ The owned artifact directory of the test run (`SEMIO_TEST_ARTIFACT_DIR`, else the system temporary directory), created when missing and resolved, because the ticket reads refuse a root below a symbolic link (`/var` on macOS).
fn artifacts() -> std::path::PathBuf {
    let directory = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    std::fs::create_dir_all(&directory).unwrap();
    directory.canonicalize().unwrap()
}

fn describe(scope: &AnalyzeScope) -> (&'static str, &str) {
    match scope {
        AnalyzeScope::Repo => ("repo", ""),
        AnalyzeScope::Definition(value) => ("definition", value),
        AnalyzeScope::Section(value) => ("section", value),
        AnalyzeScope::File(value) => ("file", value),
        AnalyzeScope::Technology(value) => ("technology", value),
        AnalyzeScope::Folder(value) => ("folder", value),
    }
}

#[test]
fn parses_every_scope_vector() {
    let rows: Vec<&str> = VECTORS.lines().skip(1).filter(|row| !row.is_empty()).collect();
    assert!(!rows.is_empty());
    for row in rows {
        let cells: Vec<&str> = row.split(',').collect();
        let parsed = AnalyzeScope::parse(cells[0]);
        assert_eq!(describe(&parsed), (cells[1], cells[2]), "{:?}", cells[0]);
    }
}

#[test]
fn dated_ticket_returns_the_addressed_document_or_null() {
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }

    let fixture: Json = serde_json::from_str(include_str!("../../🧪️tests/🌿️tickets/📁️scope/dated-ticket.json")).unwrap();
    let date = fixture["date"].as_array().unwrap().iter().map(|value| value.as_i64().unwrap()).collect::<Vec<_>>();
    let (year, month, day) = (date[0], date[1], date[2]);
    let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let directory = artifacts();
    let root = Scratch(directory.join(format!("t-{nonce}")));
    let context = FsRepoContext::open(&root.0);
    let executor = semio_framework_repo_graphql::Executor::new(&context);
    let variables = serde_json::Map::new();
    context.with_ticket_reads(|service| {
        for (slug, document) in fixture["documents"].as_object().unwrap() {
            let path = service.layout.document_path(&TicketId::new(year, month, day, slug));
            let path = std::path::Path::new(&path);
            assert!(path.to_string_lossy().encode_utf16().count() <= 256);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, document.as_str().unwrap()).unwrap();
        }
    });
    for row in fixture["queries"].as_array().unwrap() {
        let day = row["day"].as_i64().unwrap_or(day);
        let slug = row["slug"].as_str().unwrap();
        let query = format!("{{ ticket(year: {year}, month: {month}, day: {day}, slug: {}) {{ title }} }}", row["slug"]);
        let wanted = row["title"].as_str().map(|title| serde_json::json!({"title": title}));
        let actual = executor.execute(&query, &variables).unwrap();
        assert_eq!(actual, serde_json::json!({"ticket": wanted}), "{slug}");
        let reference = context.with_ticket_reads(|service| {
            service.list(Some(year), Some(month), Some(day)).unwrap().into_iter()
                .find(|ticket| ticket.slug == slug).map(|ticket| serde_json::json!({"title": ticket.title}))
        });
        assert_eq!(wanted, reference, "{slug}");
    }
    let incomplete = executor.execute(r#"{ ticket(year: 26, month: 2, slug: "OTHER") { title } }"#, &variables).unwrap();
    assert_eq!(incomplete, serde_json::json!({"ticket": {"title": "Sibling ticket"}}));

    let stopped = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let watch = stopped.clone();
    let context = FsRepoContext::open(&root.0).with_cancellation(move || watch.load(std::sync::atomic::Ordering::Relaxed));
    let executor = semio_framework_repo_graphql::Executor::new(&context);
    for query in ["{ tickets { slug } }", "{ repo { goals { id } } }", "{ todos { id } }", r#"mutation { todoDelete(id: "nonexistent") }"#] {
        let error = executor.execute(query, &variables).unwrap_err();
        assert!(error.message.contains("request cancelled"), "{error}");
    }
    stopped.store(false, std::sync::atomic::Ordering::Relaxed);
    assert!(!executor.execute("{ tickets { slug } }", &variables).unwrap()["tickets"].as_array().unwrap().is_empty());
}

#[test]
fn ticket_and_goal_reads_do_not_warm_the_technology_cache() {
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let root = Scratch(std::env::temp_dir().join(format!("semio-graphql-{}-{nonce}", std::process::id())));
    std::fs::create_dir(&root.0).unwrap();
    let context = FsRepoContext::open(&root.0);
    let executor = semio_framework_repo_graphql::Executor::new(&context);
    let variables = serde_json::Map::new();
    let fixture: Json = serde_json::from_str(include_str!("🧫️fixtures/🪶️read-startup.json")).unwrap();
    let read = &fixture["read"];
    assert_eq!(
        executor.execute(read["query"].as_str().unwrap(), &variables).unwrap(),
        read["data"],
    );

    let technology = &fixture["technology"];
    let directory = root.0.join(technology["directory"].as_str().unwrap());
    std::fs::create_dir(&directory).unwrap();
    std::fs::write(directory.join("README.md"), technology["readme"].as_str().unwrap()).unwrap();
    assert_eq!(
        executor.execute(technology["query"].as_str().unwrap(), &variables).unwrap(),
        technology["data"],
    );
}

#[test]
fn returned_todo_ids_address_the_created_changed_and_removed_item() {
    let root = artifacts().join(format!("todo-roundtrip-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let document = root.join(".todos.md");
    std::fs::write(&document, "- TODO Existing").unwrap();
    let context = FsRepoContext::open(&root);
    let executor = semio_framework_repo_graphql::Executor::new(&context);
    let run = |query: &str, vars: Json| executor.execute(query, vars.as_object().unwrap()).unwrap();
    let item = run("mutation($input: TodoCreateInput!) { todoCreate(input: $input) { id } }",
                   json!({"input":{"parentId":".","name":"Repeated Word","description":"item"}}));
    let changed = run("mutation($input: TodoChangeInput!) { todoChange(input: $input) { id } }",
                      json!({"input":{"id":item["todoCreate"]["id"],"name":"Updated Word"}}));
    let removed = run("mutation($id: ID!) { todoDelete(id: $id) }", json!({"id":changed["todoChange"]["id"]}));
    assert_eq!(removed, json!({"todoDelete":true}));
    assert_eq!(std::fs::read_to_string(document).unwrap(), "- TODO Existing\n");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn listing_selections_are_answered_from_the_ticket_index_exactly_as_the_full_read_answers() {
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }
    let fixture: Json = serde_json::from_str(include_str!("../../🧪️tests/🌿️tickets/📁️scope/dated-ticket.json")).unwrap();
    let date = fixture["date"].as_array().unwrap().iter().map(|value| value.as_i64().unwrap()).collect::<Vec<_>>();
    let directory = artifacts();
    let root = Scratch(directory.join(format!("ix-{}", std::process::id())));
    let context = FsRepoContext::open(&root.0);
    let executor = semio_framework_repo_graphql::Executor::new(&context);
    let variables = serde_json::Map::new();
    let write = |slug: &str, document: &str| context.with_ticket_reads(|service| {
        let path = service.layout.document_path(&TicketId::new(date[0], date[1], date[2], slug));
        let path = std::path::Path::new(&path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, document).unwrap();
    });
    for (slug, document) in fixture["documents"].as_object().unwrap() { write(slug, document.as_str().unwrap()); }
    let interaction_listing = &fixture["interactionListing"];
    let recorded_slug = interaction_listing["slug"].as_str().unwrap();
    let mut recorded: Json = serde_json::from_str(fixture["documents"][recorded_slug].as_str().unwrap()).unwrap();
    recorded["goal"] = interaction_listing["goal"].clone();
    recorded["interactions"] = json!([interaction_listing["record"]]);
    write(recorded_slug, &recorded.to_string());
    let expected_interaction = serde_json::from_value(interaction_listing["record"].clone()).unwrap();
    let expected_source = emoji_text(entity("ticket")) + &flat(recorded_slug);
    let light = "{ tickets { id slug title status prompt path uri } }";
    let full = "{ tickets { id slug title status prompt path uri interactions { prompt } } }";
    let strip = |mut rows: Json| { for row in rows["tickets"].as_array_mut().unwrap() { row.as_object_mut().unwrap().remove("interactions"); } rows };
    for round in 0..3 {
        let indexed = executor.execute(light, &variables).unwrap();
        assert!(!indexed["tickets"].as_array().unwrap().is_empty());
        assert_eq!(indexed, strip(executor.execute(full, &variables).unwrap()), "round {round}");
        let interactions = context.interactions().unwrap();
        assert_eq!(interactions.len(), 1);
        assert_eq!(interactions[0].interaction, expected_interaction);
        assert_eq!(interactions[0].source_id, expected_source);
        assert_eq!(interactions[0].ticket_id, expected_source);
        assert_eq!(interactions[0].source_kind, "ticket");
        assert_eq!(interactions[0].goal_id, interaction_listing["goal"].as_str().unwrap());
        assert_eq!(executor.execute(r#"{ tickets(status: closed) { slug } }"#, &variables).unwrap(), strip(executor.execute(r#"{ tickets(status: closed) { slug interactions { prompt } } }"#, &variables).unwrap()));
        if round == 0 { std::thread::sleep(std::time::Duration::from_millis(20)); write("ZZ-NEW", r#"{"title":"Added","status":"closed","description":"later"}"#); }
    }
    assert!(std::path::Path::new(&context.ticket_index_path()).is_file());
    let slugs = executor.execute("{ tickets { slug } }", &variables).unwrap();
    assert!(slugs["tickets"].as_array().unwrap().iter().any(|row| row["slug"] == "ZZ-NEW"));
}

#[test]
fn blocker_tickets_normalize_to_the_dated_slug_and_refuse_anything_else() {
    for (given, wanted) in [("🎆️26/🌙️12/☀️17/SLUG-ONE", "26/12/17/SLUG-ONE"), ("26/12/17/SLUG", "26/12/17/SLUG"), ("🎆️26\\🌙️12\\☀️17\\A", "26/12/17/A"), ("26/12/17/PARENT/CHILD", "26/12/17/PARENT/CHILD"), ("26/2/3/A", "26/02/03/A")] {
        assert_eq!(FsRepoContext::ticket_reference(given).as_deref().ok(), Some(wanted), "{given}");
    }
    for given in ["", "SLUG", "26/12/SLUG", "2026/12/17/X", "26/13/17/X", "26/12/32/X", "26/12/17/A B", "26/12/17/"] {
        let refused = FsRepoContext::ticket_reference(given).expect_err(given);
        assert!(refused.message.contains(" / "), "{}", refused.message);
    }
}

#[test]
fn the_ticket_directory_environment_yields_the_normalized_ticket() {
    assert_eq!(FsRepoContext::ticket_of_directory("/work/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/FIX-IT/").as_deref(), Some("26/12/17/FIX-IT"));
    assert_eq!(FsRepoContext::ticket_of_directory("C:\\work\\.🧬semio\\🦑️repo\\🎫️tickets\\🎆️26\\🌙️12\\☀️17\\FIX-IT").as_deref(), Some("26/12/17/FIX-IT"));
    assert_eq!(FsRepoContext::ticket_of_directory("/work/elsewhere"), None);
    assert_eq!(FsRepoContext::ticket_of_directory("/work/🎫️tickets/not-dated"), None);
}

#[test]
fn production_blocker_rows_are_the_schema_rows_and_invalid_lines_surface_as_warnings() {
    use semio_framework_repo_blockers::{Blocker, Blockers, Uninterrupted};
    use semio_framework_repo_graphql::Executor;
    use serde_json::Map;
    let root = std::env::temp_dir().join(format!("semio-blockers-fs-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let context = FsRepoContext::open(&root);
    let executor = Executor::new(&context);
    let input = json!({"summary": "Cargo is refused by a stale binary", "category": "TOOLING", "severity": "BLOCKING", "agent": "g1-test", "ticket": "🎆️26/🌙️12/☀️17/FIX-IT", "suggestion": {"summary": "Self-heal the binary", "kind": "FEATURE", "scope": "FLEET"}, "evidence": []});
    let selection = semio_framework_repo_graphql::blocker_selection("Blocker");
    let reported = executor.execute(&format!("mutation R($input: BlockerReportInput!) {{ blockerReport(input: $input) {{ blocker {{ {selection} }} }} }}"), json!({"input": input}).as_object().unwrap()).unwrap();
    let object = &reported["blockerReport"]["blocker"];
    assert!(object["firstAt"].is_u64() && object["lastAt"].is_u64() && object["score"].is_f64(), "{object}");
    assert_eq!(object["ticket"], "26/12/17/FIX-IT");
    let row = Blocker::from_graphql(object).unwrap();
    assert_eq!(row.ticket.as_deref(), Some("26/12/17/FIX-IT"));
    assert!(json!(row).as_object().unwrap().values().all(|value| !value.is_null()));
    let origin = semio_framework_repo_blockers::origin(&root, &|name| std::env::var(name).ok());
    Blockers::open(&root, &origin).unwrap().append_raw("blocker.confirm", &json!({"at": 1, "origin": origin, "agent": "hand", "blocker": "Not An Id"}), &Uninterrupted).unwrap();
    let warned = executor.execute("query { blockerWarnings { origin sequence kind key message } }", &Map::new()).unwrap();
    assert_eq!(warned["blockerWarnings"][0]["key"], "invalid-id");
    assert!(warned["blockerWarnings"][0]["message"].as_str().unwrap().contains(" / "));
    let _ = std::fs::remove_dir_all(&root);
}
