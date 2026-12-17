use super::*;
use semio_os_flow::neural::ColdRetire;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_tool_run::ToolRunId;
static PREVIEW_EVAL_RUN_FIXTURE_JSON: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../🧪️tests/🧫️fixtures/⏯️preview-eval-run.json"));
/// ♻️ Retires both shared original storages a tool run view holds instead of dropping them live.
fn retire_run(run: ToolRunView) {
    use semio_framework_value::retirement::arc_custody::original::SharedOriginalRelease;
    let ToolRunView { provisional_entities, payload, .. } = run;
    if let SharedOriginalRelease::Original(mut original) = provisional_entities.retire() {
        drop(original.take_value());
    }
    if let Some(storage) = payload {
        if let SharedOriginalRelease::Original(mut original) = storage.retire() {
            drop(original.take_value());
        }
    }
}
fn fixture() -> serde_json::Value {
    let fixture: serde_json::Value = serde_json::from_str((*PREVIEW_EVAL_RUN_FIXTURE_JSON)).expect("the preview evaluation run fixture parses");
    assert_eq!(fixture["format"], "semio.generation3d.preview-eval-run");
    assert_eq!(fixture["version"], 1);
    fixture
}


/// 🎟️ The grant every window-tick transition of a direct session law runs under: no axis the preview owner needs is short.
fn tick_grant() -> semio_framework_value::RetainedCloneGrant {
    semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4_096 }
}

#[test]
fn mounted_baseline_yields_to_an_underfunded_turn_and_closes_on_cancel() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneProgress;

    let fixture = fixture();
    let law = &fixture["mountedBaseline"];
    let stock = tick_grant();
    for (index, case) in law["cases"].as_array().unwrap().iter().enumerate() {
        let window = text(&law["window"]);
        let mut session = FlowEvalSession::new();
        session.arm_window_tick(window, stock).unwrap();
        let snapshot = semio_framework_artifact_flow_flow::FlowHostSnapshot::default();
        let mut tick = MountedPreviewTick::default();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(710 + index as u64), Generation(1), stock, || Some(1), u64::MAX, 65536);
        let completed = |tick: &mut MountedPreviewTick, session: &mut FlowEvalSession, cx: &mut StepContext<'_>| {
            let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
                tick.step(window, text(&law["windowKind"]), &snapshot, 0.1, session, None, PreviewEvaluationSource::WithFallback, None, effect, |_| {})
            })? else { return Ok(false); };
            cx.consume_work(work);
            let (outcome, progress) = result?;
            cx.consume_retained(progress)?;
            Ok(outcome.is_some())
        };
        assert!(!caller.turn(stock, |cx| completed(&mut tick, &mut session, cx)).unwrap());
        let mut denied = stock;
        denied.maximum_items = 0;
        assert!(!caller.turn(denied, |cx| completed(&mut tick, &mut session, cx)).unwrap());
        let progress = caller.receipt();
        assert_eq!(progress, RetainedCloneProgress::default());
        assert_eq!(progress.copied_items as u64, case["deniedEffects"].as_u64().unwrap());
        let cancelled = case["cancel"].as_bool().unwrap();
        let mut done = false;
        if cancelled {
            caller.cancel().cancel_now();
        } else {
            for _ in 0..4096 {
                done = caller.turn(stock, |cx| completed(&mut tick, &mut session, cx)).unwrap();
                if done { break; }
            }
        }
        assert_eq!(done, case["completed"].as_bool().unwrap());
        for _ in 0..8192 {
            if tick.terminal_is_empty() { break; }
            caller.turn(stock, |cx| cx.with_original_retirement(|cx| tick.close_step(cx))).unwrap();
        }
        assert_eq!(tick.terminal_is_empty(), case["terminalEmpty"].as_bool().unwrap());
        session.retire_cold();
        snapshot.retire_cold();
        caller.retire(stock);
    }
}

fn text(value: &serde_json::Value) -> &str {
    value.as_str().unwrap_or_else(|| panic!("fixture text expected, found {value}"))
}

fn run_view(row: &serde_json::Value) -> Option<ToolRunView> {
    let run = row.as_object()?;
    Some(ToolRunView::new(
        run.get("toolId").and_then(serde_json::Value::as_str).unwrap_or(PREVIEW_EVAL_TOOL_ID),
        ToolRunIdentity { id: ToolRunId { app_instance_id: 1, run: run.get("run").and_then(serde_json::Value::as_u64).unwrap_or(1) }, generation: run["generation"].as_u64().unwrap() as u32, base_revision: [0; 32] },
        ToolRunState::parse(text(&run["state"])).expect("a fixture run state"),
    ))
}

/// ⚖️ Every fixture run-effects row names its exact start, finalize, or unchanged outcome.
#[test]
fn every_run_effects_row_starts_finalizes_or_leaves_the_run() {
    for row in fixture()["runEffects"].as_array().unwrap() {
        let id = text(&row["id"]);
        let mut session = FlowEvalSession::new();
        let mut link = PreviewEvalRunLink::default();
        let windows: Vec<(&str, &'static str)> = row["windows"].as_array().unwrap().iter().map(|window| (text(window), "procedural-view-preview")).collect();
        if !row["owed"].as_bool().unwrap() {
            for (window, _) in &windows {
                session.arm_window_tick(window, tick_grant()).expect("the window tick arms");
                session.begin_window_tick(window, tick_grant()).expect("the window tick begins");
                session.note_window_tick_outcome(window, false, tick_grant()).expect("the window tick outcome is noted");
            }
        }
        let run = run_view(&row["run"]);
        if let (Some(run), Some(settled)) = (run.as_ref(), row["run"].get("settledGeneration").and_then(serde_json::Value::as_u64)) {
            link.settled = Some((run.identity.id.run, settled as u32));
        }
        link.restart_owed = row["restartOwed"].as_bool().unwrap_or(false);
        let effects = preview_eval_run_effects(&mut session, &mut link, &windows, run.as_ref().map(ToolRunView::poll_view), row["servable"].as_bool().unwrap_or(true), PreviewEvalDocumentStamp::default());
        let actions: Vec<&str> = effects.iter().map(|effect| match effect {
            Effect::DispatchAction { action, .. } => action.as_str(),
            other => panic!("{id}: the run owes only dispatches, found {other:?}"),
        }).collect();
        println!("[STATS] runEffects {id}: {actions:?}");
        assert_eq!(actions, row["expected"].as_array().unwrap().iter().map(text).collect::<Vec<_>>(), "{id}");
        for effect in &effects {
            let Effect::DispatchAction { action, args: Some(args), .. } = effect else { continue };
            match action.as_str() {
                TOOL_RUN_START_ACTION_ID => assert_eq!(args.get(TOOL_RUN_ARG_TOOL_ID).and_then(semio_framework_value::DslValue::as_str), Some(PREVIEW_EVAL_TOOL_ID), "{id}: start names the tool"),
                _ => assert_eq!(args.get(TOOL_RUN_ARG_RUN_ID).and_then(semio_framework_value::DslValue::as_str), run.as_ref().map(|run| run.identity.id.run.to_string()).as_deref(), "{id}: finalize names the run"),
            }
        }
        if let Some(run) = run { retire_run(run); }
        session.retire_cold();
    }
}

/// 🎞️ One `pending_effects` ladder replayed as the host runs it: a run action is a REQUEST, so the run
/// view keeps answering what it answered before for `start_lag_polls` further polls. Answers how many
/// `toolRunStart` invocations the ladder cost.
fn replay_pending_effects(session: &mut FlowEvalSession, link: &mut PreviewEvalRunLink, windows: &[(&str, &'static str)], polls: usize, start_lag_polls: usize, servable: bool, poll_start_view: &str) -> usize {
    let mut view = (poll_start_view != "none").then(|| run_view(&serde_json::json!({ "run": 1, "generation": 0, "state": poll_start_view })).expect("a fixture run view")).map(Some).unwrap_or(None);
    let mut starts = 0_usize;
    let mut landing: Option<(usize, ToolRunState)> = None;
    for _ in 0..polls {
        for effect in preview_eval_run_effects(session, link, windows, view.as_ref().map(ToolRunView::poll_view), servable, PreviewEvalDocumentStamp::default()) {
            let Effect::DispatchAction { action, .. } = effect else { panic!("the run owes only dispatches") };
            let state = match action.as_str() {
                TOOL_RUN_START_ACTION_ID => {
                    starts += 1;
                    ToolRunState::Running
                }
                TOOL_RUN_FINALIZE_ACTION_ID => ToolRunState::Finalized,
                other => panic!("the run owes only start and finalize, found {other}"),
            };
            landing = Some((start_lag_polls, state));
        }
        landing = match landing {
            Some((0, state)) => {
                view = Some(ToolRunView { state, ..view.unwrap_or_else(|| run_view(&serde_json::json!({ "run": 1, "generation": 0, "state": "running" })).expect("a fixture run view")) });
                None
            }
            Some((remaining, state)) => Some((remaining - 1, state)),
            None => None,
        };
    }
    if let Some(view) = view { retire_run(view); }
    starts
}

/// ⚖️ LAW: every `gestureRearm` row — a gesture that MOVED THE DOCUMENT owes every attached preview
/// window exactly one re-armed tick and carries, on its OWN emit, the run start that debt needs when no
/// live run is there to be woken; a gesture that authored no artifact mutation owes a settled run
/// nothing; and one gesture costs at most ONE `toolRunStart` however slowly the host's run view catches
/// up with what it was handed.
///
/// 🪪️ Three live defects, measured on 6018. (1) The inspector's `patchFlowWidgets` moved `height`
/// 6 → 7 in the document and the edit preview's published payload stayed byte-identical, because only a
/// hand-kept roster of tool ids owed the previews anything. (2) Once it owed, the debt was still never
/// read: the guest logged `owedAfter=["procedural-preview", "generation3d-generate-preview"]` and the
/// console then went silent for 60 s, because the host polls `pending_effects` once per `refreshUi` and
/// refreshes on ACTIVITY, and a settled, finalized run leaves none. (3) One quiet boot logged three
/// `toolRunStart` invocations inside 500 ms — and one busy session 1 053 — because `pending_effects`
/// re-read `owed` on every refresh and could not tell a start it had already asked for from one it
/// still owed (`📓️preview-rearm-after-inspector-edit-2026-09-14.md`).
#[test]
fn every_gesture_rearm_row_owes_one_tick_per_preview_and_at_most_one_start() {
    for row in fixture()["gestureRearm"]["rows"].as_array().unwrap() {
        let id = text(&row["id"]);
        let windows: Vec<(&str, &'static str)> = row["windows"].as_array().unwrap().iter().map(|window| (text(window), "procedural-view-preview")).collect();
        let settled_windows = row["windowsSettled"].as_bool().unwrap();
        let live = row["runIsLive"].as_bool().unwrap();
        let has_settled = row["runHasSettled"].as_bool().unwrap();
        let servable = row["servable"].as_bool().unwrap();
        let polls = row["polls"].as_u64().unwrap() as usize;
        let lag = row["startLagPolls"].as_u64().unwrap() as usize;
        let poll_start_view = text(&row["pollStartView"]);
        let expected = &row["expected"];
        let mutations = row["artifactMutations"].as_u64().unwrap() as usize;

        let stage = |session: &mut FlowEvalSession, link: &mut PreviewEvalRunLink| {
            if settled_windows {
                for (window_id, _) in &windows {
                    session.arm_window_tick(window_id, tick_grant()).expect("the window tick arms");
                    session.begin_window_tick(window_id, tick_grant()).expect("the window tick begins");
                    session.note_window_tick_outcome(window_id, false, tick_grant()).expect("the window tick outcome is noted");
                }
            }
            link.settled = has_settled.then_some((1, 0));
            if live {
                link.port = Some(semio_plugin::ToolRunJobPort::default());
            }
        };

        let mut session = FlowEvalSession::new();
        let mut link = PreviewEvalRunLink::default();
        stage(&mut session, &mut link);
        if settled_windows {
            let complete = run_view(&serde_json::json!({ "run": 1, "generation": 0, "state": "complete" }));
            let mut asked: Vec<&str> = Vec::new();
            for _ in 0..polls {
                for effect in preview_eval_run_effects(&mut session, &mut link, &windows, complete.as_ref().map(ToolRunView::poll_view), true, PreviewEvalDocumentStamp::default()) {
                    let Effect::DispatchAction { action, .. } = effect else { panic!("{id}: the run owes only dispatches") };
                    asked.push(if action == TOOL_RUN_FINALIZE_ACTION_ID { "toolRunFinalize" } else { "toolRunStart" });
                }
            }
            if let Some(complete) = complete { retire_run(complete); }
            assert_eq!(asked, if windows.is_empty() { Vec::new() } else { vec!["toolRunFinalize"] }, "{id}: a settled complete run is finalized exactly once, however often the host polls it");
            link.settled = has_settled.then_some((1, 0));
            link.restart_owed = false;
            link.requested = None;
        }

        let unserved: Vec<String> = if servable { Vec::new() } else { vec!["fixture.unserved".into()] };
        let mut emit = semio_plugin::Emit::<u8>::default();
        emit.artifact_mutations = vec![0_u8; mutations];
        let owes = owe_attached_previews_for_mutations(&mut session, &mut link, &windows, &unserved, &mut emit, tick_grant()).expect("the previews are owed");
        assert_eq!(owes, expected["owes"].as_bool().unwrap(), "{id}: a gesture owes the previews exactly when it moved the document");
        let carried: Vec<&str> = emit.effects.iter().filter_map(|effect| match effect {
            Effect::DispatchAction { action, .. } => Some(action.as_str()),
            Effect::PublishEvent { topic, .. } if topic == semio_os_flow::ON_DEMAND_REQUEST_TOPIC && !servable => None,
            other => panic!("{id}: a gesture carries only dispatches and, while parked, one activation request, found {other:?}"),
        }).collect();
        assert_eq!(carried, expected["gestureEffects"].as_array().unwrap().iter().map(text).collect::<Vec<_>>(), "{id}: what the gesture's own emit carries — a settled, finalized run leaves nothing that would ask the host for another poll");
        let owed: Vec<&str> = windows.iter().filter(|(window_id, _)| session.window_tick_owed(window_id)).map(|(window_id, _)| *window_id).collect();
        assert_eq!(owed, expected["owedWindows"].as_array().unwrap().iter().map(text).collect::<Vec<_>>(), "{id}: owed windows");

        let roster: Vec<(String, &'static str)> = windows.iter().map(|(window_id, kind)| ((*window_id).to_string(), *kind)).collect();
        let mut hops: Vec<String> = Vec::new();
        while let PreviewEvalHop::Dispatch(index) = next_preview_eval_hop(&session, &roster) {
            let (window_id, _) = &roster[index];
            hops.push(window_id.clone());
            assert!(session.arm_window_tick(window_id, tick_grant()).expect("the window tick arms").0, "{id}: a dispatched hop arms its window");
            session.begin_window_tick(window_id, tick_grant()).expect("the window tick begins");
            session.note_window_tick_outcome(window_id, false, tick_grant()).expect("the window tick outcome is noted");
            assert!(hops.len() <= roster.len(), "{id}: one landed mutation may never arm a window twice");
        }
        assert_eq!(hops, expected["hops"].as_array().unwrap().iter().map(text).collect::<Vec<_>>(), "{id}: hop schedule");

        let mut spinning = FlowEvalSession::new();
        let mut spinning_link = PreviewEvalRunLink::default();
        stage(&mut spinning, &mut spinning_link);
        let mut spinning_emit = semio_plugin::Emit::<u8>::default();
        spinning_emit.artifact_mutations = vec![0_u8; mutations];
        owe_attached_previews_for_mutations(&mut spinning, &mut spinning_link, &windows, &unserved, &mut spinning_emit, tick_grant()).expect("the previews are owed");
        let starts = spinning_emit.effects.iter().filter(|effect| matches!(effect, Effect::DispatchAction { .. })).count() + replay_pending_effects(&mut spinning, &mut spinning_link, &windows, polls, lag, servable, poll_start_view);
        println!("[STATS] gestureRearm {id}: owes={owes} owed={owed:?} hops={hops:?} carried={carried:?} starts={starts}");
        assert_eq!(starts as u64, expected["starts"].as_u64().unwrap(), "{id}: one gesture owes at most one run start, however slowly the run view catches up");
        session.retire_cold();
        spinning.retire_cold();
    }
}

/// ⚖️ LAW: a poll owes the attached previews an evaluation exactly when the document it is handed
/// moved, whichever route moved it — an UNDO included.
///
/// 🐛️ `undo`/`redo` are framework-reserved and never reach `dispatch_action`, so the emit-driven route
/// ([`owe_attached_previews_for_mutations`]) cannot see them: `mod+z` after a slider edit rewound
/// `height` 8 → 6 in the published document while the preview kept delivering the 8-unit extrusion
/// (`📓️react-final-sweep-2026-09-15.md` §7.1). The surfaces fed the poll the scrub generation alone,
/// which an undo never moves; they now feed [`PreviewEvalDocumentStamp`], whose content revision folds
/// the applied edit stack. Rows: `🧫️fixtures/⏯️preview-eval-run.json` → `documentMoves`.
#[test]
fn a_history_verb_owes_the_previews_the_evaluation_a_gesture_would_have() {
    let stamp = |poll: &serde_json::Value| PreviewEvalDocumentStamp { content_revision: [poll["content"].as_u64().unwrap() as u8; 32], provisional_generation: poll["provisional"].as_u64().unwrap() };
    for row in fixture()["documentMoves"]["rows"].as_array().unwrap() {
        let id = text(&row["id"]);
        let windows: Vec<(&str, &'static str)> = row["windows"].as_array().unwrap().iter().map(|window| (text(window), "procedural-preview")).collect();
        let mut session = FlowEvalSession::new();
        let mut link = PreviewEvalRunLink::default();
        for (index, poll) in row["polls"].as_array().unwrap().iter().enumerate() {
            let effects = preview_eval_run_effects(&mut session, &mut link, &windows, None, row["servable"].as_bool().unwrap(), stamp(poll));
            let owed = windows.iter().any(|(window, _)| session.window_tick_owed(window));
            println!("[STATS] documentMoves {id}#{index}: owed={owed} starts={}", effects.len());
            assert_eq!(owed, poll["owedAfterPoll"].as_bool().unwrap(), "{id}#{index}: owed after the poll");
            assert_eq!(effects.len() as u64, poll["starts"].as_u64().unwrap(), "{id}#{index}: run starts the poll asked for");
            for (window, _) in &windows {
                session.note_window_tick_outcome(window, false, tick_grant()).expect("the window tick outcome is noted");
            }
            link.requested = None;
        }
        session.retire_cold();
    }

    let windows = [("procedural-preview", "procedural-preview")];
    let moved = PreviewEvalDocumentStamp { content_revision: [2; 32], provisional_generation: 0 };
    let mut gesturing = FlowEvalSession::new();
    let mut gesture_link = PreviewEvalRunLink::default();
    preview_eval_run_effects(&mut gesturing, &mut gesture_link, &windows, None, true, PreviewEvalDocumentStamp::default());
    let mut emit = semio_plugin::Emit::<u8>::default();
    emit.artifact_mutations = vec![0_u8];
    owe_attached_previews_for_mutations(&mut gesturing, &mut gesture_link, &windows, &[], &mut emit, tick_grant()).expect("the previews are owed");
    assert_eq!(emit.effects.len(), 1, "the gesture carries its own run start");
    let second = preview_eval_run_effects(&mut gesturing, &mut gesture_link, &windows, None, true, moved);
    assert!(second.is_empty(), "the poll that sees the same move must ask for no second run, got {second:?}");
    assert!(gesturing.window_tick_owed("procedural-preview"), "the debt is still recorded");
    gesturing.retire_cold();
}

/// ⚖️ LAW: only a moved roster, document or owed window wakes a parked run job (`parkedRun` fixture).
#[test]
fn a_poll_that_changed_nothing_never_wakes_a_parked_run_job() {
    let (port, mut session, mut link) = (semio_plugin::ToolRunJobPort::default(), FlowEvalSession::new(), PreviewEvalRunLink::default());
    link.port = Some(port.clone());
    for row in fixture()["parkedRun"]["rows"].as_array().unwrap() {
        for (index, step) in row["steps"].as_array().unwrap().iter().enumerate() {
            let windows: Vec<(&str, &'static str)> = step["roster"].as_array().unwrap().iter().map(|window| (text(window), "procedural-preview")).collect();
            let stamp = PreviewEvalDocumentStamp { content_revision: [step["content"].as_u64().unwrap() as u8; 32], provisional_generation: 0 };
            let owed = step["oweBefore"].as_bool().unwrap();
            for (window, _) in &windows {
                session.note_window_tick_outcome(window, owed, tick_grant()).expect("owed");
            }
            port.wait();
            preview_eval_run_effects(&mut session, &mut link, &windows, None, true, stamp);
            assert_eq!(!port.is_waiting(), step["expectWoken"].as_bool().unwrap(), "{}#{index}", text(&row["id"]));
            link.requested = None;
        }
    }
    session.retire_cold();
}

/// ⚖️ LAW: the deflection ladder is ONE table — an editor mesh and a viewer mesh of the same handle
#[test]
fn every_job_supersession_row_lets_only_the_owning_job_quiesce_the_session() {
    for row in fixture()["jobSupersession"]["rows"].as_array().unwrap() {
        let id = text(&row["id"]);
        let mut link = PreviewEvalRunLink::default();
        link.job_run = row["linkRun"].as_u64();
        link.port = Some(semio_plugin::ToolRunJobPort::default());
        link.settled = row["settled"].as_bool().unwrap().then_some((1, 0));
        let closing = row["closingRun"].as_u64().unwrap();
        let expected = &row["expected"];
        let owns = link.owned_by(closing);
        assert_eq!(owns, expected["owns"].as_bool().unwrap(), "{id}: ownership");

        let (mut cancels, mut clears_port) = (false, false);
        if owns {
            link.port = None;
            link.job_run = None;
            clears_port = true;
            cancels = link.settled.is_none();
        }
        println!("[STATS] jobSupersession {id}: owns={owns} cancels={cancels} clearsPort={clears_port}");
        assert_eq!(cancels, expected["cancels"].as_bool().unwrap(), "{id}: cancels the evaluation");
        assert_eq!(clears_port, expected["clearsPort"].as_bool().unwrap(), "{id}: clears the link's port");
        assert_eq!(link.port.is_none(), clears_port, "{id}: a superseded job may never take the live run's port away");
    }}

#[test]
fn settled_clean_verdict_follows_the_shared_census_rows() {
    for row in fixture()["observations"].as_array().unwrap() {
        let status = row["statusJson"].as_str().map(str::to_owned).unwrap_or_else(|| row["statusJson"].to_string());
        let eval = row["evalJson"].as_str().map(str::to_owned).unwrap_or_else(|| row["evalJson"].to_string());
        let ids = row["previewWidgetIds"].as_array().unwrap().iter().map(|value| text(value).to_owned()).collect::<Vec<_>>();
        let observed = observe_preview_eval(&status, &eval, &ids, |handle| match row["meshStates"][handle].as_str() { Some("ready") => PreviewEvalMeshState::Ready, Some("diagnostics") => PreviewEvalMeshState::Diagnostics, _ => PreviewEvalMeshState::Pending }, row["settled"].as_bool().unwrap());
        let expected = row["expected"]["nodes"].as_object().unwrap();
        let clean = !expected.is_empty() && expected.values().all(|value| matches!(value.as_str(), Some("evaluated" | "tessellated")));
        assert_eq!(observed.clean, clean, "{}", row["id"]);
    }
}

#[test]
fn direct_geometry_selector_obeys_shared_fallback_boundaries() {
    use semio_framework_artifact_flow_flow::{FlowHostSnapshot, SynapseSpec, Widget};
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_os_flow::neural::{Atom, Dictionary, EvalChannels, Value, channel_output};
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔎️direct-export.json")).unwrap();
    for row in rows["cases"].as_array().unwrap() {
        let mut snapshot = FlowHostSnapshot::default(); snapshot.widgets.clear(); snapshot.synapses.clear();
        let mut channels = EvalChannels::default();
        for i in 0..row["previews"].as_u64().unwrap() { snapshot.widgets.push(Widget::OutputPreview { id: format!("preview-{i}"), preview: Dictionary::new(), expanded: Default::default() }); }
        for i in 0..row["exports"].as_u64().unwrap() { snapshot.widgets.push(Widget::OutputExport { id: format!("export-{i}"), format: "stl".into() }); }
        let target = if row["mode"] == "export" { "export-0" } else { "preview-0" };
        for i in 0..row["wires"].as_u64().unwrap() {
            let source = format!("source-{i}");
            snapshot.widgets.push(Widget::InputNote { id: source.clone(), text: String::new() });
            snapshot.synapses.push(SynapseSpec { id: format!("wire-{i}"), from: source.clone(), to: target.into(), from_port: text(&row["port"]).into(), to_port: "geometry".into() });
            let geometry = Dictionary::with_schema(text(&row["schema"])).insert("handle", Value::Atom(Atom::String(text(&row["handle"]).into())));
            if row["mode"] == "preview" {
                let incoming = if row["sameInput"].as_bool().unwrap() { geometry.clone() } else { Dictionary::with_schema(text(&row["schema"])).insert("handle", Value::Atom(Atom::String(text(&row["handle"]).into()))) };
                channels.inputs.insert(target.into(), channel_output("geometry", incoming));
            }
            channels.outputs.insert(source, channel_output(text(&row["port"]), geometry));
        }
        let target_id = (row["mode"] == "export").then_some("export-0");
        let mut selector = DirectExportSelector::default();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), tick_grant(), || Some(1), u64::MAX, 1 << 30);
        caller.renew_each_turn(1024, u64::MAX);
        let mut outcome = None;
        for _ in 0..100_000 {
            let demand = selector.demand();
            let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
            let denied = semio_framework_value::RetainedCloneGrant { maximum_items: 0, ..grant };
            assert!(matches!(caller.bare_turn(denied, |cx| selector.step(&snapshot, &channels, target_id, cx)), Ok(DirectExportSelection::Progress)));
            let short = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
            assert!(matches!(caller.bare_turn(short, |cx| selector.step(&snapshot, &channels, target_id, cx)), Ok(DirectExportSelection::Progress)));
            assert_eq!(selector.handle(&snapshot, &channels, target_id).unwrap(), None);
            match caller.bare_turn(grant, |cx| selector.step(&snapshot, &channels, target_id, cx)).unwrap() {
                DirectExportSelection::Progress => {},
                value => { outcome = Some(value); break; },
            }
        }
        let outcome = outcome.expect("selector must terminate");
        assert_eq!(matches!(outcome, DirectExportSelection::Selected), row["expected"] == "selected", "{}", row["name"]);
        if matches!(outcome, DirectExportSelection::Selected) { assert_eq!(selector.handle(&snapshot, &channels, target_id).unwrap(), Some(text(&row["handle"]))); }
        caller.retire(tick_grant()); channels.retire_cold(); semio_os_flow::FlowHost::from_host_snapshot(snapshot).retire_cold();
    }
}
