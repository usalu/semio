type HeadStore = ArtifactStore<DemoSnapshot, DemoMutation>;

/// 🎲️ One random command of a history; refusals (nothing to undo, an unchanged checkpoint) are part of the history too.
async fn random_step(store: &mut HeadStore, state: &mut u64) {
    let mut next = || {
        *state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(*state >> 33).unwrap()
    };
    let checkpoints = store.envelope().vcs.checkpoints.iter().map(|checkpoint| checkpoint.id.clone()).collect::<Vec<_>>();
    let alternatives = store.envelope().vcs.alternatives.iter().map(|alternative| alternative.id.clone()).collect::<Vec<_>>();
    let command = match next() % 10 {
        0 => ArtifactCommand::Undo,
        1 => ArtifactCommand::Redo,
        2 => ArtifactCommand::CommitCheckpoint { message: Some("checkpoint".into()), authors: Vec::new() },
        3 => ArtifactCommand::CreateAlternative { name: format!("branch {}", next() % 100) },
        4 if !alternatives.is_empty() => ArtifactCommand::SwitchAlternative { alternative_id: alternatives[next() % alternatives.len()].clone() },
        5 if !checkpoints.is_empty() => ArtifactCommand::CheckoutCheckpoint { checkpoint_id: checkpoints[next() % checkpoints.len()].clone() },
        _ => ArtifactCommand::Apply { mutations: vec![add(i32::try_from(next() % 9).unwrap() - 4)], transaction: None },
    };
    let _ = fixture_author(store, command).await;
}

async fn opened(pack: &[u8], spr: &[u8], actor: ActorId) -> HeadStore {
    let store = semio_os_store_codec_factory::lifted_store::store_from_pair::<DemoSnapshot, DemoMutation>(pack, spr, actor, || Ok(fixture_demo_owners()), None, &mut |_| std::ops::ControlFlow::Continue(())).await.expect("the pair opens");
    ArtifactStore(store, Some(close_test_store::<DemoSnapshot, DemoMutation>))
}

/// 📸️ Everything a reader of an open store sees: state, revision, cursor, ledgers, conflicts and every past state.
fn observed(store: &mut semio_os_store_engine::lifted_store::ArtifactStore<DemoSnapshot, DemoMutation>) -> String {
    let applied = store.applied_edit_ids().iter().cloned().collect::<Vec<_>>();
    let past = (0..=applied.len()).map(|length| store.read_prefix_state(length, |state| state.n).expect("a past state reads")).collect::<Vec<_>>();
    format!(
        "state={:?} revision={:?} applied={applied:?} redo={:?} checkpoint={:?} alternative={:?} changes={:?} checkpoints={:?} alternatives={:?} conflicts={} past={past:?}",
        store.snapshot_ref().n,
        store.content_revision(),
        store.redo_edit_ids().iter().cloned().collect::<Vec<_>>(),
        store.current_checkpoint_id(),
        store.envelope().active_alternative_id,
        store.envelope().vcs.changes.iter().collect::<Vec<_>>(),
        store.envelope().vcs.checkpoints.iter().collect::<Vec<_>>(),
        store.envelope().vcs.alternatives.iter().collect::<Vec<_>>(),
        store.envelope().conflicts.len(),
    )
}

async fn without_head(spr: &[u8]) -> Vec<u8> {
    let log = semio_os_spr::decode_history(spr, &semio_os_spr::DecodeOptions::default()).await.expect("history decodes");
    semio_os_spr::encode_history(&log, &semio_os_spr::EncodeOptions { write_backwards_section: true, ..Default::default() }).await.expect("history encodes")
}

/// 🧾️ The bounded encoder preserves a separately assembled complete empty-history stream.
#[semio_framework_async_macros::async_test]
async fn bounded_empty_history_matches_independent_full_spr_witness() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️empty-history.json")).unwrap();
    let store=demo_store(fixture["id"].as_str().unwrap(),Some(0)).await;
    let expected=hex(fixture["hex"].as_str().unwrap());
    let (_,actual)=store.0.snapshot_pair_bounded(|_,spr|spr<=expected.len()).await.expect("valid bounded history").expect("headless history fits");
    assert_eq!(actual,expected);
}

/// 📏️ The full-archive budget selects only the optional head and never changes the history or store.
#[semio_framework_async_macros::async_test]
async fn bounded_pair_preserves_history_and_uses_head_only_when_it_fits() {
    let law: serde_json::Value = serde_json::from_str(include_str!("📏️budget.json")).unwrap();
    let mut store = demo_store("bounded-head", Some(0)).await;
    apply(&mut store, vec![add(1)]).await;
    apply(&mut store, vec![add(2)]).await;
    let actor = store.local_actor_id().clone();
    let (pack, headed) = store.0.snapshot_pair().await.expect("headed pair");
    let headless = without_head(&headed).await;
    assert!(headless.len() < headed.len());
    let before = observed(&mut store.0);
    for row in law["cases"].as_array().unwrap() {
        let limit = match row["limit"].as_str().unwrap() {
            "headed" => pack.len() + headed.len(),
            "headless" => pack.len() + headless.len(),
            "below-headless" => pack.len() + headless.len() - 1,
            _ => panic!("unknown fixture limit"),
        };
        let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let measured = calls.clone();
        let pair = store.0.snapshot_pair_bounded(move |pack, spr| { measured.fetch_add(1, std::sync::atomic::Ordering::Relaxed); pack + spr <= limit }).await.expect("bounded save");
        assert_eq!(calls.load(std::sync::atomic::Ordering::Relaxed), row["fitCalls"].as_u64().unwrap() as usize);
        match row["selection"].as_str().unwrap() {
            "refused" => assert!(pair.is_none()),
            selection => {
                let (actual_pack, actual_spr) = pair.expect("pair fits");
                assert_eq!(actual_pack, pack);
                assert_eq!(actual_spr.as_slice(), if selection == "headed" { headed.as_slice() } else { headless.as_slice() });
                let mut reopened = opened(&actual_pack, &actual_spr, actor.clone()).await;
                assert_eq!(observed(&mut reopened.0), before);
            }
        }
        assert_eq!(observed(&mut store.0), before);
    }
    let mut by_head = opened(&pack, &headed, actor.clone()).await;
    let mut by_replay = opened(&pack, &headless, actor).await;
    for command in [ArtifactCommand::Undo, ArtifactCommand::Redo] {
        assert_eq!(fixture_author(&mut by_head, command.clone()).await.map(|_| ()).map_err(|e| e.to_string()), fixture_author(&mut by_replay, command).await.map(|_| ()).map_err(|e| e.to_string()));
        assert_eq!(observed(&mut by_head.0), observed(&mut by_replay.0));
    }
}

/// ⏱️ Every saved pair carries a head that leaves at most `bound` edits and no transition to replay.
async fn assert_replays_at_most(spr: &[u8], bound: usize, seed: u64) {
    match semio_os_spr::history_head(spr).await {
        Ok(semio_os_spr::HistoryHead::Current { later_edits, later_transitions: 0, .. }) => assert!(later_edits <= bound, "seed {seed}: {later_edits} edits are left to replay, more than {bound}"),
        other => panic!("seed {seed}: the saved pair carries no usable head: {other:?}"),
    }
}

/// 📇️ Opening a saved pair by its head equals opening it by replaying its events, directly and after further undo and redo.
#[semio_framework_async_macros::async_test]
async fn opening_by_head_equals_opening_by_replay_for_random_histories() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for seed in law["seeds"].as_array().unwrap().iter().map(|seed| seed.as_u64().unwrap()) {
        let mut store = demo_store("history-head", Some(0)).await;
        let mut state = seed;
        for step in 0..law["steps"].as_u64().unwrap() {
            random_step(&mut store, &mut state).await;
            if step % law["saveEvery"].as_u64().unwrap() == 0 {
                let saved = store.snapshot_pack().await.expect("an intermediate save");
                if store.envelope().viewer_checkpoint_id.is_none() {
                    assert_replays_at_most(&saved.spr, semio_os_store_engine::lifted_store::HISTORY_HEAD_MAXIMUM_LATER_EDITS, seed).await;
                }
            }
        }
        let files = store.snapshot_pack().await.expect("the pair saves");
        if store.envelope().viewer_checkpoint_id.is_none() {
            assert_replays_at_most(&files.spr, semio_os_store_engine::lifted_store::HISTORY_HEAD_MAXIMUM_LATER_EDITS, seed).await;
        }
        let actor = store.local_actor_id().clone();
        let mut by_head = opened(&files.pack, &files.spr, actor.clone()).await;
        let mut by_replay = opened(&files.pack, &without_head(&files.spr).await, actor).await;
        assert_eq!(observed(&mut by_head.0), observed(&mut by_replay.0), "seed {seed}");
        assert_eq!(by_head.snapshot_ref().n, store.snapshot_ref().n, "seed {seed}");
        for command in [ArtifactCommand::Undo, ArtifactCommand::Undo, ArtifactCommand::Redo] {
            let head = fixture_author(&mut by_head, command.clone()).await.map(|_| ()).map_err(|error| error.to_string());
            let replay = fixture_author(&mut by_replay, command).await.map(|_| ()).map_err(|error| error.to_string());
            assert_eq!(head, replay, "seed {seed}");
            assert_eq!(observed(&mut by_head.0), observed(&mut by_replay.0), "seed {seed}");
        }
    }
}

/// 🩹️ A head whose state does not decode is left aside: the pair opens by replay to the same document, undo included.
#[semio_framework_async_macros::async_test]
async fn a_pair_whose_head_does_not_decode_opens_by_replay() {
    let mut store = demo_store("history-head", Some(0)).await;
    apply(&mut store, vec![add(1)]).await;
    apply(&mut store, vec![add(2)]).await;
    let saved = store.snapshot_pack().await.expect("the pair saves");
    let log = semio_os_spr::decode_history(&saved.spr, &semio_os_spr::DecodeOptions::default()).await.expect("history decodes");
    let seal = semio_os_spr::HistorySeal { state: b"damaged", edits: log.edits.len(), transitions: log.transitions.len() };
    let damaged = semio_os_spr::encode_history_sealed(&log, Some(seal), &semio_os_spr::EncodeOptions { write_backwards_section: true, ..Default::default() }).await.expect("history encodes");
    let actor = store.local_actor_id().clone();
    let mut reopened = opened(&saved.pack, &damaged, actor.clone()).await;
    let mut replayed = opened(&saved.pack, &without_head(&saved.spr).await, actor).await;
    assert_eq!(reopened.snapshot_ref().n, Some(3));
    assert_eq!(observed(&mut reopened.0), observed(&mut replayed.0));
    for store in [&mut reopened, &mut replayed] {
        fixture_author(store, ArtifactCommand::Undo).await.expect("undo after reopening");
    }
    assert_eq!(observed(&mut reopened.0), observed(&mut replayed.0));
}

/// 🗞️ A pair saved by appending decodes like the pair written whole, after every step of random histories and after two
/// thousand edits.
#[semio_framework_async_macros::async_test]
async fn a_pair_saved_by_appending_equals_the_whole_write() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let decoded = |spr: Vec<u8>| async move { semio_os_spr::decode_history(&spr, &semio_os_spr::DecodeOptions::default()).await.expect("history decodes") };
    for seed in law["seeds"].as_array().unwrap().iter().map(|seed| seed.as_u64().unwrap()) {
        let mut store = demo_store("history-head", Some(0)).await;
        let mut state = seed;
        for _ in 0..law["steps"].as_u64().unwrap() {
            random_step(&mut store, &mut state).await;
            let (pack, spr) = store.saved_pair().await.expect("the pair saves by appending");
            let whole = store.snapshot_pack().await.expect("the pair saves whole");
            assert_eq!(pack, whole.pack, "seed {seed}");
            assert_eq!(decoded(spr).await, decoded(whole.spr).await, "seed {seed}");
        }
    }
    let mut store = demo_store("history-head", Some(0)).await;
    for edit in 1..=2_000 {
        apply(&mut store, vec![add(1)]).await;
        let (pack, spr) = store.saved_pair().await.expect("the pair saves by appending");
        if edit % 500 == 0 {
            assert_eq!(decoded(spr.clone()).await, decoded(store.snapshot_pack().await.expect("the pair saves whole").spr).await, "edit {edit}");
            let actor = store.local_actor_id().clone();
            assert_eq!(opened(&pack, &spr, actor).await.snapshot_ref().n, store.snapshot_ref().n, "edit {edit}");
        }
    }
}

/// 🌱️ A fresh pair opens to the same content with an empty history, and the store it came from keeps its own.
#[semio_framework_async_macros::async_test]
async fn a_fresh_pair_holds_the_same_content_and_no_event() {
    let mut store = demo_store("history-head", Some(0)).await;
    apply(&mut store, vec![add(1)]).await;
    apply(&mut store, vec![add(2)]).await;
    let whole = store.snapshot_pack().await.expect("the pair saves");
    let (pack, spr) = store.fresh_pair().await.expect("a fresh pair");
    let log = semio_os_spr::decode_history(&spr, &semio_os_spr::DecodeOptions::default()).await.expect("history decodes");
    assert_eq!((log.edits.len(), log.transitions.len()), (0, 0));
    let actor = store.local_actor_id().clone();
    let mut fresh = opened(&pack, &spr, actor).await;
    assert_eq!(fresh.snapshot_ref().n, store.snapshot_ref().n);
    assert!(fresh.applied_edit_ids().is_empty());
    assert_eq!(store.snapshot_pack().await.expect("the old pair saves").spr, whole.spr);
}

/// ➕️ Appending events to a saved pair keeps its head, which then leaves exactly the appended events to replay.
#[semio_framework_async_macros::async_test]
async fn appending_events_to_a_saved_pair_keeps_its_head() {
    let mut store = demo_store("history-head", Some(0)).await;
    apply(&mut store, vec![add(1)]).await;
    let saved = store.snapshot_pack().await.expect("the pair saves");
    apply(&mut store, vec![add(2)]).await;
    let later = semio_os_spr::decode_history(&store.snapshot_pack().await.expect("the longer pair saves").spr, &semio_os_spr::DecodeOptions::default()).await.expect("history decodes");
    let appended = semio_os_store_text_io::text_format::append_history_events_to_spr(&saved.spr, &later.edits.iter().skip(1).cloned().collect::<Vec<_>>(), &[]).await.expect("the events append");
    assert!(matches!(semio_os_spr::history_head(&appended).await, Ok(semio_os_spr::HistoryHead::Current { edits: 1, later_edits: 1, later_transitions: 0, .. })), "the head covers the saved edit");
    let mut reopened = opened(&saved.pack, &appended, store.local_actor_id().clone()).await;
    assert_eq!(reopened.snapshot_ref().n, Some(3));
    assert_eq!(reopened.0.content_revision(), store.0.content_revision());
    assert_eq!(observed(&mut reopened.0).split(" past=").next().map(str::to_owned), observed(&mut store.0).split(" past=").next().map(str::to_owned));
}

/// 📏️ The head of a linear history, without its snapshot, is as large at ten thousand edits as at ten.
#[test]
fn the_head_of_a_linear_history_does_not_grow_with_it() {
    use semio_os_store_text_io::text_format::{HistoryHeadPosition, HistoryHeadState};
    let size = |count: usize| {
        let ids = (0..count).map(|index| format!("edit-{index:08}")).collect::<Vec<_>>();
        let (through, except, then) = HistoryHeadState::follow(ids.iter().map(String::as_str), &ids);
        let head = HistoryHeadState { through, revision: [1; 32], position: HistoryHeadPosition { except, then, ..Default::default() }, snapshot: Vec::new() };
        assert_eq!(head.applied(ids.iter().map(String::as_str)), ids);
        assert_eq!(head.applied_count(), count);
        head.encode().len()
    };
    assert_eq!(size(10), size(10_000));
}

/// 📇️ Skipped and reordered edits are the only ids a head names.
#[test]
fn a_head_names_only_the_exceptions_from_log_order() {
    use semio_os_store_text_io::text_format::{HistoryHeadPosition, HistoryHeadState};
    let log = ["a", "b", "c", "d", "e"];
    for applied in [vec![], vec!["a", "c"], vec!["b", "a"], vec!["a", "b", "c", "d", "e"], vec!["a", "d", "c"]] {
        let applied = applied.into_iter().map(str::to_string).collect::<Vec<_>>();
        let (through, except, then) = HistoryHeadState::follow(log.into_iter(), &applied);
        let head = HistoryHeadState { through, revision: [0; 32], position: HistoryHeadPosition { except, then, ..Default::default() }, snapshot: Vec::new() };
        assert_eq!(head.applied(log.into_iter()), applied);
        assert_eq!(head.applied_count(), applied.len());
    }
}

/// ✂️ The records from a held position overlap it by one and continue it; from nothing they are the whole history.
#[semio_framework_async_macros::async_test]
async fn records_from_a_held_position_overlap_it_by_one() {
    use semio_os_store_text_io::text_format::{print_document_spr, print_history_records_from};
    let mut store = demo_store("history-head", Some(0)).await;
    for delta in 1..=5 {
        apply(&mut store, vec![add(delta)]).await;
    }
    let decode = |spr: Vec<u8>| async move { semio_os_spr::decode_history(&spr, &semio_os_spr::DecodeOptions::default()).await.expect("history decodes") };
    let whole = decode(print_document_spr(store.envelope()).await.expect("the history prints")).await;
    assert_eq!(decode(print_history_records_from(store.envelope(), 0, 0).await.expect("all records")).await, whole);
    let tail = decode(print_history_records_from(store.envelope(), 3, 0).await.expect("later records")).await;
    assert_eq!(tail.edits.iter().collect::<Vec<_>>(), whole.edits.iter().skip(2).collect::<Vec<_>>());
}

/// 📊️ Time and bytes of the shared record coder for snapshots of about 100 KB, 1 MB and 10 MB, both ways.
#[test]
fn snapshot_pack_time_by_size() {
    for bytes in [100_000_usize, 1_000_000, 10_000_000] {
        let snapshot = semio_framework_value::DslValue::Array((0..bytes / 100).map(|index| semio_framework_value::DslValue::String(format!("{index:0100}"))).collect());
        let started = std::time::Instant::now();
        let pack = snapshot.encode_pack_with(&Default::default()).expect("the snapshot encodes");
        let encoded = started.elapsed();
        let started = std::time::Instant::now();
        let decoded = <semio_framework_value::DslValue as ArtifactPack>::decode_pack(&pack).expect("the snapshot decodes");
        eprintln!("snapshot of {bytes} string bytes: pack {} bytes, encode {encoded:?}, decode {:?}", pack.len(), started.elapsed());
        assert!(decoded == snapshot);
    }
}
