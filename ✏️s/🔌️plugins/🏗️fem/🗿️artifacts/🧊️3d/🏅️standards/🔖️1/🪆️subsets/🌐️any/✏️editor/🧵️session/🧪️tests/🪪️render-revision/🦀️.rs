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

/// 🪪️ Drives a finished generation (results complete, optional terminal receipt) through four admissions of an advanced revision with the same physics and reports whether the generation was re-bound to it.
fn finished_generation_answers_an_advanced_revision(app: u32, terminal: Option<semio_framework_value_registry::fixed_request_owners::RequestTerminalKind>) -> bool {
    let identity = recovery_identity(app, 31);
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
    if let Some(kind) = terminal { record_terminal(identity, kind); }
    let mut advanced = exact;
    advanced.base_revision = RevisionId(identity.base_revision.0 + 1);
    advanced.generation = Generation(identity.generation.0 + 1);
    advanced.canonical_base_revision = [0xEE; 32];
    let bound = |render: AppRenderOperationContext| MOUNTED.with(|registry| registry.borrow().current[slot].is_some_and(|current| current.matches(render)));
    assert!(bound(exact) && !bound(advanced), "the generation answers only its own revision before the advance");
    let eligible = terminal.is_none_or(|kind| kind == semio_framework_value_registry::fixed_request_owners::RequestTerminalKind::Validated);
    assert_eq!(mounted_rebind_preparation_demand(advanced, &doc).is_some(), eligible, "only an eligible unchanged generation quotes a rebind");
    let refused = prepare_snapshot_admission(advanced, &doc, RetainedCloneGrant { maximum_items: 0, ..TEST_GRANT });
    assert_eq!(refused.progress, RetainedCloneProgress::default());
    assert!(!bound(advanced) && !mounted_ui_refresh_pending(app), "an unfunded turn neither rebinds nor creates a refresh debt");
    for _ in 0..4 {
        let before = bound(advanced);
        let step = prepare_snapshot_admission(advanced, &doc, TEST_GRANT);
        assert!(step.progress.fits(TEST_GRANT));
        if !before && bound(advanced) { assert!(step.progress.copied_items > 0, "the rebind is charged to its original grant"); }
    }
    let rebound = bound(advanced);
    if rebound {
        assert!(mounted_rebind_preparation_demand(advanced, &doc).is_none(), "the paid rebind removes its retry demand");
        MOUNTED.with(|registry| assert!(registry.borrow().pending[slot].is_none(), "no pending solve was prepared"));
        assert!(mounted_ui_refresh_pending(app), "the late rebind retains one UI refresh debt");
        assert!(take_mounted_ui_refresh(app), "the admitted refresh acknowledges the debt");
        assert!(!take_mounted_ui_refresh(app), "a repeated poll does not emit another refresh");
    } else { assert!(!mounted_ui_refresh_pending(app), "a refused rebind never asks for a refresh"); }
    MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        let state = registry.shells[shell as usize].borrow_mut().take().unwrap();
        drop(state);
        drain_recovery_state(&mut registry, identity, shell);
    });
    rebound
}

/// 🪪️ LAW: a revision advanced with an unapplied patch re-binds a finished generation without a solve, whether its job already reported `Validated` or has not yet reported its `Done` step; a generation whose job was cancelled or faulted is never re-bound.
#[test]
fn a_revision_advanced_with_an_unapplied_patch_rebinds_the_finished_generation_without_a_solve() {
    use semio_framework_value_registry::fixed_request_owners::RequestTerminalKind::{Cancelled, Faulted, Validated};
    assert!(finished_generation_answers_an_advanced_revision(98, Some(Validated)), "validated");
    assert!(finished_generation_answers_an_advanced_revision(99, None), "completed, `Done` step not yet reported");
    assert!(!finished_generation_answers_an_advanced_revision(100, Some(Cancelled)), "cancelled");
    assert!(!finished_generation_answers_an_advanced_revision(101, Some(Faulted)), "faulted");
}

/// 🪪️ LAW: a completed visual job never cancels itself because the document moved on after its results were complete: its next step reports `Done` and records `Validated`, so the generation can be re-bound by a display-only edit; before completion the same supersede still cancels it.
#[test]
fn a_completed_job_reports_done_after_the_document_moved_on_and_a_running_one_is_still_superseded() {
    use semio_framework_value_registry::fixed_request_owners::RequestTerminalKind;
    for (app, done) in [(102u32, true), (103, false)] {
        let identity = recovery_identity(app, 33);
        let (shell, recovery) = MOUNTED.with(|registry| { let mut registry = registry.borrow_mut(); let (shell, recovery) = reserve_recovery_state(&mut registry, identity); let owner = registry.shell_request[shell as usize].unwrap(); assert!(registry.requests.begin_execution(owner, identity_version(identity), identity.job)); (shell, recovery) });
        let mut state = recoverable_state(identity, recovery);
        state.done = done;
        state.numerical_done = done;
        *MOUNTED.with(|registry| registry.borrow().shells[shell as usize].clone()).borrow_mut() = Some(state);
        semio_framework_job::begin_supersede(app);
        let step = with_context(TEST_GRANT, |cx| MOUNTED.with(|registry| { let child = registry.borrow().shells[shell as usize].clone(); let mut owner = child.borrow_mut(); owner.as_mut().unwrap().step(cx).expect("step") }));
        let terminal = MOUNTED.with(|registry| { let registry = registry.borrow(); let (owner, _, _) = registry.requests.at(registry.current.iter().position(|current| current.is_some_and(|current| current.identity == identity)).unwrap()).unwrap(); registry.requests.terminal(owner, identity_version(identity)).map(|receipt| receipt.kind) });
        if done {
            assert!(matches!(step, JobStep::Done(_)), "a completed job reports Done");
            assert_eq!(terminal, None, "its terminal is recorded by the job wrapper, not by the state");
        } else {
            assert!(matches!(step, JobStep::Failed(_)), "a running job is superseded");
            assert_eq!(terminal, Some(RequestTerminalKind::Cancelled));
        }
        MOUNTED.with(|registry| {
            let mut registry = registry.borrow_mut();
            let state = registry.shells[shell as usize].borrow_mut().take().unwrap();
            drop(state);
            drain_recovery_state(&mut registry, identity, shell);
        });
    }
}
