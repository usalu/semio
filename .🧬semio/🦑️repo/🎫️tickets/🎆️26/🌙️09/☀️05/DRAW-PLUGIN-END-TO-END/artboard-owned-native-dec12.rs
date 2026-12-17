/** 🧪 Verifies source-bound, low-turn artboards against an independent neutral oracle. */
#[semio_framework_async_macros::async_test]
async fn artboard_metered_cases_complete_with_sixteen_work() {
    use crate::artboard_work::ArtboardWork;
    use semio_framework_job::OriginalRetirementPump;
    let path = std::env::var("DRAW_ARTBOARD_METERED_CASES").unwrap();
    let cases: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    for (index, case) in cases["cases"].as_array().unwrap().iter().enumerate() {
        let mut source = source(case).await;
        let read = source.snapshot_read().unwrap();
        let pump = OriginalRetirementPump::new();
        let mut turn = pump.turn(4_000_000, u64::MAX, || Some(0), TEST_GRANT).unwrap();
        let (mut owner, birth) = turn.with_effect(|effect| {
            assert!(effect.performed(1).unwrap());
            ArtboardWork::new(read, effect.work_source_turn().unwrap().issuer())
        }).unwrap().unwrap();
        assert_eq!(birth, 1);
        let other = OriginalRetirementPump::new();
        let mut foreign_turn = other.turn(4_000_000, u64::MAX, || Some(0), TEST_GRANT).unwrap();
        let (refused, _) = foreign_turn.with_effect(|effect| owner.step(effect).is_err()).unwrap().unwrap();
        assert!(refused, "foreign source was admitted");
        let mut total = 0;
        let mut turns = 0;
        for _ in 0..10_000 {
            let (progress, work) = turn.with_effect(|effect| {
                let mut granted = effect.nested_within(TEST_GRANT, 16);
                owner.step(&mut granted).unwrap()
            }).unwrap().unwrap();
            assert!((1..=16).contains(&work) && progress.fits(TEST_GRANT));
            total += work;
            turns += 1;
            if owner.done() { break; }
        }
        let dimensions = owner.dimensions().unwrap();
        let expected = case["expected"].as_array().unwrap();
        for axis in 0..2 {
            assert!((dimensions[axis]-expected[axis].as_f64().unwrap()).abs()<1e-8, "{} axis {}: {:?}", case["name"], axis, dimensions);
        }
        println!("{} {:?}, {} Work in {} turns", case["name"], dimensions, total, turns);
        drop(owner.take_test_read());
        finish(790080 + index as u32, &mut source);
    }
}

/** 🧹 Cancels Editor and Viewer while their private artboard holds the original read. */
#[semio_framework_async_macros::async_test]
async fn artboard_metered_owned_read_is_returned_on_bounded_cancel() {
    let row = rows().into_iter().find(|row| row["name"] == "affine image selection").unwrap();
    for (instance, viewer) in [(790091, false), (790092, true)] {
        struct Active;
        impl semio_plugin_actor_host::requests::ActivationOwner for Active {
            fn activation_is_live(&self) -> bool { true }
        }
        let active = std::sync::Arc::new(Active);
        let activation = semio_plugin::ActivationLease::from_owner(&active);
        let mut source = source(&row).await;
        let render = render(&source, instance, 19);
        let read = source.snapshot_read().unwrap();
        assert!(if viewer { prepare_viewer(render, read.get()) } else { prepare(render, read.get()) });
        let effects = reconcile(Some(render), || Ok((read, Some(activation))));
        let (slot, job) = match effects.last().unwrap() {
            Effect::SpawnJob { job, input, .. } => (usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())), *job),
            _ => panic!("expected a mounted job"),
        };
        let mut worker = factory(job, &input(slot, identity(render), job), None).unwrap();
        worker.caller.renew_each_turn(16, 1 << 24);
        let held = || MOUNTED.with(|registry| {
            let registry = registry.borrow();
            let shell = registry.shells[slot].borrow();
            shell.as_ref().is_some_and(|state| state.artboard_holds_read()
                && state.producer.as_ref().is_some_and(|producer| producer.document().is_none())
                && state.frame.is_none())
        });
        let mut observed = false;
        for _ in 0..100_000 {
            if !matches!(step_bounded(&mut worker), JobStep::Running(_)) { break; }
            if held() { observed = true; break; }
        }
        worker.cancel();
        if observed {
            let quoted = worker.worker.retirement_demands(0).expect("native retirement quote").copy_bytes;
            assert_eq!(quoted, crate::artboard_work::ArtboardWork::return_bytes());
            let insufficient = RetainedCloneGrant { maximum_copy_bytes: quoted - 1, ..TEST_GRANT };
            assert!(!worker.caller.turn(insufficient, |cx| worker.worker.close_step(cx)).expect("underfunded cancellation"));
            assert!(held());
        }
        worker.finish();
        finish(instance, &mut source);
        assert!(observed, "projection {viewer} did not hold the original read");
    }
}
