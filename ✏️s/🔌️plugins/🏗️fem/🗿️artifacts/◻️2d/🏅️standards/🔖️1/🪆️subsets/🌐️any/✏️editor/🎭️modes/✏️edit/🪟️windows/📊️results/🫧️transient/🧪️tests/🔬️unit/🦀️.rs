use super::*;
use semio_s_fem_app_surface::FemLoopMode;
use semio_s_fem_app_surface::FemPlaybackSettings;
use semio_s_fem_app_surface::FemWaveform;
use semio_s_fem_app_surface::ANIMATION_TICK_SECONDS;
use protocol::{ColdMutation, Mutation};
use protocol::MutationDiff;
use protocol::OpBinary;
use protocol::OpText;

use protocol::ColdMutationDiff;
use std::collections::BTreeMap;
use store::snapshot::ArtifactDsl;
use store::snapshot::ArtifactPack;

fn settings(loop_mode: FemLoopMode) -> FemPlaybackSettings {
    FemPlaybackSettings { speed: 0.5, loop_mode, waveform: FemWaveform::Ramp }
}

/// ▶️ A clock that just started travelling forward from phase 0.
const STARTED: FemPlaybackClock = FemPlaybackClock { phase: 0.0, playing: true, reverse: false };

//#region ⏱️ClockLaws
/// 🧾️ LAW: `Loop` wraps the phase modulo one and never ends the run.
#[test]
fn loop_clock_wraps_and_keeps_running() {
    let settings = settings(FemLoopMode::Loop);
    let mut clock = STARTED;
    for frame in 1..=100 {
        let (next, running) = clock.advanced(&settings, ANIMATION_TICK_SECONDS);
        assert!(running, "frame {frame}");
        assert!((0.0..1.0).contains(&next.phase), "frame {frame}: {}", next.phase);
        clock = next;
    }
    let expected = (100.0 * ANIMATION_TICK_SECONDS * 0.5).rem_euclid(1.0);
    assert!((clock.phase - expected).abs() < 1e-9, "{} vs {expected}", clock.phase);
}

/// 🧾️ LAW: `Once` parks exactly at 1 and ends the run on the frame that reaches it.
#[test]
fn once_clock_parks_at_one_and_ends_the_run() {
    let settings = FemPlaybackSettings { speed: 4.0, ..settings(FemLoopMode::Once) };
    let mut clock = STARTED;
    let mut frames = 0;
    loop {
        let (next, running) = clock.advanced(&settings, ANIMATION_TICK_SECONDS);
        clock = next;
        frames += 1;
        if !running {
            break;
        }
        assert!(frames < 100, "a 4 Hz ramp reaches its end within a second");
    }
    assert_eq!((clock.phase, clock.playing), (1.0, false));
    assert_eq!(frames, (1.0 / (4.0 * ANIMATION_TICK_SECONDS)).ceil() as usize);
}

/// 🧾️ LAW: `PingPong` reflects off both ends, flipping the direction and never leaving `0..=1`.
#[test]
fn ping_pong_clock_reflects_off_both_ends() {
    let settings = FemPlaybackSettings { speed: 4.0, ..settings(FemLoopMode::PingPong) };
    let mut clock = STARTED;
    let mut flips = 0;
    for _ in 0..60 {
        let (next, running) = clock.advanced(&settings, ANIMATION_TICK_SECONDS);
        assert!(running);
        assert!((0.0..=1.0).contains(&next.phase));
        flips += usize::from(next.reverse != clock.reverse);
        clock = next;
    }
    assert!(flips >= 3, "two seconds at 4 Hz bounce at least three times: {flips}");
}

/// 🧾️ LAW: every loop mode travels in the clock's direction.
#[test]
fn clock_direction_matches_neutral_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️direction.json")).unwrap();
    for row in fixture.as_array().unwrap() {
        let loop_mode = FemLoopMode::try_from(row["mode"].as_str().unwrap()).unwrap();
        let clock = FemPlaybackClock { phase: row["phase"].as_f64().unwrap(), playing: true, reverse: row["reverse"].as_bool().unwrap() };
        let (next, running) = clock.advanced(&FemPlaybackSettings { speed: 1.0, ..settings(loop_mode) }, row["seconds"].as_f64().unwrap());
        assert!((next.phase - row["after"].as_f64().unwrap()).abs() < 1e-9, "{row}: {}", next.phase);
        assert_eq!((running, next.reverse), (row["running"].as_bool().unwrap(), row["direction"].as_bool().unwrap()), "{row}");
    }
}

/// 🧾️ LAW: a drawn frame carries the durable settings unchanged and hands back exactly its clock.
#[test]
fn a_drawn_frame_round_trips_through_its_clock() {
    let settings = FemPlaybackSettings { speed: 1.25, waveform: FemWaveform::Sine, ..settings(FemLoopMode::PingPong) };
    let clock = FemPlaybackClock { phase: 0.375, playing: true, reverse: true };
    let drawn = clock.drawn_with(settings);
    assert_eq!(drawn.settings(), settings);
    assert_eq!(FemPlaybackClock::of(&drawn), clock);
}
//#endregion ⏱️ClockLaws

//#region 🫧️PartitionLaws
#[test]
fn clock_publication_and_retirement_obey_tiny_grants() {
    use semio_plugin::WindowTransientOwner;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧫️codec/🔣️.json")).unwrap();
    let owners = Fem2dResultsWindowTransientOwner::build_owners();
    for row in fixture["cases"].as_array().unwrap() {
        let before: FemResultsWindowTransient = serde_json::from_value(row["before"].clone()).unwrap();
        let after: FemResultsWindowTransient = serde_json::from_value(row["after"].clone()).unwrap();
        let mut store = store::TransientStore::<_, FemResultsWindowTransientMutation>::new(before);
        let mut allow = |_| true;
        let mut receiving = semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(65536, &mut allow);
        let mut publication = store.begin_publish_one_leased(semio_framework_job::OperationId(1), 0, SetPlaybackClock { clock: after.clock }.into(), owners.preparation.as_ref(), owners.state_retirement.clone()).unwrap();
        let zero = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 0, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        assert!(matches!(store.advance_publish_one(&mut publication, zero, &mut receiving).unwrap(), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Blocked));
        let grant = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        for _ in 0..8 {
            if matches!(store.advance_publish_one(&mut publication, grant, &mut receiving).unwrap(), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_, _)) {
                break;
            }
        }
        assert_eq!(serde_json::to_value(store.current_root().as_ref()).unwrap(), row["after"]);
        assert!(publication.acknowledge());
        for _ in 0..4096 {
            if publication.terminal_is_empty() { break; }
            let demand = publication.retirement_demands(4096).expect("quoted clock publication close");
            let close = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
            semio_framework_value_clone_source_testing::drive::warm();
            let turn = semio_framework_value_clone_source_testing::drive::drive(close.retained_grant(), 1 << 20, |effect| publication.close_step(4096, effect));
            match turn.result.expect("an unaliased clock publication must close") {
                semio_framework_value::retained_clone::RetainedCloneStep::Complete(progress) => { assert!(progress.fits(close.retained_grant())); break; }
                semio_framework_value::retained_clone::RetainedCloneStep::Progress(progress) => assert!(progress.fits(close.retained_grant()) && progress.copied_items <= 1),
            }
        }
        assert!(publication.terminal_is_empty());
    }
}

#[test]
fn clock_partition_matches_language_neutral_json_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧫️clock/🔣️.json")).expect("fixture");
    let mut typed = BTreeMap::<String, FemResultsWindowTransient>::new();
    let mut oracle = serde_json::Map::new();
    for step in fixture["steps"].as_array().expect("steps") {
        let window_id = step["windowId"].as_str().expect("window id").to_string();
        let clock = serde_json::from_value::<Option<FemPlaybackClock>>(step["clock"].clone()).expect("clock");
        let mutation = FemResultsWindowTransientMutation::from(SetPlaybackClock { clock });
        let state = typed.entry(window_id.clone()).or_default();
        let (next, _) = store::os_store::replay::apply_outcome(state, ::semio_os_kernel::ColdMutation::diff(&mutation, state));
        *state = next;
        oracle.insert(window_id, step["clock"].clone());
        semio_os_store_test_support::assert_op_text_binary_equivalence(&mutation);
    }
    let typed = typed.into_iter().map(|(window_id, state)| (window_id, serde_json::to_value(state.clock).expect("typed clock"))).collect::<serde_json::Map<_, _>>();
    assert_eq!(serde_json::Value::Object(typed), fixture["expected"]);
    assert_eq!(serde_json::Value::Object(oracle), fixture["expected"]);
}

#[test]
fn clock_codecs_and_inverse_match_neutral_vectors() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧫️codec/🔣️.json")).unwrap();
    for row in oracle["cases"].as_array().unwrap() {
        let before: FemResultsWindowTransient = semio_framework_pack_json::from_json_str(&row["before"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let expected: FemResultsWindowTransient = semio_framework_pack_json::from_json_str(&row["after"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let operation: FemResultsWindowTransientMutation = SetPlaybackClock { clock: expected.clock }.into();
        let outcome = operation.diff(&before);
        assert!(outcome.messages().is_empty());
        let applied = protocol::apply_diff_cold(outcome.diff(), &before).unwrap();
        assert_eq!(applied, expected);
        let encoded: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&applied)).unwrap();
        assert_eq!(encoded, row["after"]);
        assert_eq!(FemResultsWindowTransient::parse_dsl(&applied.print_dsl()).unwrap(), applied);
        let packed = applied.encode_pack_with(&Default::default()).unwrap();
        assert_eq!(FemResultsWindowTransient::decode_pack_with(&packed, &Default::default()).unwrap(), applied);
        let operation_wire = semio_framework_pack_json::to_json_string(&operation);
        let independent: serde_json::Value = serde_json::from_str(&operation_wire).unwrap();
        assert_eq!(semio_framework_pack_json::from_json_str::<FemResultsWindowTransientMutation>(&serde_json::to_string(&independent).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap(), operation);
        assert_eq!(FemResultsWindowTransientMutation::parse_op(&operation.print_op()).unwrap(), operation);
        assert_eq!(FemResultsWindowTransientMutation::decode_op(&operation.encode_op().unwrap()).unwrap(), operation);
        let mut restored = applied;
        for inverse in operation.inverse(&before).expect("valid retained mutation inverse fixture") {
            restored = protocol::apply_diff_cold(inverse.diff(&restored).diff(), &restored).unwrap();
        }
        assert_eq!(restored, before);
    }
}
//#endregion 🫧️PartitionLaws
