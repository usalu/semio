//! 🧠️ Repository of the coordinator: commands replay into the same projections and a refused append changes none.

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("semio-coordinator-{name}-{}", new_id()));
    std::fs::create_dir_all(&dir).expect("dir");
    dir
}

fn ticket(id: &str) -> Ticket {
    Ticket { id: id.to_string(), status: "open".to_string(), title: id.to_string(), created_at: "2026-08-25T10:11:12Z".to_string(), ..Ticket::default() }
}

fn ids(repository: &Repository) -> Vec<String> {
    repository.project_tickets("open").into_iter().map(|ticket| ticket.id).collect()
}

#[test]
fn commands_replay_into_the_same_projections() {
    let dir = scratch("projection");
    let path = dir.join("repository.events");
    let repository = Repository::open(&path).expect("open");
    repository.record_ticket(&ticket("B")).expect("B");
    repository.record_ticket(&ticket("A")).expect("A");
    repository.record_contributor_work("ada", "file", "a.rs").expect("work");
    let written = std::fs::read(&path).expect("read");
    repository.record_ticket(&ticket("A")).expect("repeat");
    assert_eq!(std::fs::read(&path).expect("read"), written);
    assert_eq!(ids(&repository), ["A", "B"]);
    assert_eq!(repository.project_contributors_on_item("file", "a.rs"), ["ada"]);
    repository.record_checkpoint("ada", &["a.rs".to_string()]).expect("checkpoint");
    assert!(repository.project_contributors_on_item("file", "a.rs").is_empty());
    repository.close();
    assert!(matches!(repository.record_ticket(&ticket("C")), Err(StoreError::Unavailable(_))));
    repository.reopen().expect("reopen");
    assert_eq!(ids(&Repository::open(&path).expect("second")), ["A", "B"]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn an_append_refused_before_the_commit_changes_neither_log_nor_projection() {
    let dir = scratch("refused");
    let path = dir.join("repository.events");
    let repository = Repository::open(&path).expect("open");
    repository.record_ticket(&ticket("prior")).expect("prior");
    let before = std::fs::read(&path).expect("read");
    for mutation in 1..=16 {
        repository.store.arm_fault(mutation);
        let outcome = repository.record_ticket(&ticket("rejected"));
        repository.store.arm_fault(0);
        if outcome.is_ok() || matches!(outcome, Err(StoreError::PendingCleanup(_))) {
            break;
        }
        assert_eq!(ids(&repository), ["prior"], "mutation {mutation}");
        assert_eq!(std::fs::read(&path).expect("read"), before);
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_closed_repository_fails_every_writing_route() {
    let dir = scratch("unavailable");
    let repository = Repository::open(dir.join("repository.events")).expect("open");
    repository.close();
    let server = Server::new(Config::default(), repository);
    let post = |path: &str, event: &str, body: &str| {
        let headers = HashMap::from([("x-github-event".to_string(), event.to_string())]);
        server.handle(&Request { method: "POST".to_string(), path: path.to_string(), headers, body: body.as_bytes().to_vec(), ..Request::default() }).status
    };
    assert_eq!(post("/repo/index-file", "", r#"{"file_path":"a.rs","content":""}"#), 500);
    assert_eq!(post("/diff/ingest", "", r#"{"ticket_id":"T-1","patch":"diff --git a/a b/a"}"#), 500);
    assert_eq!(post("/webhooks/github", "push", r#"{"sender":{"login":"ada"},"commits":[{"modified":["a.rs"]}]}"#), 500);
    assert_eq!(post("/events", "", r#"{"kind":"ticket.open.ended","source":"repo-cli","payload":{}}"#), 500);
    std::fs::remove_dir_all(&dir).ok();
}
