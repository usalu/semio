//! 🧩️ LAW: an extension's records join its parent's as ONE subtree under the extension node — ids shifted past the parent's, the child root its only child, every ceiling and every refusal leaving the parent untouched — and extensions nest to a bounded depth. Pure over records: no program, no JS guest.

use super::*;
use std::future::Future;
use std::task::{Context, Poll, Waker};
use ui_contract::{UiNodeId, UiNodeRecord};

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}

fn record(value: serde_json::Value) -> UiNodeRecord {
    let mut base = serde_json::json!({ "layout": { "kind": "leaf", "width": "fill", "height": "hug" }, "style": {}, "activity": "idle", "accessibility": {} });
    base.as_object_mut().unwrap().extend(value.as_object().unwrap().clone());
    serde_json::from_value(base).expect("record deserializes against the contract")
}

fn extension(id: u64, name: &str) -> UiNodeRecord {
    record(serde_json::json!({ "id": id, "key": format!("ext{id}"), "component": { "type": "extension", "extension": name, "props": { "id": "w" } } }))
}

fn text(id: u64, value: &str) -> UiNodeRecord {
    record(serde_json::json!({ "id": id, "key": format!("t{id}"), "component": { "type": "text", "value": value } }))
}

fn stack(id: u64, children: &[u64]) -> UiNodeRecord {
    record(serde_json::json!({ "id": id, "key": format!("s{id}"), "component": { "type": "container", "role": "plain" }, "children": children }))
}

fn parent() -> Vec<UiNodeRecord> {
    vec![stack(7, &[9]), extension(9, "law.outer@1")]
}

fn copy(nodes: &[UiNodeRecord]) -> Vec<UiNodeRecord> {
    nodes.iter().map(|node| node.credited_clone().expect("a small record credits")).collect()
}

fn child_ids(record: &UiNodeRecord) -> Vec<u64> {
    record.children.iter().map(|id| id.0).collect()
}

#[test]
fn a_child_document_joins_as_the_one_subtree_of_its_extension_node_with_shifted_ids() {
    let _arena = ui_contract::testkit::UiArenaFixture::new();
    let mut nodes = parent();
    assert_eq!(extension_hosts(&nodes, 0), vec![(1, "law.outer@1".to_string(), r#"{"id":"w"}"#.to_string())]);
    assert!(splice_extension_records(&mut nodes, 1, vec![stack(1, &[2, 3]), text(2, "a"), text(3, "b")], 1));
    assert_eq!(nodes.len(), 5);
    assert_eq!(child_ids(&nodes[1]), [11], "the child root, shifted past the parent's greatest id (9) by 10");
    assert_eq!(nodes[2..].iter().map(|node| node.id.0).collect::<Vec<_>>(), [11, 12, 13]);
    assert_eq!(child_ids(&nodes[2]), [12, 13], "children shift with their parent");
    assert!(extension_hosts(&nodes, 0).is_empty(), "a hosted extension is no longer a childless host");
}

#[test]
fn a_refused_splice_leaves_the_parent_untouched() {
    let _arena = ui_contract::testkit::UiArenaFixture::new();
    let mut nodes = parent();
    let before = copy(&nodes);
    assert!(!splice_extension_records(&mut nodes, 0, vec![text(1, "a")], 1), "a container is no extension");
    assert!(!splice_extension_records(&mut nodes, 1, Vec::new(), 1), "an empty document hosts nothing");
    assert!(!splice_extension_records(&mut nodes, 1, vec![text(1, "a")], 2), "the root must be among the records");
    let oversized: Vec<UiNodeRecord> = (1..=ui_contract::UI_DOCUMENT_NODES as u64).map(|id| text(id, "x")).collect();
    assert!(!splice_extension_records(&mut nodes, 1, oversized, 1), "the document ceiling holds");
    assert_eq!(nodes, before);
    assert!(splice_extension_records(&mut nodes, 1, vec![text(1, "a")], 1));
    assert!(!splice_extension_records(&mut nodes, 1, vec![text(1, "b")], 1), "an extension takes one subtree");
}

#[test]
fn extensions_inside_extensions_splice_to_a_bounded_depth() {
    let _arena = ui_contract::testkit::UiArenaFixture::new();
    let mut nodes = parent();
    block_on(splice_extension_documents(&mut nodes, |extension, _| async move {
        match extension.as_str() {
            "law.outer@1" => Some((vec![stack(1, &[2]), extension_node(2, "law.inner@1")], 1)),
            "law.inner@1" => Some((vec![text(1, "deep")], 1)),
            _ => None,
        }
    }));
    assert_eq!(nodes.len(), 5, "outer subtree, then the extension inside it");
    assert!(nodes.iter().any(|node| matches!(&node.component, ui_contract::Component::Text(_))), "the inner extension rendered its text");
    assert!(extension_hosts(&nodes, 0).is_empty());

    let mut looping = vec![extension(0, "law.self@1")];
    block_on(splice_extension_documents(&mut looping, |_, _| async { Some((vec![extension_node(1, "law.self@1")], 1)) }));
    assert_eq!(looping.len(), 1 + EXTENSION_SPLICE_DEPTH, "a self-hosting extension stops at the depth bound");
    assert_eq!(extension_hosts(&looping, 0).len(), 1, "the deepest one stays a childless node");
}

fn extension_node(id: u64, name: &str) -> UiNodeRecord {
    extension(id, name)
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn activation_settlement_matches_portable_cases() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️activation-settlement.json")).unwrap();
    for row in rows {
        let token = std::sync::Arc::new(());
        let other = std::sync::Arc::new(());
        let current = match row["current"].as_str().unwrap() { "same" => Some(&token), "other" => Some(&other), _ => None };
        let previous = row["previous"].as_u64().map(|value| value as u32);
        let instance = row["instance"].as_u64().map(|value| value as u32);
        let enabled = row["enabled"].as_bool().unwrap();
        assert_eq!(can_settle_activation(current.map(|current| (current, instance, enabled)), &token, previous), row["admit"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn overtaken_activation_hands_original_generation_to_retirement() {
    let retired = std::cell::RefCell::new(Vec::new());
    assert!(!finish_activation(false, "old-generation", 17, |entry, instance| retired.borrow_mut().push((entry, instance))));
    assert_eq!(*retired.borrow(), [("old-generation", 17)]);
    assert!(finish_activation(true, "current-generation", 18, |entry, instance| retired.borrow_mut().push((entry, instance))));
    assert_eq!(*retired.borrow(), [("old-generation", 17)]);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn actual_registry_rejects_an_earlier_registration_of_the_same_entry() {
    let manifest: PluginManifest = serde_json::from_value(serde_json::json!({"pluginId":"fixture", "version":"1.0.0", "label":{"native":{"en":"Fixture","de":"Beispiel"},"reuse":{"en":"Fixture","de":"Beispiel"}}, "apps":[], "examples":[]})).unwrap();
    let entry = ProgramBridgeEntry::from_wasm("fixture".into(), None, None, std::path::PathBuf::from("fixture.wasm"), manifest).unwrap();
    register_extension_program("fixture", entry.clone(), None);
    let first = extension_program("fixture").unwrap();
    register_extension_program("fixture", entry.clone(), None);
    let current = extension_program("fixture").unwrap();
    assert!(!can_settle_activation(Some((&current.token, current.instance, current.enabled)), &first.token, first.instance));
    assert!(!extension_result_is_current("fixture", &first.token, None));
    assert!(extension_result_is_current("fixture", &current.token, None));
    assert!(remember_extension_instance("fixture", &current.token, None, &entry, 42));
    assert_eq!(extension_program("fixture").unwrap().instance, Some(42));
    assert!(!extension_result_is_current("fixture", &current.token, None));
    assert!(extension_result_is_current("fixture", &current.token, Some(42)));
    set_extension_program_enabled("fixture", false);
    assert!(!extension_result_is_current("fixture", &current.token, Some(42)));
    set_extension_program_enabled("fixture", true);
    assert!(!extension_result_is_current("fixture", &current.token, Some(42)));
    let restored = extension_program("fixture").unwrap();
    assert!(extension_result_is_current("fixture", &restored.token, Some(42)));
    unregister_extension_program("fixture");
    assert!(!extension_result_is_current("fixture", &restored.token, Some(42)));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_registration_and_replacement_are_visible_across_threads() {
    let manifest: PluginManifest = serde_json::from_value(serde_json::json!({"pluginId":"cross-thread-fixture", "version":"1.0.0", "label":{"native":{"en":"Fixture","de":"Beispiel"},"reuse":{"en":"Fixture","de":"Beispiel"}}, "apps":[], "examples":[]})).unwrap();
    let entry = ProgramBridgeEntry::from_wasm("cross-thread-fixture".into(), None, None, std::path::PathBuf::from("fixture.wasm"), manifest).unwrap();
    register_extension_program("cross-thread-fixture", entry.clone(), None);
    let first = extension_program("cross-thread-fixture").unwrap();
    let witness = ExtensionResultWitness { id: "cross-thread-fixture".into(), token: first.token.clone(), instance: None };
    assert!(with_extension_programs(|programs| extension_results_match(programs, std::slice::from_ref(&witness))));
    let worker = std::thread::spawn(move || {
        assert!(extension_result_is_current("cross-thread-fixture", &first.token, None));
        register_extension_program("cross-thread-fixture", entry, None);
        assert!(!extension_result_is_current("cross-thread-fixture", &first.token, None));
    });
    worker.join().unwrap();
    assert!(!with_extension_programs(|programs| extension_results_match(programs, std::slice::from_ref(&witness))));
    assert!(extension_program("cross-thread-fixture").is_some());
    unregister_extension_program("cross-thread-fixture");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_production_mutation_surface_matches_portable_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️mutation-surface.json")).unwrap();
    let source = include_str!("../../🎯️targets/🧊️wgpu/🧩️extension-splice/🦀️.rs");
    assert_eq!(fixture["allow"]["nativeProduction"], false);
    for name in fixture["unguarded"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()) {
        assert!(source.contains(&format!("#[cfg(any(target_arch = \"wasm32\", test))]\npub fn {name}(")), "{name}");
    }
    for name in fixture["nativeGuarded"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()) {
        assert!(source.contains(&format!("#[cfg(not(target_arch = \"wasm32\"))]\npub fn {name}(")), "{name}");
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_batch_refuses_same_handle_with_new_registration_tenure() {
    let manifest: PluginManifest = serde_json::from_value(serde_json::json!({"pluginId":"tenure-owner", "version":"1.0.0", "label":{"native":{"en":"Fixture","de":"Beispiel"},"reuse":{"en":"Fixture","de":"Beispiel"}}, "apps":[], "examples":[]})).unwrap();
    let entry = ProgramBridgeEntry::from_wasm("tenure-owner".into(), None, None, std::path::PathBuf::from("fixture.wasm"), manifest).unwrap();
    register_extension_program("tenure-owner", entry.clone(), None);
    let old = native_extension_registration("tenure-owner").unwrap();
    register_extension_program("tenure-owner", entry.clone(), None);
    let current = native_extension_registration("tenure-owner").unwrap();
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️native-registration-tenure.json")).unwrap();
    assert_eq!(old.same_tenure(&old), cases[0]["commit"].as_bool().unwrap());
    assert_eq!(old.same_tenure(&current), cases[1]["commit"].as_bool().unwrap());
    assert!(old.matches_entry(&entry) && current.matches_entry(&entry));
    assert_eq!(native_extension_registration_is_current("tenure-owner", &entry, &old), cases[1]["noOpAllowed"].as_bool().unwrap());
    assert_eq!(native_extension_registration_is_current("tenure-owner", &entry, &current), cases[0]["noOpAllowed"].as_bool().unwrap());
    let other_manifest: PluginManifest = serde_json::from_value(serde_json::json!({"pluginId":"tenure-other", "version":"1.0.0", "label":{"native":{"en":"Fixture","de":"Beispiel"},"reuse":{"en":"Fixture","de":"Beispiel"}}, "apps":[], "examples":[]})).unwrap();
    let other = ProgramBridgeEntry::from_wasm("tenure-other".into(), None, None, std::path::PathBuf::from("fixture.wasm"), other_manifest).unwrap();
    assert_eq!(native_extension_registration_is_current("tenure-owner", &other, &current), cases[2]["noOpAllowed"].as_bool().unwrap());
    assert!(register_extension_program_batch([("tenure-other".into(), other, None, None, Vec::new(), true, None)], &[("tenure-owner".into(), old.clone())]).is_err());
    assert!(native_extension_registration("tenure-other").is_none());
    assert!(set_native_extension_program_enabled("tenure-owner", &old, false).is_err());
    assert!(retire_native_extension_registration("tenure-owner", &old).is_err());
    assert!(native_extension_registration("tenure-owner").unwrap().same_tenure(&current));
    let disabled = set_native_extension_program_enabled("tenure-owner", &current, false).unwrap();
    assert!(!disabled.same_tenure(&current));
    assert!(retire_native_extension_registration("tenure-owner", &current).is_err());
    retire_native_extension_registration("tenure-owner", &disabled).unwrap();
    assert_eq!(native_extension_registration_is_current("tenure-owner", &entry, &disabled), cases[3]["noOpAllowed"].as_bool().unwrap());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_batch_conflict_never_publishes_any_member() {
    let make = |id: &str| {
        let manifest: PluginManifest = serde_json::from_value(serde_json::json!({"pluginId":id, "version":"1.0.0", "label":{"native":{"en":"Fixture","de":"Beispiel"},"reuse":{"en":"Fixture","de":"Beispiel"}}, "apps":[], "examples":[]})).unwrap();
        ProgramBridgeEntry::from_wasm(id.into(), None, None, std::path::PathBuf::from("fixture.wasm"), manifest).unwrap()
    };
    let foreign = make("batch-conflict");
    register_extension_program("batch-conflict", foreign.clone(), None);
    let foreign_tenure = native_extension_registration("batch-conflict").unwrap();
    let result = register_extension_program_batch([
        ("batch-new".into(), make("batch-new"), None, None, Vec::new(), true, None),
        ("batch-conflict".into(), make("batch-conflict"), None, None, Vec::new(), true, None),
    ], &[]);
    assert!(result.is_err());
    assert!(registered_native_extension_entry("batch-new").is_none());
    assert!(registered_native_extension_entry("batch-conflict").unwrap().same_native_identity(&foreign));
    let result = register_extension_program_batch([
        ("batch-conflict".into(), make("batch-conflict"), None, None, Vec::new(), true, Some(foreign_tenure.clone())),
    ], &[("batch-conflict".into(), foreign_tenure.clone())]);
    assert!(result.is_err());
    assert!(registered_native_extension_entry("batch-conflict").unwrap().same_native_identity(&foreign));
    let result = register_extension_program_batch([
        ("batch-new".into(), make("batch-new"), None, None, Vec::new(), true, None),
    ], &[("batch-conflict".into(), NativeExtensionRegistration { entry: make("wrong-predecessor"), token: std::sync::Arc::new(()) })]);
    assert!(result.is_err());
    assert!(registered_native_extension_entry("batch-new").is_none());
    assert!(registered_native_extension_entry("batch-conflict").unwrap().same_native_identity(&foreign));
    register_extension_program_batch([
        ("batch-new".into(), make("batch-new"), None, None, Vec::new(), true, None),
    ], &[("batch-conflict".into(), foreign_tenure)]).unwrap();
    assert!(registered_native_extension_entry("batch-conflict").is_none());
    assert!(registered_native_extension_entry("batch-new").is_some());
    unregister_extension_program("batch-new");
}

#[test]
fn stale_render_discards_records_and_effects_together() {
    assert_eq!(keep_current_result(false, (vec!["old-record"], vec!["old-effect"])), None);
    assert_eq!(keep_current_result(true, (vec!["record"], vec!["effect"])), Some((vec!["record"], vec!["effect"])));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn retirement_pump_releases_only_confirmed_closes_and_rotates_pending_owners() {
    use semio_renderer_wgpu_kernel_protocol::KernelCloseStatus;
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️retirement-pump.json")).unwrap();
    for row in rows {
        let status = match row["status"].as_str().unwrap() {
            "admission-blocked" => KernelCloseStatus::AdmissionBlocked,
            "pending" => KernelCloseStatus::Pending,
            "fault" => KernelCloseStatus::Fault,
            "complete" => KernelCloseStatus::Complete,
            _ => panic!("unknown status"),
        };
        assert_eq!(retirement_complete(status), row["release"].as_bool().unwrap(), "{}", row["status"]);
    }
    let dropped = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    struct Owner(u8, std::rc::Rc<std::cell::RefCell<Vec<u8>>>);
    impl Drop for Owner { fn drop(&mut self) { self.1.borrow_mut().push(self.0); } }
    let mut queue = std::collections::VecDeque::from([Owner(1, dropped.clone()), Owner(2, dropped.clone())]);
    advance_retirement_queue(&mut queue, |_| false);
    advance_retirement_queue(&mut queue, |owner| owner.0 == 2);
    assert_eq!(*dropped.borrow(), [2]);
    advance_retirement_queue(&mut queue, |_| true);
    assert_eq!(*dropped.borrow(), [2, 1]);
    assert!(queue.is_empty());
    fn requires_send<T: Send>() {}
    requires_send::<NativeRetirement>();
}

#[test]
fn earlier_sibling_replaced_while_later_sibling_renders_rolls_back_the_tree() {
    let _arena = ui_contract::testkit::UiArenaFixture::new();
    let mut nodes = vec![stack(1, &[2, 3]), extension(2, "first"), extension(3, "second")];
    let before = copy(&nodes);
    let changed = std::cell::Cell::new(false);
    let result = block_on(splice_guarded_with(&mut nodes, |id, _| {
        let changed = &changed;
        async move {
            if id == "second" { changed.set(true); }
            Some((vec![text(1, &id)], 1, Vec::new(), ExtensionResultWitness { id, token: std::sync::Arc::new(()), instance: None }))
        }
    }, |witnesses| { assert_eq!(witnesses.len(), 2); !changed.get() }));
    assert!(result.is_none());
    assert_eq!(nodes, before);
}

#[test]
fn an_extension_without_a_host_stays_a_childless_node() {
    let _arena = ui_contract::testkit::UiArenaFixture::new();
    let mut nodes = parent();
    let before = copy(&nodes);
    block_on(splice_extension_documents(&mut nodes, |_, _| async { None }));
    assert_eq!(nodes, before);
    let _ = UiNodeId(0);
}
