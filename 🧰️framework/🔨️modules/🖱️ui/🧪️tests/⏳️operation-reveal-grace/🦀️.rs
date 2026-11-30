//! ⏳️ LAW: a progress group the host names stays out of the retained arena until it has been present for the user's reveal delay, the engine asks to be woken exactly at that deadline instead of polling, and a preference change takes effect on the groups still waiting. The timeline is the shell-neutral fixture `🖱️ui/🧪️tests/🧫️fixtures/⏳️operation-reveal-grace/🔣️.json`, which the React interpreter law reads too.

use semio_ui_retained_tree::reconcile::*;
use semio_ui_retained_tree::tree::{NodeKey, UiDocumentTree, UiTree};
use semio_ui_wgpu_engine::Ui;
use ui_contract::{SurfaceId, UiDocumentLeaseHeader, UiNodeId, UiNodeRecord, UiRevision};
use semio_framework_test_fixtures::fixture_text;

const WINDOW: &str = "reveal-window";

fn law() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/⏳️operation-reveal-grace/🔣️.json")).expect("operation reveal delay fixture")
}

fn graced(key: &str) -> bool {
    let law = law();
    law["keys"].as_array().expect("fixture keys").iter().any(|row| row["graced"].as_bool() == Some(true) && row["key"].as_str() == Some(key))
}

fn record(id: u64, key: &str, children: &[u64]) -> UiNodeRecord {
    serde_json::from_value(serde_json::json!({
        "id": id,
        "key": key,
        "component": { "type": "container", "role": "plain" },
        "layout": { "kind": "stack", "axis": "vertical", "gap": "md", "padding": { "all": "none" }, "align": "stretch", "justify": "start", "grow": true, "wrap": false },
        "style": {},
        "activity": "idle",
        "accessibility": {},
        "children": children
    }))
    .expect("record deserializes against the contract")
}

fn document(generation: u64, group: &str, present: bool) -> UiDocumentTree {
    let mut records = vec![record(0, "reveal.body", &[1]), record(1, "framework.operations", if present { &[2] } else { &[] })];
    if present {
        records.push(record(2, group, &[3]));
        records.push(record(3, &format!("{group}.status"), &[]));
    }
    let header = UiDocumentLeaseHeader { generation, surface: SurfaceId::try_from(WINDOW).expect("surface id"), revision: UiRevision(generation), root: UiNodeId(0), layout_epoch: 1, node_count: records.len() };
    let mut document = UiDocumentTree::new(header).expect("header admits");
    for record in records {
        document.try_upsert_record(record).expect("record admits");
    }
    document
}

fn clock() -> Option<u64> {
    Some(0)
}

fn reconcile(ui: &mut Ui, generation: u64) {
    let operation = semio_framework_job::allocate_operation_id();
    let cancel = semio_framework_job::CancelToken::root_now();
    let mut sequence = 0;
    for _ in 0..4096 {
        let mut retained = semio_framework_job::RetainedCloneProgress::default();
        let mut cx = semio_framework_job::StepContext::new(operation, semio_framework_job::Generation(generation), semio_framework_job::StepBudget::new(4096, u64::MAX, ui_contract::UI_WORKER_RETIREMENT_POLICY), cancel.clone(), clock, &mut sequence, &mut retained);
        match ui.step_document_reconcile(WINDOW, "reveal", &mut cx) {
            UiDocumentReconcileStep::Pending => {}
            UiDocumentReconcileStep::Complete => return,
            UiDocumentReconcileStep::Fault(fault) => panic!("document reconcile faulted: {fault:?}"),
        }
    }
    panic!("document reconcile did not terminate inside its opportunity ceiling");
}

fn painted(ui: &Ui, key: &str) -> bool {
    let tree = ui.tree(WINDOW).expect("window tree");
    let Some(root) = tree.root else { return false };
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        if tree.node(id).is_some_and(|node| matches!(&node.key, NodeKey::Explicit(explicit) if explicit == key)) {
            return true;
        }
        stack.extend(tree.children(id));
    }
    false
}

fn wake(ui: &Ui) -> Option<f64> {
    ui.window_next_clock_deadline(WINDOW).and_then(|(_, deadline)| deadline)
}

fn seconds(milliseconds: u64) -> f64 {
    milliseconds as f64 / 1_000.0
}

#[test]
fn the_shared_timeline_paints_a_group_exactly_when_the_user_delay_allows_it() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let law = law();
    let group = law["groupKey"].as_str().expect("group key").to_owned();
    for case in law["cases"].as_array().expect("cases") {
        let id = case["id"].as_str().expect("case id");
        let mut ui = Ui::new(semio_ui_locale::Locale::En);
        ui.set_operation_reveal_grace(case["delay"].as_u64().expect("delay") as u32, graced);
        let mut generation = 0;
        let mut was_present = None;
        for step in case["steps"].as_array().expect("steps") {
            let at = step["at"].as_u64().expect("at");
            let present = step["present"].as_bool().expect("present");
            if let Some(delay) = step["delay"].as_u64() {
                ui.set_operation_reveal_grace(delay as u32, graced);
            }
            if was_present != Some(present) {
                generation += 1;
                assert!(ui.publish_document(WINDOW, document(generation, &group, present)), "{id}: the document publishes");
                was_present = Some(present);
            }
            reconcile(&mut ui, generation);
            let step_clock = ui.advance_window_clock(WINDOW, seconds(at)).expect("the window has a clock");
            reconcile(&mut ui, generation);
            let label = format!("{id} @ {at} ms");
            assert_eq!(painted(&ui, &group), step["visible"].as_bool().expect("visible"), "{label}: group painted");
            let expected_wake = step["wakeAt"].as_u64().map(seconds);
            assert_eq!(wake(&ui), expected_wake, "{label}: the host is woken at the deadline, never polled");
            assert_eq!(step_clock.next_deadline, expected_wake, "{label}: the clock step reports the same wake");
        }
        while !ui.close_document_step(WINDOW) {}
    }
}

#[test]
fn a_group_waiting_for_its_first_clock_step_asks_to_be_stamped_at_once() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let law = law();
    let group = law["groupKey"].as_str().expect("group key").to_owned();
    let mut ui = Ui::new(semio_ui_locale::Locale::En);
    ui.set_operation_reveal_grace(400, graced);
    assert!(ui.publish_document(WINDOW, document(1, &group, true)));
    reconcile(&mut ui, 1);
    assert!(!painted(&ui, &group), "the group is held back");
    assert_eq!(wake(&ui), Some(0.0), "an unstamped group owes the clock one step now, so its deadline can be armed");
    ui.advance_window_clock(WINDOW, 12.0).expect("clock");
    assert_eq!(wake(&ui), Some(12.4), "the deadline is the stamp plus the delay");
}

#[test]
fn a_host_without_a_reveal_grace_paints_every_group_at_once() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let law = law();
    let group = law["groupKey"].as_str().expect("group key").to_owned();
    let mut ui = Ui::new(semio_ui_locale::Locale::En);
    assert!(ui.publish_document(WINDOW, document(1, &group, true)));
    reconcile(&mut ui, 1);
    assert!(painted(&ui, &group));
    assert_eq!(wake(&ui), None);
}

#[test]
fn the_tree_level_reconcile_skips_a_held_record_with_its_subtree_and_keeps_the_rest() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let law = law();
    let group = law["groupKey"].as_str().expect("group key").to_owned();
    let mut tree = UiTree::new();
    tree.publish_document(document(1, &group, true));
    let mut cursor = UiDocumentReconcileCursor::default();
    cursor.reveal.configure(400, graced);
    cursor.rearm(1);
    for _ in 0..4096 {
        if !matches!(tree.step_document_reconcile(&mut cursor, WINDOW, "reveal"), UiDocumentReconcileStep::Pending) {
            break;
        }
    }
    assert!(tree.document_node(UiNodeId(1)).is_some(), "the operations container mounts");
    assert!(tree.document_node(UiNodeId(2)).is_none() && tree.document_node(UiNodeId(3)).is_none(), "the held group and its children never mount");
    assert!(!cursor.reveal.advance(0.0), "nothing is owed before the deadline");
    assert_eq!(cursor.reveal.next_deadline(), Some(0.4), "the held group names its release instant");
    while !tree.close_document_binding_step(&mut |_, _, _| true) {}
    if let Some(mut document) = tree.take_document() {
        while !document.close_step() {}
    }
}

#[test]
fn the_reveal_grace_names_only_operation_progress_groups_by_the_shared_key_rows() {
    for row in law()["keys"].as_array().expect("keys") {
        let key = row["key"].as_str().expect("key");
        assert_eq!(graced(key), row["graced"].as_bool().expect("graced"), "{}: {key}", row["id"]);
    }
}
