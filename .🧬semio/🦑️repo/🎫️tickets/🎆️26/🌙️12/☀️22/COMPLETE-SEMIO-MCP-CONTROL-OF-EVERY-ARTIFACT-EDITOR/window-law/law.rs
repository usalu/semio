/// 🪟️ A saved pair opened from its load window and head is the document a full replay opens: same state, revision and
/// identities, the same next edit and the same saved history. Values come from the full replay and from the independent
/// model of `oracle.py`; what the window cannot do yet is written here and marked known red with its reason.
mod window_load_laws {
    use super::*;
    use semio_os_store_initialization_replay::initialization_authority::ArtifactStoreInitializationAuthority;
    use semio_os_store_initialization_replay::{ArtifactStoreReplayInitializer, Phase};
    use semio_os_store_text_io::text_format::{current_history_head, load_window, parse_decoded_document_spr_headed, print_history_records_from};

    type Initializer = ArtifactStoreReplayInitializer<DemoSnapshot, DemoMutation, semio_os_store_testing_doubles::DemoDocumentStoreOwnerProducer>;
    const WIDE: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 64 };

    async fn saved(steps: &[serde_json::Value]) -> (ArtifactPackFiles, ActorId) {
        let mut store = demo_store("window-load", Some(0)).await;
        for step in steps {
            let number = |at: usize| i32::try_from(step[at].as_i64().unwrap()).unwrap();
            let lane = || if step[1] == "Interaction" { HistoryLane::Interaction } else { HistoryLane::Document };
            let command = match step[0].as_str().unwrap() {
                "add" => ArtifactCommand::Apply { mutations: vec![add(number(1))], transaction: None },
                "set" => ArtifactCommand::Apply { mutations: vec![set(number(1))], transaction: None },
                "laneAdd" => ArtifactCommand::ApplyInLane { mutations: vec![add(number(2))], lane: lane(), transaction: None },
                "undo" => ArtifactCommand::Undo,
                "redo" => ArtifactCommand::Redo,
                "laneUndo" => ArtifactCommand::UndoInLane { lane: lane() },
                "laneRedo" => ArtifactCommand::RedoInLane { lane: lane() },
                "checkpoint" => ArtifactCommand::CommitCheckpoint { message: Some("checkpoint".into()), authors: Vec::new() },
                "alternative" => ArtifactCommand::CreateAlternative { name: "branch".into() },
                "save" => {
                    store.snapshot_pack().await.expect("an intermediate save");
                    continue;
                }
                other => panic!("the law names no step {other}"),
            };
            fixture_author(&mut store, command).await.expect("the step authors");
            drain(&mut store);
        }
        let actor = store.local_actor_id().clone();
        (store.snapshot_pack().await.expect("the pair saves"), actor)
    }

    /// 🚪️ The guest's open: the envelope of the window pair, the head's snapshot and chain offered to the retained replay
    /// initializer, one unit per turn. Answers the store and the units.
    async fn opened_window(pack: &[u8], window: &[u8], actor: ActorId) -> Result<(HeadStore, usize), String> {
        let head = current_history_head(window).await.ok_or("the window carries no current head")?;
        let log = semio_os_spr::decode_history(window, &semio_os_spr::DecodeOptions::default()).await.map_err(|error| error.to_string())?;
        let covered = head.state.applied_count();
        let chain = head.state.window();
        let snapshot = <DemoSnapshot as ArtifactPack>::decode_pack(&head.state.snapshot).map_err(|error| format!("{error:?}"))?;
        let parsed = match parse_decoded_document_spr_headed::<DemoSnapshot, DemoMutation, ()>(pack, log, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer, &mut |_| std::ops::ControlFlow::Continue(()), Some(head)).await.map_err(|error| error.to_string())? {
            std::ops::ControlFlow::Continue((parsed, _)) => parsed,
            std::ops::ControlFlow::Break(()) => return Err("parsing stopped".into()),
        };
        let (operation, generation) = (semio_framework_job::OperationId(11), semio_framework_job::Generation(1));
        let mut init = Initializer::new(parsed.into_envelope(), "demo/v1", operation, generation, actor);
        ArtifactStoreInitializationAuthority::open_from_head(&mut init, covered, snapshot, chain);
        let stock = RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
        let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation, generation, stock, || Some(1), u64::MAX, 1 << 24);
        let mut decoder = semio_framework_job::OriginalJobDecodeOwner::empty();
        let mut units = 0;
        let mut failures = Vec::new();
        while !matches!(init.phase, Phase::Complete | Phase::Fault | Phase::Cancelled) && failures.len() < 4 {
            let phase = init.phase;
            if let Err(failure) = caller.turn_with_decoder(WIDE, &mut decoder, |cx| ArtifactStoreInitializationAuthority::step(&mut init, cx).map(|_| ())) {
                failures.push(format!("step {units} at {phase:?}: {}", failure.primary.message()));
            }
            units += 1;
            assert!(units < 200_000, "the window opens in bounded units, stuck at {:?}", init.phase);
        }
        let ended = init.phase;
        let candidate = ArtifactStoreInitializationAuthority::take_candidate(&mut init);
        for _ in 0..65_536 {
            if ArtifactStoreInitializationAuthority::terminal_is_empty(&init) {
                break;
            }
            let phase = init.phase;
            if let Err(failure) = caller.turn_with_decoder(WIDE, &mut decoder, |cx| ArtifactStoreInitializationAuthority::close_step(&mut init, cx)) {
                failures.push(format!("close at {phase:?}: {}", failure.primary.message()));
                break;
            }
        }
        if !ArtifactStoreInitializationAuthority::terminal_is_empty(&init) {
            std::mem::forget(candidate);
            std::mem::forget(init);
            std::mem::forget(decoder);
            std::mem::forget(caller);
            return Err(format!("the initializer ended in {ended:?} and does not close: {failures:?}"));
        }
        while !decoder.terminal_is_empty() {
            caller.turn(WIDE, |cx| {
                decoder.close_on_source(cx)?;
                Ok(())
            }).expect("the decoder closes");
        }
        caller.retire(WIDE);
        match candidate {
            Some(store) => Ok((ArtifactStore(store, Some(close_test_store::<DemoSnapshot, DemoMutation>)), units)),
            None => Err(format!("the replay ended in {ended:?}: {failures:?}")),
        }
    }

    /// 🧹️ Retires what the last command displaced, under the store's own quotes, so that a long history can be authored.
    fn drain(store: &mut HeadStore) {
        for _ in 0..1_000_000 {
            if store.maintenance_retirements_terminal_is_empty() {
                return;
            }
            let demand = store.maintenance_retirements_demands(4096).expect("the displaced owners quote their retirement");
            store.maintenance_retirements_step_cold(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(4096), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) }).expect("a displaced owner retires");
        }
        panic!("the displaced owners did not retire");
    }

    fn ids(store: &HeadStore) -> Vec<String> {
        store.applied_edit_ids().iter().cloned().collect()
    }

    /// ⚖️ What both openings must agree on; the window names only the edits after its omitted ones.
    fn assert_alike(name: &str, when: &str, windowed: &mut HeadStore, whole: &mut HeadStore, omitted: usize) {
        assert_eq!(windowed.snapshot_ref().n, whole.snapshot_ref().n, "{name} {when}: state");
        assert_eq!(windowed.0.content_revision(), whole.0.content_revision(), "{name} {when}: revision");
        assert_eq!(ids(windowed), ids(whole)[omitted..].to_vec(), "{name} {when}: rows of the window");
        assert_eq!(windowed.redo_edit_ids().iter().count(), 0, "{name} {when}: nothing to redo");
        assert_eq!(windowed.0.current_checkpoint_id(), whole.0.current_checkpoint_id(), "{name} {when}: checkpoint");
        assert_eq!(windowed.envelope().active_alternative_id, whole.envelope().active_alternative_id, "{name} {when}: alternative");
    }

    async fn damaged(spr: &[u8], how: &str) -> Vec<u8> {
        if how == "record" {
            let mut bytes = spr.to_vec();
            let at = bytes.len() / 4;
            bytes[at] ^= 0xff;
            return bytes;
        }
        let head = current_history_head(spr).await.expect("the pair carries a head");
        let log = semio_os_spr::decode_history(spr, &semio_os_spr::DecodeOptions::default()).await.expect("history decodes");
        let state = head.state.encode();
        let seal = semio_os_spr::HistorySeal { state: &state[..16], edits: head.edits, transitions: log.transitions.len() };
        semio_os_spr::encode_history_sealed(&log, Some(seal), &semio_os_spr::EncodeOptions { write_backwards_section: true, ..Default::default() }).await.expect("history encodes")
    }

    /// 📍️ Where a case stands: the last line before an abort names the case and the step that reached it.
    fn at(name: &str, step: &str) {
        eprintln!("[window-law] {name}: {step}");
    }

    async fn run(case: &serde_json::Value, next: i32) -> Result<(), String> {
        let name = case["name"].as_str().unwrap();
        let value = i32::try_from(case["value"].as_i64().unwrap()).unwrap();
        at(name, "authoring");
        let (files, actor) = saved(case["steps"].as_array().unwrap()).await;
        at(name, "cutting the window");
        let spr = match case["damage"].as_str() {
            Some(how) => damaged(&files.spr, how).await,
            None => files.spr.clone(),
        };
        let window = load_window(&spr).await;
        if let Some(reason) = case["knownRed"].as_str() {
            if window.is_some() {
                return Err(format!("{name}: a window is given although the case is marked known red ({reason}): write its law and remove the mark"));
            }
            at(name, "known red: replaying the whole log");
            if case["damage"].as_str().is_none() {
                let mut whole = opened(&files.pack, &without_head(&spr).await, actor).await;
                assert_eq!(whole.snapshot_ref().n, Some(value), "{name}: the whole log reaches the model's value");
            }
            eprintln!("known red: {name}: {reason}");
            return Ok(());
        }
        if let Some(reason) = case["whole"].as_str() {
            assert!(window.is_none(), "{name}: {reason}");
            at(name, "replaying the whole log");
            let mut whole = opened(&files.pack, &without_head(&spr).await, actor).await;
            assert_eq!(whole.snapshot_ref().n.unwrap_or_default(), value, "{name}: {reason}");
            return Ok(());
        }
        let (bytes, window) = window.ok_or_else(|| format!("{name}: no window is given"))?;
        let omitted = window.omitted;
        let rows = usize::try_from(case["rows"].as_u64().unwrap()).unwrap();
        let edits = usize::try_from(case["edits"].as_u64().unwrap()).unwrap();
        if omitted + rows != edits && name != "undo-and-redo" {
            return Err(format!("{name}: the window omits {omitted} edits and keeps {rows}, the document has {edits}"));
        }
        at(name, "replaying the whole log");
        let mut whole = opened(&files.pack, &without_head(&spr).await, actor.clone()).await;
        assert_eq!(whole.snapshot_ref().n, Some(value), "{name}: the whole log reaches the model's value");
        at(name, "opening the window");
        let (mut windowed, _) = opened_window(&files.pack, &bytes, actor.clone()).await.map_err(|error| format!("{name}: the window does not open: {error}"))?;
        assert_alike(name, "opened", &mut windowed, &mut whole, omitted);
        at(name, "refused history moves");
        for command in [ArtifactCommand::Undo, ArtifactCommand::Redo] {
            let refused = fixture_author(&mut windowed, command).await.map(|_| ()).map_err(|error| error.to_string());
            if refused.is_ok() {
                return Err(format!("{name}: a window answers a history move: replace the known red expectation by equality with the full replay"));
            }
        }
        assert_alike(name, "after the refused moves", &mut windowed, &mut whole, omitted);
        at(name, "the next edit on the window");
        apply(&mut windowed, vec![add(next)]).await;
        drain(&mut windowed);
        assert_eq!(windowed.snapshot_ref().n, Some(value + next), "{name}: the next edit");
        at(name, "printing the window's records");
        let records = print_history_records_from(windowed.envelope(), 0, 0).await.map_err(|error| format!("{name}: the window's records do not print: {error}"))?;
        let after = semio_os_spr::decode_history(&records, &semio_os_spr::DecodeOptions::default()).await.map_err(|error| error.to_string())?;
        at(name, "cutting the tail to append");
        let tail = semio_os_spr::history_window_tail(&spr, &window, &after).await.map_err(|error| format!("{name}: the save finds no tail: {error:?}"))?;
        let appended = [spr.as_slice(), tail.as_slice()].concat();
        at(name, "replaying the saved log whole");
        let mut reopened = opened(&files.pack, &without_head(&appended).await, actor.clone()).await;
        assert_alike(name, "saved and replayed whole", &mut windowed, &mut reopened, omitted);
        at(name, "cutting the saved window");
        let (again, after_window) = load_window(&appended).await.ok_or_else(|| format!("{name}: the saved pair gives no window"))?;
        at(name, "opening the saved window");
        let (mut second, _) = opened_window(&files.pack, &again, actor).await.map_err(|error| format!("{name}: the saved window does not open: {error}"))?;
        assert_alike(name, "saved and opened from the window", &mut second, &mut reopened, after_window.omitted);
        Ok(())
    }

    /// 🪟️ Every case of the law; all failures are reported together.
    #[semio_framework_async_macros::async_test]
    async fn a_document_opened_from_its_window_is_the_document_a_full_replay_opens() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let next = i32::try_from(law["next"].as_i64().unwrap()).unwrap();
        let only = std::env::var("SEMIO_WINDOW_CASE").ok();
        std::panic::set_hook(Box::new(|info| eprintln!("[window-law] panic: {info}\n{}", std::backtrace::Backtrace::force_capture())));
        let mut failures = Vec::new();
        for case in law["cases"].as_array().unwrap() {
            if only.as_deref().is_none_or(|only| case["name"] == only) {
                let what = format!("{} ({} edits)", case["name"].as_str().unwrap(), case["edits"]);
                match run(case, next).await {
                    Ok(()) => eprintln!("[window-law] RESULT {what}: {}", case["knownRed"].as_str().or(case["whole"].as_str()).unwrap_or("equal")),
                    Err(failure) => {
                        eprintln!("[window-law] RESULT {what}: DIFFERS: {failure}");
                        failures.push(failure);
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    /// 📏️ Opening a window costs the same units for any number of omitted edits.
    #[semio_framework_async_macros::async_test]
    async fn the_units_of_a_window_load_do_not_depend_on_the_number_of_edits() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let mut units = Vec::new();
        for count in law["units"].as_array().unwrap().iter().map(|count| count.as_u64().unwrap()) {
            let steps = (0..count).map(|_| serde_json::json!(["add", 1])).collect::<Vec<_>>();
            let (files, actor) = saved(&steps).await;
            let (bytes, _) = load_window(&files.spr).await.expect("a linear history has a window");
            units.push((count, opened_window(&files.pack, &bytes, actor).await.expect("the window opens").1));
        }
        eprintln!("units of a window load by edits: {units:?}");
        assert!(units.iter().all(|(_, spent)| *spent == units[0].1), "the units of a window load grow with the history: {units:?}");
    }
}
