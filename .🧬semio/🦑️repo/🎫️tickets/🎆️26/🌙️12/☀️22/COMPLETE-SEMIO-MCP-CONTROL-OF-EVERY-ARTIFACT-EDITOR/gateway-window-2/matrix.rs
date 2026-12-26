
/// 🧹️ `value` without the fields each gateway mints on its own.
fn settled(value: &serde_json::Value) -> serde_json::Value {
    const MINTED: [&str; 9] = ["editId", "id", "transitionId", "mutationId", "alternativeId", "checkpointId", "at", "timestamp", "revision"];
    match value {
        serde_json::Value::Object(members) => serde_json::Value::Object(members.iter().filter(|(key, _)| !MINTED.contains(&key.as_str())).map(|(key, value)| (key.clone(), settled(value))).collect()),
        serde_json::Value::Array(values) => serde_json::Value::Array(values.iter().map(settled).collect()),
        other => other.clone(),
    }
}

/// 📜️ The history content and the document facet of `law`.
fn seen(law: &HeadLaw) -> serde_json::Value {
    let (_, entries, document) = law.state();
    serde_json::json!({ "entries": entries, "document": document })
}

/// ▶️ What `law` answers to one row of the operations table, a refusal included.
fn answer(law: &HeadLaw, operation: &serde_json::Value, arguments: &serde_json::Value) -> serde_json::Value {
    let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
    let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &law.principal, session: &law.session, scope: &scope, now_ms: now_ms() };
    let refused = |error: semio_os_mcp_foundation::errors::GatewayError| serde_json::json!({ "refused": error.message });
    let state = |at: Option<&serde_json::Value>| law.workspace.artifact_state(&caller, HeadLaw::ARTIFACT, &["document".to_string()], at, None, None, |_, _| {}).map_or_else(refused, |answer| answer["untrusted"]["content"].clone());
    match operation["do"].as_str().expect("operation") {
        "history" => law.workspace.artifact_history(&caller, HeadLaw::ARTIFACT, None, None).map_or_else(refused, |answer| answer["untrusted"]["content"].clone()),
        "past" => state(Some(&operation["at"])),
        "live" => {
            let AppFrame::Artifact { pack, spr } = law.exchange(AppCommand::ReadArtifact) else { panic!("a read answers the stored pair") };
            let log = semio_framework_async::block_on(store::os_spr::decode_history(&spr, &store::os_spr::DecodeOptions::default())).expect("history log");
            serde_json::json!({ "pack": pack, "edits": log.edits.iter().map(|edit| edit.id.clone()).collect::<Vec<_>>(), "transitions": log.transitions.len() })
        }
        "export" => serde_json::Value::String(format!("{:?}", law.exchange(AppCommand::ExportMedia { port: "artifact:out".into(), document: Vec::new(), document_spr: Vec::new() }))),
        verb => {
            let done = law.workspace.artifact_history(&caller, HeadLaw::ARTIFACT, None, None).and_then(|history| {
                let decided = serde_json::from_value(history["revision"].clone()).expect("revision stamp");
                law.workspace.apply_artifact_history(&caller, HeadLaw::ARTIFACT, verb, arguments.clone(), Some(&decided))
            });
            serde_json::json!({ "outcome": done.map_or_else(refused, |_| serde_json::Value::Null), "after": settled(&seen(law)) })
        }
    }
}

/// 🔎️ The arguments of an operation, its `$` names resolved against the history of the whole-loading twin.
fn arguments(operation: &serde_json::Value, history: &serde_json::Value) -> serde_json::Value {
    let entries = history["untrusted"]["content"]["entries"].as_array().expect("entries");
    let resolve = |value: &serde_json::Value| match value.as_str() {
        Some("$oldestEdit") => entries.iter().rev().find_map(|entry| entry["editId"].as_str()).map(serde_json::Value::from).expect("an edit"),
        Some("$newestEdit") => entries.iter().find_map(|entry| entry["editId"].as_str()).map(serde_json::Value::from).expect("an edit"),
        Some("$oldestSeq") => entries.iter().rev().find_map(|entry| entry["seq"].as_u64().or_else(|| entry["entrySeq"].as_u64())).map(serde_json::Value::from).expect("a sequence"),
        Some("$alternative") => history["untrusted"]["content"]["alternatives"][0]["id"].clone(),
        Some("$checkpoint") => history["untrusted"]["content"]["checkpoints"][0]["id"].clone(),
        _ => value.clone(),
    };
    operation["args"].as_object().map_or_else(|| serde_json::json!({}), |args| serde_json::Value::Object(args.iter().map(|(key, value)| (key.clone(), resolve(value))).collect()))
}

/// 🧮️ Every row of the operations table: a window-opened document answers as one loaded whole.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn every_operation_on_a_windowed_document_answers_as_on_a_whole_one() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧫️fixtures/history-window-operations.json")).expect("fixture");
    let source = seeded(&fixture["seed"]);
    for row in fixture["rows"].as_array().expect("rows") {
        let name = row["name"].as_str().expect("name");
        let (law, whole) = (HeadLaw::open_at(copy_of(source._root.path())), HeadLaw::open_at(copy_of(source._root.path())));
        whole.probe.load_whole_only();
        law.state();
        whole.state();
        assert_eq!(law.probe.windows(), 1, "{name}: opened by its head");
        for (index, operation) in row["steps"].as_array().expect("steps").iter().enumerate() {
            let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
            let caller = semio_os_mcp_workspace::artifact_history::HistoryCaller { principal: &whole.principal, session: &whole.session, scope: &scope, now_ms: now_ms() };
            let resolved = match operation["args"].is_object() {
                true => arguments(operation, &whole.workspace.artifact_history(&caller, HeadLaw::ARTIFACT, None, None).expect("twin history")),
                false => serde_json::json!({}),
            };
            let loaded = law.probe.loads();
            let (mine, reference) = (answer(&law, operation, &resolved), answer(&whole, operation, &resolved));
            assert_eq!(mine, reference, "{name} step {index}");
            assert!(law.probe.loads() - loaded <= 1, "{name} step {index}: the whole log is loaded at most once");
        }
    }
}

/// 📏️ A windowed document takes many saves and its head follows: the next window stays as short as the first.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn the_window_does_not_grow_with_saves() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧫️fixtures/history-window-operations.json")).expect("fixture");
    let source = seeded(&fixture["seed"]);
    let law = HeadLaw::open_at(copy_of(source._root.path()));
    law.state();
    assert_eq!(law.probe.windows(), 1, "opened by its head");
    for edit in 0..fixture["saves"].as_u64().expect("saves") {
        law.commit(law.prepare(2000 + 40 * edit), &format!("grow-{edit}"));
    }
    let storage = semio_os_kernel::sync::FolderEventLogStorage::new(law._root.path().to_path_buf());
    let most = usize::try_from(fixture["windowEditsAtMost"].as_u64().expect("bound")).expect("bound");
    law.until("wrote a head over the windowed saves", |_| {
        let (_, spr) = semio_framework_async::block_on(storage.read(HeadLaw::ARTIFACT)).expect("read").expect("stored pair");
        semio_framework_async::block_on(store::os_store::text_format::load_window(&spr)).is_some_and(|(_, window)| window.log.edits.len() <= most)
    });
    assert_eq!(law.probe.loads(), 1, "every head was written by the windowed guest");
}
