use super::*;

#[test]
fn fem3d_scalar_publication_refuses_reused_counters_from_another_document() {
    let identity = recovery_identity(97, 29);
    let shell = MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        let (shell, recovery) = reserve_recovery_state(&mut registry, identity);
        let mut state = recoverable_state(identity, recovery);
        let solver = state.solver.as_mut().unwrap();
        assert!(solver.admit_page(0, false, &mut state.backing));
        assert!(solver.admit_page(0, true, &mut state.backing));
        *registry.shells[shell as usize].borrow_mut() = Some(state);
        shell
    });
    let exact = AppRenderOperationContext {
        app_instance_id: identity.app_instance_id,
        base_revision: identity.base_revision,
        generation: identity.generation,
        canonical_base_revision: identity.canonical_base_revision,
        mounted_policy: semio_plugin::MountedOwnerPolicyV1 { preparation: PAGE_GRANT, maintenance: PAGE_GRANT, close: PAGE_GRANT },
    };
    let mut stale = exact;
    stale.canonical_base_revision[31] ^= 1;
    let scalar = Fem3dSolverScalar { displacement: [1.0, 2.0, 3.0], ..Fem3dSolverScalar::default() };
    assert_eq!(publish_solver_scalar(stale, 0, scalar), Err(scalar));
    assert!(!publish_solver_progress(stale, Fem3dVisualState::ValidatedFinal, 0.0, 1e-8, 1, 1));
    MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let state = registry.shells[shell as usize].borrow();
        let solver = state.as_ref().unwrap().solver.as_ref().unwrap();
        assert!(solver.scalar(0).is_none());
        assert!(!solver.ready());
    });
    assert_eq!(publish_solver_scalar(exact, 0, scalar), Ok(()));
    assert!(publish_solver_progress(exact, Fem3dVisualState::ValidatedFinal, 0.0, 1e-8, 1, 1));
    MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let state = registry.shells[shell as usize].borrow();
        assert_eq!(state.as_ref().unwrap().solver.as_ref().unwrap().scalar(0), Some(scalar));
    });
    MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        let state = registry.shells[shell as usize].borrow_mut().take().unwrap();
        drop(state);
        drain_recovery_state(&mut registry, identity, shell);
    });
}

/// 🪪️ LAW: a revision that advances while the physics stays the same (an edit whose patch was never applied, a display-only edit) re-binds the finished generation to the new revision without a solve: no snapshot is staged for admission and the fields are current, so the caption can never read "Analysis queued" with no job behind it.
#[test]
fn a_revision_advanced_with_an_unapplied_patch_rebinds_the_finished_generation_without_a_solve() {
    let identity = recovery_identity(98, 31);
    let doc = Doc::new(Fem3dSnapshot::from_reference(fingerprint_value()).expect("sealed test snapshot"));
    let exact = AppRenderOperationContext {
        app_instance_id: identity.app_instance_id,
        base_revision: identity.base_revision,
        generation: identity.generation,
        canonical_base_revision: identity.canonical_base_revision,
        mounted_policy: semio_plugin::MountedOwnerPolicyV1 { preparation: PAGE_GRANT, maintenance: PAGE_GRANT, close: PAGE_GRANT },
    };
    let (shell, slot) = MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        let (shell, recovery) = reserve_recovery_state(&mut registry, identity);
        let mut state = recoverable_state(identity, recovery);
        let solver = state.solver.as_mut().unwrap();
        assert!(solver.admit_page(0, false, &mut state.backing));
        assert!(solver.admit_page(0, true, &mut state.backing));
        state.done = true;
        state.numerical_done = true;
        *registry.shells[shell as usize].borrow_mut() = Some(state);
        let owner = registry.shell_request[shell as usize].unwrap();
        assert!(registry.requests.begin_execution(owner, identity_version(identity), identity.job));
        let slot = registry.current.iter().position(|current| current.is_some_and(|current| current.identity == identity)).unwrap();
        registry.current[slot] = registry.current[slot].map(|current| Current { fingerprint: doc.physics_fingerprint(), ..current });
        (shell, slot)
    });
    let scalar = Fem3dSolverScalar { displacement: [1.0, 2.0, 3.0], ..Fem3dSolverScalar::default() };
    assert_eq!(publish_solver_scalar(exact, 0, scalar), Ok(()));
    assert!(publish_solver_progress(exact, Fem3dVisualState::ValidatedFinal, 0.0, 1e-8, 1, 1));
    record_terminal(identity, semio_framework_value_registry::fixed_request_owners::RequestTerminalKind::Validated);
    let mut advanced = exact;
    advanced.base_revision = RevisionId(identity.base_revision.0 + 1);
    advanced.generation = Generation(identity.generation.0 + 1);
    advanced.canonical_base_revision = [0xEE; 32];
    let bound = |render: AppRenderOperationContext| MOUNTED.with(|registry| registry.borrow().current[slot].is_some_and(|current| current.matches(render)));
    assert!(bound(exact) && !bound(advanced), "the generation answers only its own revision before the advance");
    for _ in 0..4 { let step = prepare_snapshot_admission(advanced, &doc, TEST_GRANT); assert!(step.progress.fits(TEST_GRANT)); assert!(!step.ready, "no snapshot is staged for a solve"); }
    assert!(bound(advanced), "the finished generation answers the advanced revision");
    MOUNTED.with(|registry| assert!(registry.borrow().pending[slot].is_none(), "no pending solve was prepared"));
    MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        let state = registry.shells[shell as usize].borrow_mut().take().unwrap();
        drop(state);
        drain_recovery_state(&mut registry, identity, shell);
    });
}
