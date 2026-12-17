/// 🌳️ Asserts that a diff is a retained algebra of the play snapshot wrapper, so the store's one-item apply factory type-checks on it.
fn lifted_diff<W, D: protocol::RetainedDiff<W>>() {}
/// 🌳️ Asserts that a mutation is a retained algebra of the play snapshot wrapper.
fn lifted_mutation<W, M: protocol::RetainedMutation<W>>() {}

/// 🌳️ `Puzzle2dDiff` and `Puzzle2dMutation` are retained algebras of the play wrapper and mount the central one-item apply factory.
#[test]
fn typed_root_lift_mounts_the_store_apply_factory_on_the_play_snapshot() {
    lifted_diff::<Puzzle2dPlaySnapshot, <Puzzle2dMutation as protocol::Mutation<Puzzle2dPlaySnapshot>>::Diff>();
    lifted_mutation::<Puzzle2dPlaySnapshot, Puzzle2dMutation>();
    let _factory = store::mutation_apply_preparation_factory::<Puzzle2dPlaySnapshot, Puzzle2dMutation>();
}

/// 🔒️ A shared typed `Arc` or a filled cache refuses the in-place write handle, so a lifted commit refuses before any write.
#[test]
fn typed_root_lift_refuses_in_place_writes_on_shared_roots_and_filled_caches() {
    use semio_framework_value::retained_clone::SharedTypedRoot;
    let mut root = hot_path_play_snapshot();
    assert!(root.typed_mut().is_some());
    let _ = root.value();
    assert!(root.typed_mut().is_none());
    root.forget_derived();
    assert!(root.typed_mut().is_some());
    let shared = root.shared_typed();
    assert!(root.typed_mut().is_none());
    drop(shared);
}
