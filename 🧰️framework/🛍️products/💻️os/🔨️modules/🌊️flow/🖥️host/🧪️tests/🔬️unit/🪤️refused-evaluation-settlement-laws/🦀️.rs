/// 🪤️ Refused evaluation settlement laws: an evaluate answer the extension refuses settles its window and retires its partial ledger row, driven by a language-agnostic JSON fixture.

/// 🧪️ Reads one fixture expectation against the live window latch and partial ledger.
fn check_refused_evaluation_expectation(session: &FlowEvalSession, window: &str, expect: &serde_json::Value, label: &str) {
    if let Some(count) = expect["inFlight"].as_u64() { assert_eq!(u64::from(session.window_extensions_in_flight(window)), count, "{label}: answers outstanding"); }
    if let Some(owed) = expect["owed"].as_bool() { assert_eq!(session.window_tick_owed(window), owed, "{label}: owes a hop"); }
    if let Some(armed) = expect["armed"].as_bool() { assert_eq!(session.window_tick_is_armed(window), armed, "{label}: hop outstanding"); }
    if let Some(rows) = expect["progress"].as_object() {
        for (hash, resumable) in rows { assert_eq!(session.has_evaluation_progress(hash.parse().unwrap()), resumable.as_bool().unwrap(), "{label}: resumable ledger row {hash}"); }
    }
}

/// 🧊️ Runs one cancellation step under the grant its own quote asked for.
fn funded_step(grant: RetainedCloneGrant, session: &mut FlowEvalSession) { funded(grant, |effect| session.preview_cancellation_step(effect)).unwrap(); }

/// ⚖️ LAW: an evaluate answer the extension REFUSES is still an answer — it settles the window's outstanding count, retires the partial row a resume would address, and leaves the window owing a from-scratch hop.
///
/// 🩸️ A resume whose retained job a cancel already retired is refused with a fault, and a fault never reaches the reply receiver that decrements `in_flight`. Without this settlement the window waits for an answer it already received: `window_tick_owed` stays false, the run job parks on `Wait` and the node sits at `computing` for good — the example-switch stall (ticket 26/12/05/GET-PROCEDURAL-3D-WORKING-END-TO-END).
#[test]
fn a_refused_evaluate_answer_settles_its_window_and_owes_a_fresh_evaluation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪤️refused-evaluation/🔣️.json")).unwrap();
    let window = fixture["window"].as_str().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut session = FlowEvalSession::new();
        for (index, step) in case["ops"].as_array().unwrap().iter().enumerate() {
            let label = format!("{name} #{index} {}", step["op"]);
            match step["op"].as_str().unwrap() {
                "arm" => { session.arm_window_tick(window, FIXTURE_SESSION_GRANT).unwrap(); }
                "begin" => { session.begin_window_tick(window, FIXTURE_SESSION_GRANT).unwrap(); }
                "inflight" => { session.note_window_extensions_in_flight(window, step["count"].as_u64().unwrap() as usize, FIXTURE_SESSION_GRANT).unwrap(); }
                "outcome" => { session.note_window_tick_outcome(window, step["unfinished"].as_bool().unwrap(), FIXTURE_SESSION_GRANT).unwrap(); }
                "partial" => { session.resolve_preview_eval_cold(step["hash"].as_str().unwrap().parse().unwrap(), r#"{"done":false,"cancellable":true,"phase":"imprint","unitsDone":1,"unitsTotal":4}"#).unwrap(); }
                "cancel" => { session.cancel_preview_evaluation(window, FIXTURE_SESSION_GRANT).unwrap(); }
                "drain" => { for _ in 0..1_000_000 { if session.preview_cancellation_terminal_is_empty() { break } let demand = session.next_preview_cancellation_demands(FIXTURE_SESSION_GRANT.maximum_copy_bytes).unwrap(); let funded = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(FIXTURE_SESSION_GRANT.maximum_copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) }; funded_step(funded, &mut session); } assert!(session.preview_cancellation_terminal_is_empty(), "{label}: the cancellation drains under its quoted grants"); }
                "resume" => { assert!(session.resume_preview_evaluation(), "{label}: a drained cancellation lifts"); session.note_window_tick_outcome(window, true, FIXTURE_SESSION_GRANT).unwrap(); }
                "refuse" => { session.settle_refused_evaluation(window, step["hash"].as_str().unwrap().parse().unwrap(), FIXTURE_SESSION_GRANT).unwrap(); }
                other => panic!("{label}: unknown fixture op {other}"),
            }
            check_refused_evaluation_expectation(&session, window, &step["expect"], &label);
        }
        session.retire_cold();
    }
}
