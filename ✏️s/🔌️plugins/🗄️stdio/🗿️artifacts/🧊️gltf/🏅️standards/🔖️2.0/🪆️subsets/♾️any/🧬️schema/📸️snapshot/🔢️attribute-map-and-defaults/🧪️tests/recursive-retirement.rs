//! ♻️ Recursive attribute values retire their original allocations under bounded custody.
use semio_s_artifact_stdio_gltf_model_snapshot::standards::v2_0::subsets::any::schema::snapshot::GltfAttributeTree;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};

fn tree(value: &serde_json::Value) -> GltfAttributeTree {
    match value {
        serde_json::Value::Null => GltfAttributeTree::Invalid,
        serde_json::Value::Number(number) => GltfAttributeTree::Index(number.as_u64().unwrap() as usize),
        serde_json::Value::String(text) => GltfAttributeTree::Text(text.clone()),
        serde_json::Value::Array(items) => GltfAttributeTree::Array(items.iter().map(tree).collect()),
        serde_json::Value::Object(entries) => GltfAttributeTree::Object(entries.iter().map(|(key, value)| (key.clone(), value.as_u64().unwrap() as usize)).collect()),
        serde_json::Value::Bool(_) => unreachable!("neutral fixture has no boolean"),
    }
}
fn backing(value: &GltfAttributeTree) -> usize {
    match value {
        GltfAttributeTree::Invalid | GltfAttributeTree::Index(_) => 0,
        GltfAttributeTree::Text(text) => text.capacity(),
        GltfAttributeTree::Array(items) => items.capacity() * std::mem::size_of::<GltfAttributeTree>() + items.iter().map(backing).sum::<usize>(),
        GltfAttributeTree::Object(entries) => entries.capacity() * std::mem::size_of::<(String, usize)>() + entries.iter().map(|(key, _)| key.capacity()).sum::<usize>(),
    }
}
fn drain(value: GltfAttributeTree) -> (usize, usize) {
    let mut owner = ControlledRetirement::new(value).map_err(|(error, _)| error).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 25, maximum_depth: 1024 };
    let mut bank = semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::new(grant, 1 << 50));
    let mut allocated = 0usize; let mut released = 0usize;
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let turn = bank.run_outcome(grant, 1 << 20, |effect| {
            let mut done = None;
            semio_framework_value_testing_admission::with_original_invocation(None, effect, &mut |effect| {
                done = Some(match owner.step(4096, effect) { RetainedWorkPoll::Complete(turn) => turn, RetainedWorkPoll::Pending { .. } => panic!("retirement remained pending") });
            }).unwrap();
            done.expect("retirement turn ran")
        });
        assert_ne!(bank.take_admitted(), Some(false));
        let progress = turn.result.unwrap().progress(); assert!(progress.fits(grant));
        allocated += progress.retained_capacity_bytes; released += progress.released_bytes;
    }
    assert!(owner.terminal_is_empty()); (allocated, released)
}

#[test]
fn recursive_gltf_attribute_owner_retires_nested_original_storage() {
    let law: serde_json::Value = serde_json::from_str(include_str!("recursive-retirement.json")).unwrap();
    let shallow = tree(&law["tree"]); let expected = backing(&shallow);
    assert!(GltfAttributeTree::controlled_retirement_supported()); assert!(shallow.retirement_ready());
    assert_eq!(shallow.retirement_cold_bytes(), Some(expected));
    let (allocated, released) = drain(shallow); assert_eq!(released, expected + allocated);
    let mut deep = GltfAttributeTree::Text("leaf".to_owned());
    for _ in 0..law["deepNesting"].as_u64().unwrap() { deep = GltfAttributeTree::Array(vec![deep]); }
    let expected = backing(&deep); assert!(deep.retirement_ready()); assert_eq!(deep.retirement_cold_bytes(), None);
    let (allocated, released) = drain(deep); assert_eq!(released, expected + allocated);
}
