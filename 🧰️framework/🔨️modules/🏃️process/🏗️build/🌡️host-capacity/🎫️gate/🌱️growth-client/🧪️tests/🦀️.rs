use super::*;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::json;

fn gate_file(relative: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").join(relative)).expect("gate fixture")
}

#[test]
fn frames_are_accepted_exactly_when_the_ledger_schema_accepts_them() {
    let compile = |name: &str| OwnedJsonSchemaValidator::compile(&LEDGER["definitions"][name].to_string()).expect("ledger definition");
    let (ready, stop) = (compile("GrowthReady"), compile("GrowthStop"));
    for row in [json!({"id":"growth-test1","megabytes":512}), json!({"id":"growth-test1","megabytes":0}), json!({"id":"growth-test1","megabytes":1048577}), json!({"id":"short","megabytes":5}), json!({"id":"growth-test1","megabytes":-1}),
        json!({"id":"growth-test1","megabytes":5,"extra":1}), json!({"id":"growth-test1"}), json!({"id":"growth-test1","megabytes":"5"}), json!([])] {
        assert_eq!(ready_frame(&row).is_some(), ready.validate_json(&row.to_string()).is_ok(), "{row}");
    }
    for row in [json!({"id":"growth-test1","stop":"preempted"}), json!({"id":"growth-test1","stop":"gone"}), json!({"id":"growth-test1","stop":"terminated","x":1}), json!({"id":"short","stop":"interrupted"}), json!({"id":"growth-test1","megabytes":1})] {
        assert_eq!(stop_frame(&row, "growth-test1").is_some(), stop.validate_json(&row.to_string()).is_ok(), "{row}");
    }
    assert!(stop_frame(&json!({"id":"growth-test2","stop":"preempted"}), "growth-test1").is_none());
}

#[test]
fn identifiers_and_labels_follow_the_gate_contract() {
    let pattern = DOCUMENT["definitions"]["Grant"]["properties"]["id"]["pattern"].as_str().unwrap();
    assert_eq!(pattern, "^[A-Za-z0-9_-]{8,32}$");
    let first = new_id();
    assert!(valid_id(&first) && first.len() == 22);
    assert_ne!(first, new_id());
    assert!(!valid_id("short") && !valid_id("has space1") && !valid_id(&"x".repeat(33)));
    assert_eq!(label(None), "unit-growth");
    assert_eq!(label(Some("parent-grant")), "unit-growth:parent-grant");
    assert_eq!(label(Some("bad id")), "unit-growth");
}

#[cfg(unix)]
mod worker {
    use super::*;
    use std::sync::Mutex;

    fn scratch(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("growth-client-{name}-{}", new_id()));
        std::fs::create_dir_all(path.join("grants")).unwrap();
        path
    }

    fn shell(script: &'static str, variables: Vec<(&'static str, String)>) -> Launch {
        Arc::new(move |operands| {
            let mut command = Command::new("sh");
            command.arg("-c").arg(script).arg("worker").args(operands).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
            for (name, value) in &variables { command.env(name, value); }
            command.spawn()
        })
    }

    fn ask(extra: u64, floor: Option<u64>, wait: Duration, cancelled: Stop) -> (Ask, Arc<Mutex<Vec<String>>>) {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let sink = lines.clone();
        (Ask { unit: "unit".into(), extra_megabytes: extra, floor_megabytes: floor, wait, cancelled, write: Arc::new(move |line| sink.lock().unwrap().push(line.to_owned())) }, lines)
    }

    fn never() -> Stop { Arc::new(|| false) }
    fn accept() -> Attest { Arc::new(|_, _, _, _| true) }
    fn until(check: impl Fn() -> bool) -> bool { let end = Instant::now() + Duration::from_secs(3); while !check() && Instant::now() < end { std::thread::sleep(Duration::from_millis(10)); } check() }


    const PRINT: &str = r#"echo "Waiting / Warten" >&2; cat "$CHUNKS"; if [ "$EXITS" = 1 ]; then exit 1; fi; cat >/dev/null; echo closed > "$MARKER""#;

    #[test]
    fn the_receipts_of_the_typescript_worker_client_decide_the_same_outcomes() {
        let cases: Vec<Value> = serde_json::from_str(&gate_file("🌱️growth-worker/🧪️tests/cases.json")).unwrap();
        assert_eq!(cases.len(), 10);
        for row in cases {
            let directory = scratch("cases");
            let chunks = directory.join("chunks");
            std::fs::write(&chunks, row["chunks"].as_array().unwrap().iter().map(|part| part.as_str().unwrap()).collect::<String>()).unwrap();
            let marker = directory.join("marker");
            let launch = shell(PRINT, vec![("CHUNKS", chunks.display().to_string()), ("EXITS", if row["exits"] == true { "1" } else { "0" }.into()), ("MARKER", marker.display().to_string())]);
            let client = Client::new(launch, accept(), Some("parent-grant".into()), Duration::from_millis(20));
            let floor = row["floor"].as_u64().filter(|floor| *floor > 0);
            let (request, lines) = ask(row["megabytes"].as_u64().unwrap(), floor, Duration::from_secs(5), never());
            let outcome = client.hold(&request, "growth-test1", Duration::from_secs(5));
            let name = row["name"].as_str().unwrap();
            match row["outcome"].as_u64() {
                Some(megabytes) => {
                    let held = outcome.unwrap_or_else(|failure| panic!("{name}: {failure:?}"));
                    assert_eq!(held.megabytes, megabytes, "{name}");
                    assert!(!marker.exists(), "{name}: the worker input stays open while the booking is held");
                    assert!(until(|| lines.lock().unwrap().iter().any(|line| line == "Waiting / Warten")), "{name}");
                    held.release();
                    assert!(until(|| marker.exists()), "{name}: releasing closes the worker input");
                }
                None => assert!(matches!(outcome, Err(Failure::Invalid(_) | Failure::Exited(_))), "{name}: {outcome:?}"),
            }
            let _ = std::fs::remove_dir_all(directory);
        }
    }

    #[test]
    fn a_ready_frame_commits_only_with_its_own_matching_ledger_row() {
        let template = r#"{"id":"growth-test1","operation":"cargo-growth","label":"unit-growth","reservedMegabytes":512,"pid":%PID%}"#;
        let rows = [None, Some(template.replace("%PID%", "1")), Some(template.replace("512", "513")), Some(template.replace("cargo-growth", "run")), Some(template.replace("\"unit-growth\"", "\"unit-growth:elsewhere\"")), Some(template.into())];
        for (index, row) in rows.into_iter().enumerate() {
            let directory = scratch("attest");
            let launch = shell(r#"if [ -n "$ROW" ]; then printf '%s' "$ROW" | sed "s/%PID%/$$/" > "$GRANTS/$2.json"; fi; printf '{"id":"%s","megabytes":512}\n' "$2"; cat >/dev/null"#, vec![("ROW", row.unwrap_or_default()), ("GRANTS", directory.join("grants").display().to_string())]);
            let client = Client::new(launch, ledger_attest(directory.clone()), None, Duration::from_millis(20));
            let (request, _) = ask(800, Some(512), Duration::from_secs(5), never());
            let outcome = client.hold(&request, "growth-test1", Duration::from_secs(5));
            if index < 5 { assert!(matches!(outcome, Err(Failure::Invalid(_))), "row {index}: {outcome:?}"); } else { assert_eq!(outcome.expect("matching row").megabytes, 512); }
            let _ = std::fs::remove_dir_all(directory);
        }
    }

    #[test]
    fn a_parent_grant_that_left_the_ledger_is_refused_without_a_retry() {
        let cases: Vec<Value> = serde_json::from_str(include_str!("lost-parent.json")).unwrap();
        for row in cases {
            let directory = scratch("lost");
            let parent = row["parent"].as_str().map(str::to_owned);
            if let (Some(id), Some("present")) = (&parent, row["row"].as_str()) { std::fs::write(directory.join("grants").join(format!("{id}.json")), "{}").unwrap(); }
            let launches = directory.join("launches");
            let launch = shell(r#"echo . >> "$LAUNCHES"; exit 2"#, vec![("LAUNCHES", launches.display().to_string())]);
            let client = Client::new(launch, accept(), parent, Duration::from_millis(20)).with_parent_ledger(directory.clone());
            let (request, _) = ask(800, None, Duration::from_millis(600), never());
            let outcome = client.acquire(&request).err();
            let started = std::fs::read_to_string(&launches).unwrap().lines().count();
            let name = row["name"].as_str().unwrap();
            if row["retried"] == true {
                assert_eq!(outcome, Some(Refusal::Timeout), "{name}");
                assert!(started > 1, "{name}: {started}");
            } else {
                assert_eq!(outcome, Some(Refusal::Authentication), "{name}");
                assert_eq!(started, 1, "{name}");
            }
            let _ = std::fs::remove_dir_all(directory);
        }
    }

    #[test]
    fn cancelling_or_timing_out_while_queued_withdraws_the_worker() {
        let directory = scratch("withdraw");
        let marker = directory.join("marker");
        let queued = shell(r#"echo "Waiting / Warten" >&2; cat >/dev/null; echo closed > "$MARKER""#, vec![("MARKER", marker.display().to_string())]);
        let client = Client::new(queued, accept(), None, Duration::from_millis(20));
        let (request, _) = ask(800, None, Duration::from_millis(150), never());
        assert!(matches!(client.hold(&request, "growth-test1", Duration::from_millis(150)), Err(Failure::Refused(Refusal::Timeout))));
        assert!(marker.exists(), "the worker saw its input close before the refusal was returned");
        std::fs::remove_file(&marker).unwrap();
        let flag = Arc::new(AtomicBool::new(false));
        let raised = flag.clone();
        std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(100)); raised.store(true, Ordering::Release); });
        let (request, _) = ask(800, None, Duration::from_secs(30), Arc::new(move || flag.load(Ordering::Acquire)));
        assert_eq!(client.acquire(&request).err(), Some(Refusal::Cancelled));
        assert!(marker.exists());
        let (cancelled, _) = ask(800, None, Duration::from_secs(30), Arc::new(|| true));
        assert!(matches!(client.hold(&cancelled, "growth-test1", Duration::from_secs(1)), Err(Failure::Refused(Refusal::Cancelled))));
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_held_booking_reports_a_stop_notice_and_an_unexpected_exit_as_revoked() {
        let stopped = shell(r#"printf '{"id":"%s","megabytes":512}\n{"id":"%s","stop":"preempted"}\n' "$2" "$2"; cat >/dev/null"#, vec![]);
        let client = Client::new(stopped, accept(), None, Duration::from_millis(20));
        let (request, _) = ask(800, Some(512), Duration::from_secs(5), never());
        let mut held = client.hold(&request, "growth-test1", Duration::from_secs(5)).unwrap();
        let reason = held.take_revoked().unwrap().recv_timeout(Duration::from_secs(3)).unwrap();
        assert!(reason.contains("preempted") && reason.contains("beendet"), "{reason}");
        held.release();
        let gone = shell(r#"printf '{"id":"%s","megabytes":512}\n' "$2"; sleep 0.2; exit 1"#, vec![]);
        let client = Client::new(gone, accept(), None, Duration::from_millis(20));
        let mut held = client.hold(&request, "growth-test1", Duration::from_secs(5)).unwrap();
        assert!(held.take_revoked().unwrap().recv_timeout(Duration::from_secs(3)).unwrap().contains("exited"));
        let silent = shell(r#"printf '{"id":"%s","megabytes":512}\n' "$2"; cat >/dev/null"#, vec![]);
        let mut held = Client::new(silent, accept(), None, Duration::from_millis(20)).hold(&request, "growth-test1", Duration::from_secs(5)).unwrap();
        let revoked = held.take_revoked().unwrap();
        held.release();
        assert!(revoked.recv_timeout(Duration::from_secs(3)).is_err(), "a release is no revocation");
    }

    #[test]
    fn a_worker_that_answers_wrongly_beside_a_parent_is_an_unverifiable_parent_and_one_that_ends_is_started_again_until_the_wait_ends() {
        let attempts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counted = attempts.clone();
        let wrong: Launch = Arc::new(move |operands| { counted.fetch_add(1, Ordering::AcqRel); shell("echo garbage; cat >/dev/null", vec![])(operands) });
        let (request, lines) = ask(800, None, Duration::from_millis(400), never());
        assert_eq!(Client::new(wrong, accept(), Some("parent-grant".into()), Duration::from_millis(20)).acquire(&request).err(), Some(Refusal::Authentication));
        assert_eq!(attempts.load(Ordering::Acquire), 1);
        assert!(lines.lock().unwrap().iter().any(|line| line.contains("authenticated parent rebuild capacity") && line.contains("authentifizierte Kapazität")));
        for parent in [Some("parent-grant".to_owned()), None] {
            attempts.store(0, Ordering::Release);
            let counted = attempts.clone();
            let ending: Launch = Arc::new(move |operands| { counted.fetch_add(1, Ordering::AcqRel); shell("echo broken >&2; exit 2", vec![])(operands) });
            let (request, lines) = ask(800, None, Duration::from_millis(400), never());
            assert_eq!(Client::new(ending, accept(), parent.clone(), Duration::from_millis(20)).acquire(&request).err(), Some(Refusal::Timeout), "{parent:?}");
            assert!(attempts.load(Ordering::Acquire) >= 2, "{parent:?}");
            assert!(lines.lock().unwrap().first().is_some_and(|line| line.starts_with("[capacity] growth request unit: 800 MB / [capacity] Wachstumsanfrage unit: 800 MB")));
        }
    }

    #[test]
    fn a_worker_that_ends_once_and_is_started_again_books_the_growth() {
        let attempts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counted = attempts.clone();
        let flaky: Launch = Arc::new(move |operands| {
            if counted.fetch_add(1, Ordering::AcqRel) == 0 { shell("echo changed >&2; exit 2", vec![])(operands) } else { shell(r#"printf '{"id":"%s","megabytes":512}\n' "$2"; cat >/dev/null"#, vec![])(operands) }
        });
        let (request, _) = ask(512, None, Duration::from_secs(5), never());
        let held = Client::new(flaky, accept(), Some("parent-grant".into()), Duration::from_millis(20)).acquire(&request).expect("the second worker books");
        assert_eq!(held.megabytes, 512);
        assert_eq!(attempts.load(Ordering::Acquire), 2);
        held.release();
    }

    #[test]
    fn the_worker_operands_carry_the_booking_floor_and_session() {
        let directory = scratch("operands");
        let record = directory.join("operands");
        let launch = shell(r#"printf '%s\n' "$@" > "$RECORD"; printf '{"id":"%s","megabytes":%s}\n' "$2" "$3"; cat >/dev/null"#, vec![("RECORD", record.display().to_string())]);
        let client = Client::new(launch, accept(), None, Duration::from_millis(20)).with_session("agent:one".into(), 3);
        let (request, _) = ask(900, Some(300), Duration::from_secs(5), never());
        let held = client.hold(&request, "growth-test1", Duration::from_secs(5)).unwrap();
        assert!(until(|| record.exists() && std::fs::read_to_string(&record).is_ok_and(|text| text.lines().count() == 6)));
        assert_eq!(std::fs::read_to_string(&record).unwrap().lines().collect::<Vec<_>>(), [LEDGER["const"]["holdGrowthWorker"].as_str().unwrap(), "growth-test1", "900", "300", "agent:one", "3"]);
        held.release();
        let _ = std::fs::remove_dir_all(directory);
    }
}
