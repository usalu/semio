//! 🚦️ Public pick scheduling and continuation laws.

use semio_renderer_wgpu_shell_doc_open::*;
use semio_renderer_wgpu_shell_surfaces::OpenedFile;
use serde_json::Value;

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn kept_continuation_matches_portable_cases() {
    fn parse(value: &Value) -> KeptFileContinuation {
        let text = |key| value[key].as_str().unwrap().to_string();
        KeptFileContinuation { request: KeptFileRequest { document_id: text("documentId"), schema: text("schema"), name: text("name"), target: text("target") }, plugin_id: text("plugin"), app_id: text("app"), source_instance: value["sourceInstance"].as_u64().unwrap() as u32, admitted_at_ms: value["admittedAt"].as_u64().unwrap(), source_plugin_id: text("sourcePlugin"), source_app_id: text("sourceApp"), space: value["space"].as_str().map(str::to_string), pins: serde_json::from_value(value["pins"].clone()).unwrap() }
    }
    let cases: Vec<Value> = serde_json::from_str(include_str!("🗂️kept-continuation.json")).unwrap();
    for case in cases { assert_eq!(kept_file_continuation_is_current(&parse(&case["expected"]), &parse(&case["actual"])), case["current"].as_bool().unwrap(), "{}", case["name"]); }
}

#[test]
fn pick_schedule_blocks_stale_callbacks_until_the_begin_barrier() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️pick-schedule.json")).expect("fixture");
    let mut schedule = PickSchedule::default();
    let owner = ("document".to_string(), 1);
    let other = ("other".to_string(), 1);
    assert!(schedule.allocate(&owner, false).is_none());
    let first = schedule.allocate(&owner, true).unwrap();
    assert_eq!(first, fixture["first"].as_str().unwrap());
    assert!(!schedule.accepts(&owner, &first));
    assert!(schedule.admit(&owner, &first));
    let second = schedule.allocate(&owner, true).unwrap();
    assert_eq!(second, fixture["second"].as_str().unwrap());
    assert!(!schedule.accepts(&owner, &first));
    assert!(!schedule.retire(&owner, &first));
    assert!(!schedule.admit(&owner, &first));
    assert!(schedule.admit(&owner, &second));
    assert!(schedule.accepts(&owner, &second));
    assert_eq!(schedule.allocate(&other, true).unwrap(), fixture["other"].as_str().unwrap());
    assert!(schedule.retire(&owner, &second));
    assert!(!schedule.accepts(&owner, &second));
    assert_eq!(schedule.allocate(&owner, true).unwrap(), fixture["third"].as_str().unwrap());
}

#[test]
fn pick_sequence_is_added_without_losing_drop_coordinates() {
    let args = semio_framework::DslValue::object([("x".to_string(), semio_framework::DslValue::float(2.0))]);
    let tagged = pick_sequence_args(Some(args), "12");
    assert_eq!(tagged.get("x").and_then(semio_framework::DslValue::as_f64), Some(2.0));
    assert_eq!(tagged.get(semio_framework::kernel::IMPORT_ARGUMENT_PICK_SEQUENCE).and_then(semio_framework::DslValue::as_str), Some("12"));
}

#[test]
fn superseded_pick_cannot_deliver_or_abort_the_new_transfer() {
    let mut schedule = PickSchedule::default();
    let owner = ("gltf".to_string(), 7);
    let old = schedule.allocate(&owner, true).unwrap();
    assert!(schedule.admit(&owner, &old));
    let args = pick_sequence_args(None, &old);
    let actions = file_open_import_actions("editor", "gltfImportFiles", vec![OpenedFile { name: "old.gltf".into(), contents: "{}".into() }], false, Some(&args));
    let old_callback = actions[0].args.as_ref().unwrap().get(semio_framework::kernel::IMPORT_ARGUMENT_PICK_SEQUENCE).and_then(semio_framework::DslValue::as_str).unwrap();
    let new = schedule.allocate(&owner, true).unwrap();
    assert!(schedule.admit(&owner, &new));
    assert!(!schedule.accepts(&owner, old_callback));
    assert!(!schedule.retire(&owner, &old));
    assert!(schedule.accepts(&owner, &new));
    assert!(schedule.retire(&owner, &new));
}

#[test]
fn terminal_receipts_admit_only_the_matching_current_pick() {
    let mut schedule = PickSchedule::default();
    let owner = ("gltf".to_string(), 9);
    let old = schedule.allocate(&owner, true).unwrap();
    assert!(schedule.track(&owner, 11, 5, &old, PickOperationStage::Begin));
    let new = schedule.allocate(&owner, true).unwrap();
    assert!(schedule.busy(&owner));
    assert!(!schedule.track(&owner, 12, 6, &new, PickOperationStage::Begin));
    assert_eq!(schedule.complete(&owner, 11, 5, true), Some(PickCompletion { sequence: old, stage: PickOperationStage::Begin, active: false }));
    assert!(!schedule.accepts(&owner, &new));
    assert!(schedule.track(&owner, 12, 6, &new, PickOperationStage::Begin));
    assert!(schedule.complete(&owner, 12, 5, true).is_none());
    assert_eq!(schedule.complete(&owner, 12, 6, true), Some(PickCompletion { sequence: new.clone(), stage: PickOperationStage::Begin, active: true }));
    assert!(schedule.accepts(&owner, &new));
    assert!(schedule.complete(&owner, 12, 6, true).is_none());
}

#[test]
fn failed_files_wait_for_scoped_abort_and_missing_receipts_quarantine_the_owner() {
    let mut schedule = PickSchedule::default();
    let owner = ("gltf".to_string(), 9);
    let other = ("gltf".to_string(), 10);
    let pick = schedule.allocate(&owner, true).unwrap();
    assert!(schedule.admit(&owner, &pick));
    assert!(schedule.track(&owner, 14, 3, &pick, PickOperationStage::File));
    assert_eq!(schedule.pending(&owner, &pick), Some((14, 3, PickOperationStage::File)));
    assert!(schedule.complete(&other, 14, 3, true).is_none());
    assert_eq!(schedule.complete(&owner, 14, 3, false), Some(PickCompletion { sequence: pick.clone(), stage: PickOperationStage::File, active: true }));
    assert!(!schedule.accepts(&owner, &pick));
    assert!(schedule.track(&owner, 15, 3, &pick, PickOperationStage::Abort));
    assert!(schedule.complete(&owner, 15, 3, true).is_some());
    assert!(!schedule.current(&owner, &pick));
    let next = schedule.allocate(&owner, true).unwrap();
    assert!(schedule.track(&owner, 16, 3, &next, PickOperationStage::Begin));
    schedule.quarantine(&owner);
    assert!(!schedule.busy(&owner));
    assert!(schedule.complete(&owner, 16, 3, true).is_none());
    assert!(schedule.allocate(&owner, true).is_none());
    assert!(schedule.allocate(&other, true).is_some());
}

#[test]
fn failed_cleanup_quarantines_even_a_pick_waiting_to_begin() {
    for stage in [PickOperationStage::Finish, PickOperationStage::Abort] {
        let mut schedule = PickSchedule::default();
        let owner = ("gltf".to_string(), 9);
        let pick = schedule.allocate(&owner, true).unwrap();
        assert!(schedule.admit(&owner, &pick));
        assert!(schedule.track(&owner, 7, 2, &pick, stage));
        let newer = schedule.allocate(&owner, true).unwrap();
        assert_eq!(schedule.complete(&owner, 7, 2, false), Some(PickCompletion { sequence: pick, stage, active: false }));
        assert!(!schedule.current(&owner, &newer));
        assert!(schedule.allocate(&owner, true).is_none());
    }
}

#[test]
fn retired_owners_release_their_pending_receipts() {
    let mut schedule = PickSchedule::default();
    let retired = ("gltf".to_string(), 9);
    let live = ("gltf".to_string(), 10);
    let retired_pick = schedule.allocate(&retired, true).unwrap();
    let live_pick = schedule.allocate(&live, true).unwrap();
    assert!(schedule.track(&retired, 3, 5, &retired_pick, PickOperationStage::Begin));
    assert!(schedule.track(&live, 3, 5, &live_pick, PickOperationStage::Begin));
    schedule.retain_owners(|owner| owner == &live);
    assert!(!schedule.has_owner(&retired));
    assert!(schedule.complete(&retired, 3, 5, true).is_none());
    assert!(schedule.complete(&live, 3, 5, true).unwrap().active);
    assert!(schedule.accepts(&live, &live_pick));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_pick_witness_tracks_exact_schedule_lifetime() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️native-pick-witness.json")).unwrap();
    let owner = (fixture["owner"].as_str().unwrap().to_owned(), fixture["instance"].as_u64().unwrap() as u32);
    let sibling = (owner.0.clone(), owner.1 + 1);
    let mut schedule = PickSchedule::default();
    let first = schedule.allocate(&owner, true).unwrap();
    assert!(schedule.capture_native_witness(&owner, &first).is_none());
    assert!(schedule.admit(&owner, &first));
    let witness = schedule.capture_native_witness(&owner, &first).unwrap();
    assert!(witness.is_live());
    assert!(schedule.capture_native_witness(&sibling, &first).is_none());
    let second = schedule.allocate(&owner, true).unwrap();
    assert!(!witness.is_live());
    assert!(schedule.admit(&owner, &second));
    let second_witness = schedule.capture_native_witness(&owner, &second).unwrap();
    assert!(!schedule.retire(&owner, &first));
    assert!(second_witness.is_live());
    assert!(schedule.retire(&owner, &second));
    assert!(!second_witness.is_live());
    let third = schedule.allocate(&owner, true).unwrap();
    assert!(schedule.admit(&owner, &third));
    let removed = schedule.capture_native_witness(&owner, &third).unwrap();
    schedule.retain_owners(|_| false);
    assert!(!removed.is_live());
    let fourth = schedule.allocate(&owner, true).unwrap();
    assert!(schedule.admit(&owner, &fourth));
    let refused = schedule.capture_native_witness(&owner, &fourth).unwrap();
    schedule.quarantine(&owner);
    assert!(!refused.is_live());
}
