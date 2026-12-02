use super::*;
use crate::{BuiltChildren, Component, TextProps};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

fn text_node(key: &str, value: &str) -> BuiltNode {
    BuiltNode::try_new(key, Component::Text(TextProps { value: crate::Label::try_from(value).unwrap(), emphasize: None, data_attributes: Default::default(), heading_level: None })).unwrap()
}

fn close(owner: &mut BuiltTreeRetirement, grant: usize) -> usize {
    assert_eq!(owner.close_step(0, grant).unwrap(), UiValueRetirementStep::default());
    assert_eq!(owner.close_step(1, 0).unwrap(), UiValueRetirementStep::default());
    let mut bytes = 0;
    for _ in 0..2_000_000 {
        let step = owner.close_step(1, grant).unwrap();
        assert!(step.released_items <= 1 && step.released_bytes <= grant);
        bytes += step.released_bytes;
        if step.complete {
            assert!(owner.terminal_is_empty());
            return bytes;
        }
        if !step.progressed {
            std::thread::yield_now();
        }
    }
    panic!("built tree retirement did not finish");
}

#[test]
fn built_tree_retirement_closes_all_typed_fields_and_preserves_foreign_values() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = fixture();
    let components: serde_json::Value = serde_json::from_str(include_str!("../../../../♻️retirement/🌳️typed/🧩️components.json")).unwrap();
    let foreign: UiValue = serde_json::from_value(serde_json::json!({"foreign": ["Grüße"]})).unwrap();
    let observation=semio_ui_contract_values::test_observer::UiValueObservation::capture(&foreign).unwrap();
    for grant in fixture["grants"].as_array().unwrap() {
        for row in components["cases"].as_array().unwrap() {
            let mut node = BuiltNode::try_new("K", serde_json::from_value(row["component"].clone()).unwrap()).unwrap();
            node.bindings.try_push(serde_json::from_value(fixture["binding"].clone()).unwrap()).unwrap();
            node.menu = Some(serde_json::from_value(fixture["menu"].clone()).unwrap());
            node.children.try_push(text_node("C", "child")).unwrap();
            node.rejected_children.try_push(text_node("R", "rejected")).unwrap();
            let mut owner = BuiltTreeRetirement::new(node);
            assert_eq!(close(&mut owner, grant.as_u64().unwrap() as usize), row["bytes"].as_u64().unwrap() as usize + fixture["extraPayloadBytes"].as_u64().unwrap() as usize);
            assert_eq!(serde_json::to_value(&foreign).unwrap(), serde_json::json!({"foreign": ["Grüße"]}));
            assert!(observation.all_live().unwrap());
        }
    }
    let mut foreign = UiValueRetirement::new(foreign);
    for _ in 0..10_000 {
        if foreign.close_step(1, 4096).unwrap().complete {
            break;
        }
    }
    assert!(foreign.terminal_is_empty());
    let mut node = text_node("root", "V");
    node.children.try_push(text_node("ordinary", "V")).unwrap();
    node.rejected_children.try_push(text_node("rejected", "V")).unwrap();
    let mut owner = BuiltTreeRetirement::new(node);
    let mut visited = Vec::new();
    for _ in 0..10_000 {
        if owner.owned.field == 0 {
            if let Some(node) = owner.owned.node.as_ref() {
                visited.push(node.key.as_str().to_owned());
            }
        }
        if owner.close_step(1, 4096).unwrap().complete {
            break;
        }
    }
    assert!(owner.terminal_is_empty());
    assert_eq!(visited, ["root", "ordinary", "rejected"]);
}

#[test]
fn built_tree_retirement_closes_full_page_chain_beyond_observer_depth() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = fixture();
    let pages = fixture["chain"]["pages"].as_u64().unwrap() as usize;
    assert_eq!(pages, UI_BUILT_CHILD_RETIRE_SLOTS);
    let mut node = text_node("K", "V");
    for index in 0..pages {
        let mut parent = text_node("K", "V");
        let children: &mut BuiltChildren = if index % 2 == 0 { &mut parent.children } else { &mut parent.rejected_children };
        children.try_push(node).unwrap();
        node = parent;
    }
    let mut owner = BuiltTreeRetirement::new(node);
    assert_eq!(close(&mut owner, 1), fixture["chain"]["nodes"].as_u64().unwrap() as usize * 2);
    assert_eq!(owner.close_step(0, 0).unwrap(), UiValueRetirementStep { complete: true, ..Default::default() });
}

fn wide_tree(groups: usize, leaves: usize) -> BuiltNode {
    let mut root = text_node("root", "V");
    for group in 0..groups {
        let mut parent = text_node(&format!("g{group}"), "V");
        for leaf in 0..leaves {
            parent.children.try_push(text_node(&format!("l{group}-{leaf}"), "V")).unwrap();
        }
        root.children.try_push(parent).unwrap();
    }
    root
}

fn run_original(wide: bool, groups: usize, leaves: usize) -> (usize, usize) {
    let mut owner = OriginalBuiltTreeRetirement::new(wide_tree(groups, leaves));
    let (mut items, mut bytes) = (0, 0);
    for _ in 0..2_000_000 {
        if owner.terminal_is_empty() {
            return (items, bytes);
        }
        let demand = owner.next_demand(1 << 20).unwrap();
        let grant = if wide {
            RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 16 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 }
        } else {
            RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth }
        };
        let progress = match owner.step(grant).unwrap() {
            RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress) => progress,
        };
        assert!(progress.fits(grant));
        items += progress.copied_items;
        bytes += progress.released_bytes;
    }
    panic!("original built tree retirement did not finish");
}

/// 🧱️ LAW: a funded wide grant retires a whole rendered tree as a run: items follow the released bytes over the grant, never the node fields, while the released bytes equal the exact per-step total.
#[test]
fn original_built_tree_retires_as_one_run_under_a_wide_grant() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let run = &fixture()["run"];
    let (groups, leaves) = (run["groups"].as_u64().unwrap() as usize, run["leaves"].as_u64().unwrap() as usize);
    let (exact_items, exact_bytes) = run_original(false, groups, leaves);
    let (wide_items, wide_bytes) = run_original(true, groups, leaves);
    assert_eq!(wide_bytes, exact_bytes);
    assert!(wide_items <= run["maximumItems"].as_u64().unwrap() as usize, "{wide_items} items");
    assert!(wide_items * run["minimumSpeedup"].as_u64().unwrap() as usize <= exact_items, "{wide_items} against {exact_items}");
}
