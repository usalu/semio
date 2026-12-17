/** 🧪 Cancels actual mounted hydration while a graph reservation frontier is retained. */
#[semio_framework_async_macros::async_test]
async fn mounted_reservation_cancel_retires_each_selected_frontier() {
    struct Active;
    impl semio_plugin_actor_host::requests::ActivationOwner for Active {
        fn activation_is_live(&self) -> bool { true }
    }
    for (instance, wanted) in [(790021, "header=true selection=false"), (790022, "header=false selection=true")] {
        let active = std::sync::Arc::new(Active);
        let lease = semio_plugin::ActivationLease::from_owner(&active);
        let row = rows().into_iter().find(|row| row["name"] == "affine image selection").unwrap();
        let mut source = source(&row).await;
        let render = render(&source, instance, 13);
        let read = source.snapshot_read().unwrap();
        assert!(prepare(render, read.get()));
        let effects = reconcile(Some(render), || Ok((read, Some(lease))));
        let (slot, job) = match effects.last().unwrap() {
            Effect::SpawnJob { job, input, .. } => (usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())), *job),
            _ => panic!("expected a mounted job"),
        };
        let mut worker = factory(job, &input(slot, identity(render), job), None).unwrap();
        let mut found = false;
        for _ in 0..100_000 {
            match step_bounded(&mut worker) {
                JobStep::Running(_) => {},
                JobStep::Done(_) => break,
                JobStep::Failed(error) => panic!("hydration failed: {}", String::from_utf8_lossy(&error)),
            }
            found = MOUNTED.with(|registry| registry.borrow().shells[slot].borrow().as_ref()
                .and_then(|state| state.hydration.as_ref()).is_some_and(|session| session.test_detail().contains(wanted)));
            if found { break; }
        }
        worker.cancel();
        worker.finish();
        finish(render.app_instance_id, &mut source);
        assert!(found, "expected funded frontier {wanted}");
    }
}
