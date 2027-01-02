use super::*;

#[test]
fn shared_claim_journal_and_path_vectors() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["agents"].as_array().unwrap() {
        assert_eq!(json!(valid_name(row["agent"].as_str().unwrap(), 40)), row["valid"]);
    }
    for row in fixture["paths"].as_array().unwrap() {
        let input = row["input"].as_str().unwrap();
        match normalize(input) {
            Ok(path) => assert_eq!(json!(path), row["path"], "{input:?}"),
            Err(_) => {
                assert!(!cfg!(any(target_os = "macos", windows)));
                assert_eq!(input, "e\u{301}.txt");
            }
        }
    }
    for row in fixture["scenarios"].as_array().unwrap() {
        let events: Vec<_> = row["events"].as_array().unwrap().iter().map(|event| Event::parse(event).unwrap().unwrap()).collect();
        let state = fold(&events, row["nowMs"].as_u64().unwrap());
        let claims: Vec<_> = state.claims.iter().map(|claim| json!({"path":claim.path,"agent":claim.agent,"sinceMs":claim.since,"atMs":claim.at})).collect();
        assert_eq!(json!(claims), row["claims"], "{}", row["name"]);
        assert_eq!(json!(state.conflicts), row["conflicts"], "{}", row["name"]);
        for query in row["queries"].as_array().unwrap() {
            let agent = query["agent"].as_str().unwrap();
            let mut actual = verdict(&state, agent, query["path"].as_str().unwrap());
            actual["agent"] = json!(agent);
            assert_eq!(actual, *query, "{}", row["name"]);
        }
    }
}

fn scratch(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("semio-claims-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    directory
}

fn query(now: u64) -> Query<'static> { Query { now, cancelled: &|| false, progress: &|_, _| {} } }

#[test]
fn read_cases_of_the_fixture_skip_expired_and_damaged_events() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["reads"].as_array().unwrap() {
        let directory = scratch("fixture");
        for file in row["files"].as_array().unwrap() {
            let content = file["raw"].as_str().map_or_else(|| file["event"].to_string(), str::to_owned);
            fs::write(directory.join(file["name"].as_str().unwrap()), content).unwrap();
        }
        let (events, status) = model::observe(None, vec![directory.clone()], false, false, &query(row["nowMs"].as_u64().unwrap())).unwrap();
        let ids: Vec<_> = events.iter().map(|event| event.id.as_str()).collect();
        assert_eq!(json!(ids), row["events"], "{}", row["name"]);
        assert!(status.fresh());
        fs::remove_dir_all(directory).unwrap();
    }
}

#[test]
fn warm_reads_fetch_only_new_events_and_replay_the_model_offline() {
    let (first, second, model_file) = (scratch("first"), scratch("second"), scratch("model").join("index.json"));
    let now = 2_000_000_000_000;
    append(&first, "claimed", "a", "src/a.ts", now - 1000, None, None).unwrap();
    append(&second, "claimed", "b", "src/b.ts", now - 500, None, None).unwrap();
    let both = || vec![first.clone(), second.clone()];
    let (cold, status) = model::observe(Some(&model_file), both(), false, false, &query(now)).unwrap();
    assert_eq!((cold.len(), status.fetched, status.fresh()), (2, 2, true));
    let (warm, status) = model::observe(Some(&model_file), both(), false, false, &query(now)).unwrap();
    assert_eq!((warm.len(), status.fetched), (2, 0));
    append(&first, "claimed", "c", "src/c.ts", now - 100, None, None).unwrap();
    let (grown, status) = model::observe(Some(&model_file), both(), false, false, &query(now)).unwrap();
    assert_eq!((grown.len(), status.fetched), (3, 1));
    let (replayed, status) = model::observe(Some(&model_file), vec![first.clone()], true, true, &query(now + 60_000)).unwrap();
    assert_eq!(replayed.len(), 3);
    assert!(!status.fresh() && status.offline && status.age.is_some_and(|age| age >= 60_000));
    let (cancelled, status) = model::observe(Some(&model_file), both(), false, false, &Query { now, cancelled: &|| true, progress: &|_, _| {} }).unwrap();
    assert!(!status.fresh() && cancelled.len() <= 3);
    for directory in [first, second, model_file.parent().unwrap().to_owned()] { fs::remove_dir_all(directory).unwrap(); }
}

#[test]
fn full_snapshot_observes_newer_release_and_leaves_old_files_unread_on_next_turn() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/capped-refresh.json")).unwrap();
    let directory = scratch("capped-refresh");
    let model_file = directory.join("index.json");
    let journals = || vec![directory.join("a"), directory.join("z")];
    let write = |row: &Value| {
        let path = directory.join(row["directory"].as_str().unwrap());
        fs::create_dir_all(&path).unwrap();
        let event = &row["event"];
        let file = format!("{:013}-{}-{}.json", event["atMs"].as_u64().unwrap(), event["agent"].as_str().unwrap(), event["id"].as_str().unwrap());
        fs::write(path.join(file), event.to_string()).unwrap();
    };
    for row in fixture["initial"].as_array().unwrap() { write(row); }
    let maximum = fixture["maximum"].as_u64().unwrap() as usize;
    let now = fixture["nowMs"].as_u64().unwrap();
    let (_, cold) = model::observe_window(Some(&model_file), journals(), false, false, &query(now), maximum).unwrap();
    assert_eq!((cold.fetched, cold.fresh()), (maximum, true));
    write(&fixture["arrival"]);
    let (events, warm) = model::observe_window(Some(&model_file), journals(), false, false, &query(now), maximum).unwrap();
    let ids: Vec<_> = events.iter().map(|event| event.id.as_str()).collect();
    assert_eq!(json!(ids), fixture["latest"]);
    assert_eq!((warm.fetched, warm.pending, warm.fresh()), (1, 1, false));
    assert!(fold(&events, now).claims.iter().all(|claim| claim.path != fixture["target"].as_str().unwrap()));
    let (events, repeated) = model::observe_window(Some(&model_file), journals(), false, false, &query(now), maximum).unwrap();
    assert_eq!(json!(events.iter().map(|event| event.id.as_str()).collect::<Vec<_>>()), fixture["latest"]);
    assert_eq!((repeated.fetched, repeated.pending), (0, 1));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn an_entry_error_refuses_the_whole_listing_instead_of_its_prefix() {
    use super::read_model::collect_names;
    use std::{ffi::OsString, io};

    let visible = "0000000000012-local-00000001.json";
    let stale = "0000000000009-local-00000002.json";
    let hidden = "._0000000000012-local-00000001.json";
    assert_eq!(
        collect_names([Ok(OsString::from(visible)), Ok(OsString::from(stale)), Ok(OsString::from(hidden))], 10).unwrap(),
        vec![visible.to_string()],
    );
    let listing = [Ok(OsString::from(visible)), Err(io::Error::from(io::ErrorKind::Interrupted))];
    assert_eq!(collect_names(listing, 10).unwrap_err().kind(), io::ErrorKind::Interrupted);
}
