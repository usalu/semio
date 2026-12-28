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
            let unspent = cx.fuel_remaining();
            let settled = app.0.poll_document_archive_load(operation, &mut identity, cx).await.expect("lend the turn's Work for selection");
            assert!(cx.fuel_remaining() < unspent, "selection identity encoding is charged to the turn");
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
    assert_eq!(work_progress, 0, "selection borrows the turn's Work, never the handed identity, which holds no Work loan in a guest");
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../🧫️fixtures/🖱️selection/🔣️.json")).unwrap();
    let interaction = app.0.interaction_state().await;
    assert_eq!(
        interaction.selection.get("layers").map(|selection| selection.ids.as_slice()),
        Some(&[fixture["demoOpenLayerId"].as_str().unwrap().to_owned()][..]),
    );
}

/// 🧹️ A discarded Demo predecessor retires through the runtime after its archive is adopted.
#[semio_framework_async_macros::async_test]
async fn adopted_demo_archive_retires_discarded_predecessor_through_runtime() {
    use semio_framework::kernel::Effect;
    use semio_os_kernel::os_spr::channel::DocumentArchiveLoadState;
    use semio_os_kernel::os_store::serialization::ArtifactPackFiles;
    use semio_plugin::{AppInstance,EditorApp,PluginApp};
    use semio_plugin::artifact_app_laws::{self,OriginalFixtureScope,OriginalFixtureCaller};
    use semio_plugin::plugin_runtime::{PluginRuntime,RuntimeAppCell,plugin_destroy_app,plugin_step_close_cleanup};
    use semio_s_artifact_raster_raster_editor::{raster_mounted_owner_policy,RasterPlayApp};
    use std::sync::Arc;

    let policy=raster_mounted_owner_policy();
    let mut source_scope=OriginalFixtureScope::admit();
    let mut predecessor=artifact_app_laws::new_app_with_registry::<EditorApp<RasterPlayApp>>(context::raster_app_manifest_for_tests,semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),policy,&mut artifact_app_laws::fixture_identity()).await;
    predecessor.bind_instance_id(1).await;
    let command=RasterCommand::SetActiveExample(semio_s_artifact_raster_raster_editor::commands::set_active_example::SetActiveExample{example_id:semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into()});
    let mut action=artifact_app_laws::meta("local");
    action.instance_id=1;
    action.view_state=Some(context::raster_view_state().into());
    let mut result=artifact_app_laws::dispatch_original_fixture_command(&mut predecessor,&command,&action,policy,&mut artifact_app_laws::fixture_identity(),source_scope.cx()).await.expect("dispatch Demo");
    let settled=artifact_app_laws::settle_registered_typed_operation(&mut predecessor,1,policy,&mut artifact_app_laws::fixture_identity(),source_scope.cx()).await.expect("settle Demo");
    result.requested_effects.extend(settled.effects);
    let files=result.requested_effects.into_iter().find_map(|effect|match effect{Effect::LoadDocument{pack,spr}|Effect::LoadOperationDocument{pack,spr,..}=>Some(ArtifactPackFiles{pack,spr,ops:String::new()}),_=>None}).expect("Demo archive files");
    let archive=predecessor.document_load_archive(&files).expect("Demo archive");
    let mut target_scope=OriginalFixtureScope::admit();
    let mut target=artifact_app_laws::new_app_with_registry::<EditorApp<RasterPlayApp>>(context::raster_app_manifest_for_tests,semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),policy,&mut artifact_app_laws::fixture_identity()).await;
    target.bind_instance_id(2).await;
    for (app,cx,operation) in [(&mut predecessor,source_scope.cx(),71),(&mut target,target_scope.cx(),72)] {
        artifact_app_laws::admit_document_archive_load(app,operation,archive.clone(),cx).expect("admit Demo archive");
        artifact_app_laws::ensure_fixture_cancellation_issuer(app,cx).expect("archive cancellation issuer");
        let(grant,_)=cx.original_turn_ceiling();
        let mut ready=false;
        for _ in 0..OriginalFixtureCaller::maximum_turns(){
            artifact_app_laws::fixture_renew_turn(cx,OriginalFixtureCaller::turn_fuel(),grant).expect("renew archive turn");
            let loan=cx.retained_grant();
            app.maintenance_step(cx,loan).expect("archive maintenance");
            let status=app.poll_document_archive_load(operation,&mut artifact_app_laws::fixture_identity(),cx).await.expect("poll Demo archive");
            if status.state==DocumentArchiveLoadState::Ready{ready=true;break}
        }
        assert!(ready,"Demo archive must be adopted");
        app.acknowledge_document_archive_load(operation).expect("acknowledge Demo archive");
    }
    let body=semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_BODY_COMPOSITE;
    let source_render=artifact_app_laws::render_registered_fixture_app(&mut predecessor,body,&context::raster_view_state(),source_scope.cx()).await.expect("render Demo predecessor");
    let target_render=artifact_app_laws::render_registered_fixture_app(&mut target,body,&context::raster_view_state(),target_scope.cx()).await.expect("render adopted Demo");
    assert!(!source_render.is_empty()&&!target_render.is_empty());
    let runtime=PluginRuntime::new(policy).expect("runtime");
    runtime.instances.borrow_mut().insert_admitted(1,Arc::new(RuntimeAppCell::new(AppInstance{id:1,app:predecessor,surface_contexts:Default::default()},policy)));
    plugin_destroy_app(&runtime,1).await.expect("discard predecessor");
    let cx=source_scope.cx();
    let(grant,_)=cx.original_turn_ceiling();
    for _ in 0..100_000{
        if runtime.close_quarantine.borrow().get(1).is_none(){break}
        artifact_app_laws::fixture_renew_turn(cx,OriginalFixtureCaller::turn_fuel(),grant).expect("renew close turn");
        plugin_step_close_cleanup(&runtime,cx).expect("close discarded Demo predecessor");
    }
    assert!(runtime.close_quarantine.borrow().get(1).is_none(),"discarded predecessor must retire");
    artifact_app_laws::close_registered_fixture_app(&mut target,policy,target_scope.cx()).expect("close adopted Demo");
}
