//! 📥️ A saved map window loads through the mounted Window command in a bounded number of turns.
use super::*;
use protocol::{ColdMutation, Mutation, OpBinary};
use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_plugin::plugin_app_close_prelude::semio_plugin_window_config::{WindowConfigCommandLoad, WindowConfigPackSource};
use semio_plugin::{WindowConfigOwner, WindowConfigOwnerRegistry};

fn block<F: std::future::Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
        std::thread::yield_now();
    }
}

/// 🧹️ Closes the registry, the decoder and the caller through their own original retirement turns.
fn close(mut caller: OriginalJobFixtureCaller, mut decoder: OriginalJobDecodeOwner, mut registry: WindowConfigOwnerRegistry, grant: RetainedCloneGrant) {
    for _ in 0..200_000 {
        if registry.terminal_is_empty() {
            break;
        }
        caller.refreshed_turn_with_decoder(grant, &mut decoder, |cx| cx.with_original_retirement(|cx| registry.close_step_context(cx.retained_grant(), cx).map(|_| ()).map_err(Into::into))).unwrap();
    }
    assert!(registry.terminal_is_empty(), "the window registry closes");
    for _ in 0..64 {
        if decoder.terminal_is_empty() {
            break;
        }
        caller.refreshed_turn(grant, |cx| cx.with_original_retirement(|cx| decoder.close_on_source(cx))).unwrap();
    }
    caller.retire(grant);
}

/// 💾️ The exact pair a window persists after the given changes.
fn saved(window: &str, mutations: &[MapWindowConfigMutation]) -> Vec<u8> {
    let mut history = store::os_spr::history::HistoryLog { doc_id: format!("window-config:{}:{window}", MapWindowConfigOwner::WINDOW_KIND_ID), schema: MapWindowConfigOwner::SCHEMA.into(), ..Default::default() };
    for (index, mutation) in mutations.iter().enumerate() {
        let edit = store::os_spr::history::HistoryEdit {
            id: format!("edit-{index}"),
            actor: Some("saved-author".into()),
            started_at: "2026-10-21T12:00:00Z".into(),
            finished_at: None,
            verb: None,
            line: None,
            ops: vec![protocol::OpPayload { text: None, binary: Some(mutation.encode_op().unwrap()) }].into(),
            inverse: Default::default(),
            meta: Some(vec![store::os_spr::history::HistoryOpMeta { op_id: Some(format!("op-{index}")), author_id: Some("saved-author".into()), hlt: Some((1, index as i64 + 1, 0)), base_version: index as u64, ..Default::default() }].into()),
            lane: None,
        };
        history.edits.try_push(edit).unwrap();
    }
    let pack = <MapWindowConfig as pack::snapshot::ArtifactPack>::encode_pack_with(&MapWindowConfig::default(), &Default::default()).unwrap();
    let spr = block(store::os_spr::history::encode_history(&history, &Default::default())).unwrap();
    block(store::os_store::serialization::encode_document_pack_bytes(&pack, &spr))
}

#[test]
fn a_saved_map_window_loads_in_bounded_turns() {
    std::thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(load_saved_window).unwrap().join().unwrap();
}

fn load_saved_window() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📥️reload/🔣️.json")).unwrap();
    let window = law["window"].as_str().unwrap();
    let mutations: Vec<MapWindowConfigMutation> = law["mutations"].as_array().unwrap().iter().map(|row| semio_framework_pack_json::from_json_str(&row.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()).collect();
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 2 << 20, maximum_depth: 128 };
    for count in 0..=mutations.len() {
        let stock = RetainedCloneGrant { maximum_items: 1 << 30, maximum_copy_bytes: 1 << 29, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 4096 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(9001), Generation(1), stock, default_now_us, u64::MAX, 1 << 28);
        caller.retain_dispatch().unwrap();
        let mut decoder = caller.admitted_decoder();
        let mut registry = WindowConfigOwnerRegistry::new(protocol::ActorId("reader".into()));
        register(&mut registry).unwrap();
        let mut entry = protocol::WindowConfigPackEntry { window_id: window.into(), window_kind_id: MapWindowConfigOwner::WINDOW_KIND_ID.into(), envelope_pack: saved(window, &mutations[..count]) };
        let mut command = WindowConfigCommandLoad::default();
        let turns = law["maximumTurns"].as_u64().unwrap();
        let done = (0..turns).find(|_| caller.refreshed_turn_with_decoder(grant, &mut decoder, |cx| command.advance(&mut registry, &mut entry, cx)).unwrap_or_else(|failure| panic!("{count} changes: {failure:?}")));
        assert!(done.is_some(), "{count} saved changes: the load asked for more than {turns} turns");
        let expected = mutations[..count].iter().fold(MapWindowConfig::default(), |state, mutation| protocol::apply_diff_cold(mutation.diff(&state).diff(), &state).unwrap());
        let loaded = registry.borrow(MapWindowConfigOwner::WINDOW_KIND_ID, window).expect("loaded window");
        assert_eq!(*loaded.get::<MapWindowConfigOwner>().expect("map state"), expected);
        drop(loaded);
        close(caller, decoder, registry, grant);
    }
}

#[test]
fn a_saved_map_window_that_cannot_load_is_refused() {
    std::thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(load_damaged_window).unwrap().join().unwrap();
}

fn load_damaged_window() {
    let window = "map-main";
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 2 << 20, maximum_depth: 128 };
    let stock = RetainedCloneGrant { maximum_items: 1 << 30, maximum_copy_bytes: 1 << 29, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(9002), Generation(1), stock, default_now_us, u64::MAX, 1 << 28);
    caller.retain_dispatch().unwrap();
    let mut decoder = caller.admitted_decoder();
    let mut registry = WindowConfigOwnerRegistry::new(protocol::ActorId("reader".into()));
    register(&mut registry).unwrap();
    let mut envelope_pack = saved(window, &[]);
    envelope_pack[2] ^= 0xff;
    let mut entry = protocol::WindowConfigPackEntry { window_id: window.into(), window_kind_id: MapWindowConfigOwner::WINDOW_KIND_ID.into(), envelope_pack };
    let mut command = WindowConfigCommandLoad::default();
    let ended = (0..20_000).find_map(|_| match caller.refreshed_turn_with_decoder(grant, &mut decoder, |cx| command.advance(&mut registry, &mut entry, cx)) {
        Ok(false) => None,
        outcome => Some(outcome.is_err()),
    });
    assert_eq!(ended, Some(true), "a damaged window pack ends in a refusal");
    assert!(command.terminal_is_empty());
    close(caller, decoder, registry, grant);
}
