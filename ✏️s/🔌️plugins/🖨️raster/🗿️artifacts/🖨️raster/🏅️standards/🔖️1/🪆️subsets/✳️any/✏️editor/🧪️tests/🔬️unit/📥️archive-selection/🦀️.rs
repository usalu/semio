struct ArchiveAllocation;

impl semio_framework_value::native_decoding::NativeAllocationAuthorityPort for ArchiveAllocation {
    type Context<'a, 'b> = () where 'b: 'a;

    fn validate_context<'a, 'b>(&self, _: &()) -> Result<(), semio_framework_value::ValueError> where 'b: 'a {
        Ok(())
    }

    fn source_turn<'a, 'b>(&self, _: &()) -> Option<semio_framework_value::native_encoding::OriginalSourceTurnIdentity> where 'b: 'a {
        None
    }

    fn receive<'r, 'a, 'b>(&mut self, _: &mut (), _: semio_framework_value::native_encoding::NativeAllocationEvent, reply: semio_framework_value::native_decoding::NativeAllocationReply<'r>) -> Result<semio_framework_value::native_decoding::NativeAllocationReplyComplete<'r>, semio_framework_value::ValueError> where 'b: 'a {
        Ok(reply.complete(Ok(())))
    }

    fn recover<'r, 'a, 'b>(&mut self, _: &mut (), _: semio_framework_value::native_encoding::NativeAllocationEvent, reply: semio_framework_value::native_decoding::NativeAllocationReply<'r>) -> Result<semio_framework_value::native_decoding::NativeAllocationReplyComplete<'r>, semio_framework_value::ValueError> where 'b: 'a {
        Ok(reply.pending())
    }
}

/// 🧾️ The mounted Demo borrows the archive poll's Work once and keeps Ready stable until acknowledgement.
#[semio_framework_async_macros::async_test]
async fn mounted_demo_archive_defaults_selection_on_its_funded_poll() {
    use semio_framework::kernel::Effect;
    use semio_framework_value::native_decoding::NativeAllocationAuthority;
    use semio_framework_value::native_encoding::NativeEncodeProgress;
    use semio_os_kernel::os_spr::channel::DocumentArchiveLoadState;
    use semio_os_kernel::os_store::serialization::ArtifactPackFiles;
    use semio_os_kernel::os_vcs::io::binary::entity_identity::control::{EntityIdentityAuthority, Observer};
    use semio_plugin::artifact_app_laws::{OriginalFixtureCaller, admit_document_archive_load, ensure_fixture_cancellation_issuer, fixture_renew_turn, LAW_DOCUMENT_LOAD_OPERATION};

    let mut app = context::app().await;
    let command = RasterCommand::SetActiveExample(semio_s_artifact_raster_raster_editor::commands::set_active_example::SetActiveExample { example_id: semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into() });
    let result = context::dispatch(&mut app, command).await;
    let mut replacements = result.requested_effects.into_iter().filter_map(|effect| match effect {
        Effect::LoadDocument { pack, spr } | Effect::LoadOperationDocument { pack, spr, .. } => Some(ArtifactPackFiles { pack, spr, ops: String::new() }),
        _ => None,
    });
    let files = replacements.next().expect("the Demo publishes its document load");
    assert!(replacements.next().is_none());
    let archive = app.0.document_load_archive(&files).expect("stamp the Demo archive");
    let operation = LAW_DOCUMENT_LOAD_OPERATION;
    let cx = app.1.cx();
    admit_document_archive_load(&mut app.0, operation, archive, cx).expect("the original caller admits the Demo archive");
    ensure_fixture_cancellation_issuer(&mut app.0, cx).expect("the original archive cancellation issuer");
    let (fresh_grant, _) = cx.original_turn_ceiling();
    let ready = (0..OriginalFixtureCaller::maximum_turns()).find_map(|_| {
        fixture_renew_turn(cx, OriginalFixtureCaller::turn_fuel(), fresh_grant).expect("renew the archive turn");
        let grant = cx.retained_grant();
        app.0.maintenance_step(cx, grant).expect("drive the Demo archive");
        let status = app.0.ingest.document_archive_status(operation).expect("the admitted archive");
        (status.state == DocumentArchiveLoadState::Ready).then_some(status)
    }).expect("the Demo document is published");
    let mut allocation = NativeAllocationAuthority::new(ArchiveAllocation);
    let mut work_progress = 0;
    let mut observer = |event: NativeEncodeProgress| {
        work_progress = work_progress.max(event.completed);
        true
    };
    allocation.with_send_loan(&mut (), |loan| {
        let mut identity = EntityIdentityAuthority::new_forwarded(1024 * 1024, &mut observer as &mut Observer<'_>, loan).expect("a forwarded render identity");
        assert!(identity.needs_forwarded_work_lender());
        semio_framework_async::poll::resolve_ready(async {
            let before = app.0.interaction_state().await;
            cx.consume_fuel(cx.fuel_remaining());
            let suspended = app.0.poll_document_archive_load(operation, &mut identity, cx).await.expect("a spent turn defers selection");
            assert_eq!(suspended.state, DocumentArchiveLoadState::Running);
            assert_eq!((suspended.completed, suspended.total), (ready.completed, ready.total));
            assert_eq!(app.0.interaction_state().await, before);

            fixture_renew_turn(cx, OriginalFixtureCaller::turn_fuel(), fresh_grant).expect("renew the selection turn");
            let settled = app.0.poll_document_archive_load(operation, &mut identity, cx).await.expect("lend the caller's Work for selection");
            assert_eq!(settled.state, DocumentArchiveLoadState::Ready);
            let selected = app.0.interaction_state().await;
            assert_ne!(selected, before);
            cx.consume_fuel(cx.fuel_remaining());
            let repeated = app.0.poll_document_archive_load(operation, &mut identity, cx).await.expect("repeat the terminal poll");
            assert_eq!(repeated.state, DocumentArchiveLoadState::Ready);
            assert_eq!((repeated.completed, repeated.total), (settled.completed, settled.total));
            assert_eq!(app.0.interaction_state().await, selected);
            app.0.acknowledge_document_archive_load(operation).expect("acknowledge the finished archive");
        });
        drop(identity.pause_forwarded().expect("recover the original allocation receipt"));
    }).expect("the original allocation owner lends its receipt");
    assert!(allocation.into_port().is_ok(), "the original allocation owner settles");
    assert!(work_progress > 0, "selection identity encoding reports physical work");
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../🧫️fixtures/🖱️selection/🔣️.json")).unwrap();
    let interaction = app.0.interaction_state().await;
    assert_eq!(
        interaction.selection.get("layers").map(|selection| selection.ids.as_slice()),
        Some(&[fixture["demoOpenLayerId"].as_str().unwrap().to_owned()][..]),
    );
}
