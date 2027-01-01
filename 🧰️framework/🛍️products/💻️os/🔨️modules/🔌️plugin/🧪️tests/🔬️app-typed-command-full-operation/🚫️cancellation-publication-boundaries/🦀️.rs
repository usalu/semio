    /// 🚫️ Cancellation publication boundaries: the retained cancellation publication boundaries and the owned latest-wins key with its zero and sub-exact headers.

    use semio_plugin_instance_app::VcsArtifactApp;
use semio_plugin_decl_emission::Emit;
use semio_plugin_decl_app::app_emission::EphemeralEmit;
use semio_plugin_decl_views::child_view::ChildContentView;
use semio_plugin_composition_publication::MountedTypedCommandFullOperationStage;
use semio_plugin_composition_publication::PendingArtifactStorePublication;
use semio_plugin_operation::ToolCancellationHandle;
use semio_plugin_command::command_admission::original_latest_key::ToolLatestWinsKeyCopy;
use semio_plugin_decl_app::tool_contract::ArtifactToolPublicationLane;
use semio_plugin_decl_app::tool_contract::ArtifactToolCompletionValue;
fn advance_cancellation_presence(
    presence: &mut store::PresenceStore<PublicationPresence, PublicationPresenceMutation>,
    pending: &mut store::ArtifactEphemeralOneItemPublication<PublicationPresence, PublicationPresenceMutation>,
    grant: store::os_store::one_item::ArtifactStoreOneItemGrant,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> store::os_store::one_item_publication::ArtifactStoreOneItemAdvance {
    let mut output = None;
    let mut receiving = None;
    if !cx.original_receiving_scope_held() {
        assert!(cx.admit_original_receiving_scope().expect("funded fixture receiving scope"), "fixture host must admit the original receiving scope before its one-item publication loan");
    }
    cx.with_retained_loan(grant.retained_grant(), |same| {
        let ran = same.with_native_receiving(&mut receiving, |native, issued| {
            output = Some(presence.advance_publish_one(pending, store::os_store::one_item::ArtifactStoreOneItemGrant::from_retained(issued), native));
            Ok(())
        })?;
        assert!(ran, "the original receiving scope was admitted");
        Ok(())
    }).unwrap();
    output.unwrap().expect("the presence publication advances")
}

fn close_cancellation_presence_publication(
    pending: &mut store::ArtifactEphemeralOneItemPublication<PublicationPresence, PublicationPresenceMutation>,
    grant: store::os_store::one_item::ArtifactStoreOneItemGrant,
    cx: &mut semio_framework_job::StepContext<'_>,
) {
    cx.with_retained_loan(grant.retained_grant(), |same| {
        same.with_original_retirement(|same| {
            let issued = same.retained_grant();
            let body = issued.maximum_copy_bytes;
            let outcome = same.with_original_effect(issued, |same, effect| same.with_native_retirement(|control| Ok(pending.close_step_controlled(body, effect, control)))).map_err(semio_framework_job::OriginalTurnFailure::from)?;
            let Some((result, performed)) = outcome else { return Ok(()) };
            same.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
            if let semio_framework_value::RetainedWorkPoll::Complete(turn) = result? { turn.result?; }
            Ok(())
        })
    }).unwrap();
}

/// 🧱️ One `Publishing` presence operation that owns no publication yet: the fixture every cancellation and closing law mounts its pending publication on.
fn presence_publication_operation<A: ArtifactApp>(operation: semio_framework_job::Operation, revision: [u8; 32], lease: semio_plugin_operation::ToolCancellationLease, cx: &semio_framework_job::StepContext<'_>) -> MountedTypedCommandFullOperation<A> {
    MountedTypedCommandFullOperation::<A> { reserved_construction: Default::default(),
                    mounted_origin:None,source_identity: semio_framework_job::OriginalSourceBinding::borrow(cx),
                    original_emission_caller: None,
                    original_emission_decoder: None,
                    original_emission_body: None,
                verb: "setGraphParameter".into(),
                meta: ActionMeta { expected_document_revision:None, actor: "fixture".into(), instance_id: 7, view_state: None },
                operation,
                document_incarnation: None, genesis_committed_incarnation: None, archive_committed_incarnation: None, canonical_revision: revision,
                artifact_generation: operation.generation.0,
                config_generation: 0,
                draft_generation: 0,
                presence_generation: 0,
                transient_generation: 0,
                window_config_authority: None,
                window_transient_authority: None,
                publication_lanes: &[ArtifactToolPublicationLane::Presence], contract: Some(semio_framework::ToolExecutionContract::bounded_first_step(1 << 20, 1 << 20, 1 << 20, 1 << 20, 7_999)),
                session: None,
                session_rejected: None,producer_source:None,producer_request:None,producer_request_retirement:None,
                reserved_producer: None, completion: None,
                completion_retirement:None,publication_retirement:None,output_retirement:None,raw_input: None,
                output_chunks: None,
                cancellation_lease: Some(lease),
                    identity:None,identity_progress:semio_framework_value::native_encoding::NativeEncodeProgress{completed:0,total:0,owned_bytes:0},
                worker_semantic_pending: false, worker_outcome_pending: false, original_read_wake: None, original_read_wake_retirement: None, retain_composed_result: false, worker_fault_capture: None,
                terminal_seen: true,
                worker_resume_pending: false,
                publication: Some(ArtifactToolCompletionValue::Emit(Ok(Emit::default()), EphemeralEmit::default())),
                tool_stage:semio_plugin_retained_command_operation::typed_operation::OriginalToolSettlementStage::Capture,tool_press_result:None,pending_artifact_publication:None,publication_failure:Default::default(), pending_stream_abort:None,stream_abort_resident:Default::default(), stream_abort_completed:false, pending_publication_outcome:PendingPublicationOutcome::new(),pending_window_config_receipt:None,cancellation_retirement:None,
                pending_child_publication: None,
                owned_child_group: None,
                owned_child_committed: false,
                owned_child_result_pending: false, admission_generation: operation.generation.0, picker_custody: false, outbound_binding: None, committed_witness: None,
                parent_run_authority:None,captured_child_content: Some(semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage::from_cold(ChildContentView::EMPTY)),
                captured_child_content_generation: 0,
                page_publication:semio_plugin_retained_command_operation::typed_operation::MountedPagePublication::new(),result_page:None, diagnostics:None,
                result_page_presented: false,
                result_sequence: 0,
                publication_progress: 0,
                publication_checkpoint: None, publication_ownership_progress: None, original_retirement_receipt: None, publication_recovery_scope: None, actor_capture: None,actor_capture_pending:semio_plugin_mounted_owner::actor_capture::ActorCapture::new(),
                publication_stall_streak: 0,
                ui_pending: true,
                progress: None,
                progress_pending: false,
                user_cancel_requested: false,
                published_artifact: false,
                published_config: false,
                published_window_config: false,
                command_logged: false,
                interaction_revalidated: false, ordinary_serial: false,
                retained_close_fault: None,retained_close_fault_retirement:None,retained_close_fault_refusal:None, terminal_fault: None,
                stage: MountedTypedCommandFullOperationStage::Publishing,
            }
}

fn mount_presence_operation<A: ArtifactApp>(app: &mut VcsArtifactApp<A>, cx: &mut semio_framework_job::StepContext<'_>) -> MountedTypedCommandFullOperation<A> {
    let revision = app.stores.store.content_revision_now();
    let operation = semio_framework_job::Operation::new(
        semio_framework_job::allocate_operation_id(),
        semio_framework_job::RevisionId(u64::from_be_bytes(revision[..8].try_into().unwrap())),
        semio_framework_job::Generation(app.stores.store.generation_now()),
        17,
    );
    let key = ToolOperationKey { app_instance_id: 7, document: ArtifactDocumentAuthority(7), operation_id: operation.operation, base_revision: operation.base_revision, generation: operation.generation };
    for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        if let Some(lease) = app.tools.tool_cancellations.begin(&key, cx).unwrap() {
            return presence_publication_operation(operation, revision, lease, cx);
        }
    }
    panic!("original publication cancellation lease was never admitted")
}

pub(super) async fn retained_ephemeral_after_document_edit<A: ArtifactApp<Presence = PublicationPresence, PresenceMutation = PublicationPresenceMutation> + Default>(_factory: std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<A::Snapshot, A::Mutation>>, mutation: fn() -> A::Mutation) {
    let mut scope = artifact_app_laws::OriginalFixtureScope::admit();
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut identity = artifact_app_laws::fixture_identity();
    let mut app = artifact_app_laws::new_app::<A>(protocol::ActorId("fixture".into()), policy, &mut identity).await;
    app.bind_instance_id(7).await;
    artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app, scope.cx()).unwrap();
    let before = app.stores.presence_store.local_read().unwrap();
    let mut mounted = mount_presence_operation(&mut app, scope.cx());
    let Some(ArtifactToolCompletionValue::Emit(_, ephemeral)) = mounted.publication.as_mut() else { unreachable!() };
    ephemeral.presence.push(semio_plugin_testing_fixtures_publication::publication_fixture::presence::mutations::ChangePublicationPresence { revision: 1 }.into());
    app.stores.store.dispatch(ArtifactCommand::Apply { mutations: vec![mutation()], transaction: None }, &mut identity).await.expect("the intervening document edit lands");
    for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        publish_mounted_fixture_unit(&mut app, &mut mounted, policy.maintenance, scope.cx());
        if mounted.stage == MountedTypedCommandFullOperationStage::AwaitingAck { break; }
    }
    let mut page = present_mounted_page(&mut mounted, policy.preparation, scope.cx()).expect("the rejected completion presents its fault page");
    assert_eq!(page.lane, TypedOperationResultLane::Fault);
    assert_eq!(semio_plugin_decl_app::tool_contract::decode_typed_operation_fault_page(page.bytes()).code.as_str(), "interactive-job.stale");
    let token = artifact_app_laws::close_fixture_result_page(&mut page, policy.close, scope.cx()).expect("original page closes");
    assert!(mounted.acknowledge_result_page(token).unwrap());
    for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        if !mounted.result_page_retirement_pending() { break; }
        scope.cx().with_retained_loan(policy.close, |same| mounted.advance_acknowledged_result_page(same)).expect("original fault page retirement");
        assert!(matches!(mounted.terminal_publication(), Some(Err(_))), "a retiring fault page publishes its fault");
    }
    assert!(!mounted.result_page_retirement_pending());
    assert!(matches!(mounted.terminal_publication(), Some(Err(_))), "a retired fault page still publishes its fault");
    assert!(std::ptr::eq(before.get(), app.stores.presence_store.local()), "a stale completion publishes no presence");
    close_mounted(&mut mounted, &app.tools.tool_cancellations, "ephemeral publication freshness", policy.close, scope.cx());
    assert!(mounted.terminal_is_empty());
    assert_eq!(app.tools.tool_cancellations.active_operation_count(), 0);
    close_app(&mut app, "ephemeral publication freshness", scope.cx());
    scope.retire();
}

/// 🖱️ A command across a document edit, landing before its publication, while its config row publishes or after it: a verb
/// that ignores the document publishes, one that may have read it is refused as stale and publishes on its rerun, and
/// neither the edit nor the command is lost.
pub(super) async fn retained_emission_across_document_edit<A: ArtifactApp<Presence = PublicationPresence, PresenceMutation = PublicationPresenceMutation> + Default>(mutation: fn() -> A::Mutation, setting: fn() -> A::ConfigMutation) {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../🧪️tests/🧫️fixtures/🖱️emission-across-document-edit.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut scope = artifact_app_laws::OriginalFixtureScope::admit();
        let policy = artifact_app_laws::fixture_mounted_policy();
        let mut identity = artifact_app_laws::fixture_identity();
        let mut app = artifact_app_laws::new_app::<A>(protocol::ActorId("fixture".into()), policy, &mut identity).await;
        app.bind_instance_id(7).await;
        artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app, scope.cx()).unwrap();
        let edit_at = case["editAt"].as_str().unwrap();
        let configured = case["config"].as_bool().unwrap();
        let config_before = app.stores.config_store.content_revision_now();
        let mut edited_revision = None;
        let mut attempts = vec![case["refused"].as_bool().unwrap()];
        if case["rerun"].as_bool().unwrap() { attempts.push(false); }
        for (attempt, refused) in attempts.into_iter().enumerate() {
            let mut mounted = mount_presence_operation(&mut app, scope.cx());
            mounted.verb = case["verb"].as_str().unwrap().into();
            mounted.publication_lanes = &[ArtifactToolPublicationLane::Config];
            let Some(ArtifactToolCompletionValue::Emit(Ok(emit), _)) = mounted.publication.as_mut() else { unreachable!() };
            if configured { emit.config_mutations.push(setting()); }
            if case["loadsDocument"].as_bool().unwrap() { emit.effects.push(semio_framework::kernel::Effect::LoadDocument { pack: Vec::new(), spr: Vec::new() }); }
            let mut lane = None;
            for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
                let due = attempt == 0 && edited_revision.is_none() && match edit_at {
                    "beforePublication" => true,
                    "duringConfigPublication" => matches!(mounted.pending_artifact_publication, Some(PendingArtifactStorePublication::Config(_))),
                    "afterConfigCommit" => mounted.published_config,
                    _ => false,
                };
                if due {
                    app.stores.store.dispatch(ArtifactCommand::Apply { mutations: vec![mutation()], transaction: None }, &mut identity).await.expect("the intervening document edit lands");
                    edited_revision = Some(app.stores.store.content_revision_now());
                }
                publish_mounted_fixture_unit(&mut app, &mut mounted, policy.maintenance, scope.cx());
                if mounted.stage != MountedTypedCommandFullOperationStage::AwaitingAck { continue; }
                let mut page = present_mounted_page(&mut mounted, policy.preparation, scope.cx()).expect("the operation presents its page");
                let presented = page.lane;
                let token = artifact_app_laws::close_fixture_result_page(&mut page, policy.close, scope.cx()).expect("original page closes");
                assert!(mounted.acknowledge_result_page(token).unwrap());
                retire_acknowledged_mounted_page(&mut mounted, policy.close, scope.cx());
                if matches!(presented, TypedOperationResultLane::Fault | TypedOperationResultLane::Terminal) { lane = Some(presented); break; }
            }
            assert_eq!(lane.expect("the operation ends") == TypedOperationResultLane::Fault, refused, "{case}");
            if refused { assert_eq!(app.stores.config_store.content_revision_now(), config_before, "{case}: a refused command publishes no config"); }
            close_mounted(&mut mounted, &app.tools.tool_cancellations, "emission across a document edit", policy.close, scope.cx());
            assert!(mounted.terminal_is_empty());
        }
        assert_eq!(edited_revision.is_some(), edit_at != "never", "{case}: the edit landed where the case names it");
        if let Some(revision) = edited_revision { assert_eq!(app.stores.store.content_revision_now(), revision, "{case}: the document edit stays"); }
        let published = configured && (case["rerun"].as_bool().unwrap() || !case["refused"].as_bool().unwrap());
        assert_eq!(app.stores.config_store.content_revision_now() != config_before, published, "{case}");
        close_app(&mut app, "emission across a document edit", scope.cx());
        scope.retire();
    }
}

pub(super) async fn retained_stale_window_publication<A: ArtifactApp, W: semio_plugin_window_config::WindowConfigOwner>(view: semio_framework::ViewModel, mutation: fn() -> W::Mutation) {
    use semio_plugin_window_config::WindowConfigMutation;
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../🧪️tests/🧫️fixtures/🥇️tool-latest-wins.json")).unwrap();
    let law = fixture["publicationCases"].as_array().unwrap().iter().find(|case| case["root"] == "window-config").unwrap();
    let mut scope = artifact_app_laws::OriginalFixtureScope::admit();
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut app = artifact_app_laws::new_app::<A>(protocol::ActorId("fixture".into()), policy, &mut artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(7).await;
    app.stores.window_config_store.register::<W>().unwrap();
    let window = view.window_id.as_deref().unwrap();
    for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        if app.stores.window_config_store.ensure_for_roster(Some(&view), scope.cx()).unwrap() { break; }
    }
    let before = app.stores.window_config_store.borrow(W::WINDOW_KIND_ID, window).expect("mounted fixture window").revision;
    artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app, scope.cx()).unwrap();
    let mut fresh_commits = 0;
    for stale in [true, false] {
        let mut mounted = mount_presence_operation(&mut app, scope.cx());
        let mut authority = app.stores.window_config_store.capture(Some(&view)).await.unwrap().unwrap();
        if stale { authority.revision[31] ^= 1; }
        mounted.publication_lanes = &[ArtifactToolPublicationLane::WindowConfig];
        mounted.window_config_authority = Some(authority);
        let Some(ArtifactToolCompletionValue::Emit(Ok(emit), _)) = mounted.publication.as_mut() else { unreachable!() };
        emit.window_config_mutations.push(WindowConfigMutation::of::<W>(window, mutation()));
        let mut window_receipt = false;
        for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
            publish_mounted_fixture_unit(&mut app, &mut mounted, policy.maintenance, scope.cx());
            if mounted.stage != MountedTypedCommandFullOperationStage::AwaitingAck { continue; }
            let mut page = present_mounted_page(&mut mounted, policy.preparation, scope.cx()).unwrap();
            let lane = page.lane;
            if stale {
                assert_eq!(lane, TypedOperationResultLane::Fault);
                let fault = semio_plugin_decl_app::tool_contract::decode_typed_operation_fault_page(page.bytes());
                assert_eq!(fault.code.as_str(), law["faultCode"].as_str().unwrap());
                assert!(fault.message.contains("stale window configuration root"));
            } else {
                assert_ne!(lane, TypedOperationResultLane::Fault);
                window_receipt |= lane == TypedOperationResultLane::WindowConfig;
            }
            let token = artifact_app_laws::close_fixture_result_page(&mut page, policy.close,scope.cx()).expect("original page closes");
            assert!(mounted.acknowledge_result_page(token).unwrap());
            retire_acknowledged_mounted_page(&mut mounted, policy.close, scope.cx());
            if stale || lane == TypedOperationResultLane::Terminal { break; }
        }
        assert_eq!(mounted.stage, MountedTypedCommandFullOperationStage::Retiring);
        let changed = app.stores.window_config_store.borrow(W::WINDOW_KIND_ID, window).unwrap().revision != before;
        if stale {
            assert_eq!(changed, law["committed"].as_bool().unwrap());
        } else {
            assert!(changed && window_receipt);
            fresh_commits += 1;
        }
        close_mounted(&mut mounted, &app.tools.tool_cancellations, "window publication freshness", policy.close, scope.cx());
        assert!(mounted.terminal_is_empty());
        assert_eq!(app.tools.tool_cancellations.active_operation_count(), 0);
    }
    assert_eq!(fresh_commits, law["nextGeneration"].as_u64().unwrap());
    close_app(&mut app, "window publication freshness", scope.cx());
    scope.retire();
}

pub(super) async fn retained_cancellation_publication_boundaries<A: ArtifactApp<Presence = PublicationPresence, PresenceMutation = PublicationPresenceMutation> + Default>(stale_only: bool) {
        let mut original_scope = artifact_app_laws::OriginalFixtureScope::admit();
        let cx = original_scope.cx();
        let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../🧪️tests/🧫️fixtures/🥇️tool-latest-wins.json")).expect("language-neutral cancellation boundaries");
        let bytes = fixture["maximumBytes"].as_u64().unwrap() as usize;
        let grant = store::os_store::one_item::ArtifactStoreOneItemGrant { maximum_items: fixture["maximumItems"].as_u64().unwrap() as usize, maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: bytes, maximum_depth: 128 };
        assert_eq!(grant.maximum_items, 1);
        assert_eq!(bytes, TYPED_OPERATION_RESULT_PAGE_BYTES);
        for case in fixture["publicationCases"].as_array().unwrap() {
            if case["root"] == "window-config" { continue; }
            let stale = case["staleAt"].as_str();
            if stale_only != stale.is_some() { continue; }
            let boundary = stale.or_else(|| case["cancelAt"].as_str()).unwrap();
            let mounted_grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32_768,maximum_capacity_bytes:262_144,maximum_release_bytes:1_048_576,maximum_depth:4_096};
        let mounted_policy=semio_plugin_mounted_owner::MountedOwnerPolicyV1{preparation:mounted_grant,maintenance:mounted_grant,close:mounted_grant};
        let identity_started=std::time::Instant::now();
        let mut identity_progress=|progress:semio_framework_value::native_encoding::NativeEncodeProgress|{progress.owned_bytes<=1_048_576&&identity_started.elapsed()<std::time::Duration::from_secs(60)};
        let mut identity=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576,&mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("original typed fixture supplied identity authority");
        let mut app = VcsArtifactApp::<A>::new(A::default(), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()),mounted_policy,&mut identity).await.expect("the reference snapshot births");
        semio_plugin_reactor_app::PluginApp::bind_instance_id(&mut app, 7).await;
            artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app, cx).unwrap();
            let before = app.stores.presence_store.local_read().unwrap();
            let mut mounted = mount_presence_operation(&mut app, cx);
            if boundary != "producer" {
                let pending =
                    app.stores.presence_store.begin_publish_one(mounted.operation.operation, 0, ChangePublicationPresence { revision: 1 }.into(), Some(&TwoTurnPublicationPresencePreparationFactory), app.stores.presence_local_root_retirement_factory.clone()).unwrap();
                mounted.pending_artifact_publication = Some(PendingArtifactStorePublication::Presence(pending));
                let target = match boundary {
                    "preparation" => store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::Preparing,
                    "preflight" => store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::PreflightingCommit,
                    "publishing" => store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::Publishing,
                    "awaitingAck" => store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::AwaitingAck,
                    other => panic!("unknown publication boundary {other}"),
                };
                for _ in 0..8 {
                    let Some(PendingArtifactStorePublication::Presence(pending)) = mounted.pending_artifact_publication.as_ref() else {
                        panic!("exact pending presence owner");
                    };
                    if pending.phase() == target {
                        break;
                    }
                    publish_mounted_fixture_unit(&mut app, &mut mounted, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().maintenance, cx);
                }
                let Some(PendingArtifactStorePublication::Presence(pending)) = mounted.pending_artifact_publication.as_ref() else {
                    panic!("exact pending presence owner");
                };
                assert_eq!(pending.phase(), target);
            }
            if stale.is_some() {
                mounted.canonical_revision[31] ^= 1;
            } else {
                mounted.cancellation_lease.as_ref().unwrap().cancel();
            }
            if boundary == "awaitingAck" {
                for _ in 0..256 {
                    if mounted.stage == MountedTypedCommandFullOperationStage::AwaitingAck { break; }
                    publish_mounted_fixture_unit(&mut app, &mut mounted, mounted_policy.maintenance, cx);
                }
                assert_eq!(mounted.stage, MountedTypedCommandFullOperationStage::AwaitingAck);
                let mut page = present_mounted_page(&mut mounted, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().preparation, cx).unwrap();
                assert!(!mounted.reject_cancelled_publication().unwrap());
                assert_eq!(mounted.result_page.as_ref().unwrap().token, page.token);
                assert_eq!(mounted.result_page.as_ref().unwrap().bytes(), page.bytes());
                assert!(mounted.acknowledge_result_page(crate::app_testing::artifact_app_laws::close_fixture_result_page(&mut page,crate::app_testing::artifact_app_laws::fixture_mounted_policy().close,cx).expect("original page closes")).unwrap());
                retire_acknowledged_mounted_page(&mut mounted, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().close, cx);
            }
            let mut units = 0;
            loop {
                publish_mounted_fixture_unit(&mut app, &mut mounted, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().maintenance, cx);
                units += 1;
                if mounted.stage == MountedTypedCommandFullOperationStage::AwaitingAck { break; }
                assert!(units < 256, "the cancelled publication must reach its result page within a bounded number of publication units: {boundary}");
            }
            let mut cancelled = present_mounted_page(&mut mounted, mounted_policy.preparation, cx).expect("cancelled result page presented");
            assert_eq!(cancelled.lane, TypedOperationResultLane::Fault);
            if let Some(code) = case["faultCode"].as_str() {
                let fault = semio_plugin_decl_app::tool_contract::decode_typed_operation_fault_page(cancelled.bytes());
                assert_eq!(fault.code.as_str(), code);
            } else {
                assert!(std::str::from_utf8(cancelled.bytes()).unwrap().contains("cancelled"));
            }
            assert_eq!(serde_json::json!({ "committed": app.stores.presence_store.generation_now() != 0 }), serde_json::json!({ "committed": case["committed"] }));
            assert_eq!(std::ptr::eq(before.get(), app.stores.presence_store.local()), !case["committed"].as_bool().unwrap());
            assert!(!mounted.ui_pending);
            let token = artifact_app_laws::close_fixture_result_page(&mut cancelled, mounted_policy.close,cx).expect("original page closes");
            assert!(mounted.acknowledge_result_page(token).unwrap());
            retire_acknowledged_mounted_page(&mut mounted, mounted_policy.close, cx);
            close_mounted(&mut mounted, &app.tools.tool_cancellations, boundary, mounted_policy.close, cx);
            assert!(mounted.terminal_is_empty(), "{boundary}");
            assert_eq!(app.tools.tool_cancellations.active_operation_count(), 0);
            drop(before);
            if let Some(next_generation) = case["nextGeneration"].as_u64() {
                let mut next = mount_presence_operation(&mut app, cx);
                let pending = app.stores.presence_store.begin_publish_one(next.operation.operation, 0, ChangePublicationPresence { revision: 1 }.into(), Some(&TwoTurnPublicationPresencePreparationFactory), app.stores.presence_local_root_retirement_factory.clone()).unwrap();
                next.pending_artifact_publication = Some(PendingArtifactStorePublication::Presence(pending));
                for _ in 0..256 {
                    publish_mounted_fixture_unit(&mut app, &mut next, artifact_app_laws::fixture_mounted_policy().maintenance, cx);
                    if next.stage != MountedTypedCommandFullOperationStage::AwaitingAck { continue; }
                    let mut page = present_mounted_page(&mut next, mounted_policy.preparation, cx).expect("fresh result page presented");
                    let lane = page.lane;
                    assert_ne!(lane, TypedOperationResultLane::Fault);
                    let token = artifact_app_laws::close_fixture_result_page(&mut page, mounted_policy.close,cx).expect("original page closes");
                    assert!(next.acknowledge_result_page(token).unwrap());
                    retire_acknowledged_mounted_page(&mut next, mounted_policy.close, cx);
                    if lane == TypedOperationResultLane::Terminal { break; }
                }
                assert_eq!(next.stage, MountedTypedCommandFullOperationStage::Retiring);
                assert_eq!(app.stores.presence_store.generation_now(), next_generation);
                close_mounted(&mut next, &app.tools.tool_cancellations, "fresh publication after conflict", mounted_policy.close, cx);
                assert!(next.terminal_is_empty());
            }
            close_app(&mut app, boundary, cx);
            assert!(app.close_terminal_is_empty(), "{boundary}");
        }
        if stale_only { return; }
        for case in fixture["linearizationCases"].as_array().unwrap() {
            let mut cancellations = KeyedCancellationFixture::open();
            let key = ToolOperationKey {
                app_instance_id: 7,
                document: ArtifactDocumentAuthority(7),
                operation_id: semio_framework_job::allocate_operation_id(),
                base_revision: semio_framework_job::RevisionId(3),
                generation: semio_framework_job::Generation(0),
            };
            let mut lease = cancellations.begin(key.clone());
            let mut presence = store::PresenceStore::<PublicationPresence, PublicationPresenceMutation>::new(PublicationPresence::default());
            let factory: std::sync::Arc<dyn store::SnapshotRetirementFactory<PublicationPresence>> = std::sync::Arc::new(semio_framework_value::SharedValueRetirementFactory::<PublicationPresence>::default());
            presence.install_local_retirement_factory(factory.clone()).unwrap();
            let mut pending = presence.begin_publish_one(key.operation_id, 0, ChangePublicationPresence { revision: 1 }.into(), Some(&TwoTurnPublicationPresencePreparationFactory), Some(factory.clone())).unwrap();
            for _ in 0..8 {
                if pending.phase() == store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::Publishing {
                    break;
                }
                assert!(matches!(advance_cancellation_presence(&mut presence, &mut pending, grant, cancellations.scope.cx()), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Progress(_) | store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::PreparationProgress(_, _)));
            }
            assert_eq!(pending.phase(), store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::Publishing);
            let mut permit = if case["claimFirst"].as_bool().unwrap() { Some(lease.try_claim_publication().unwrap()) } else { None };
            assert!(cancellations.handle().cancel(&key).unwrap());
            if !case["claimFirst"].as_bool().unwrap() {
                permit = lease.try_claim_publication();
            }
            if permit.is_some() {
                assert!(matches!(advance_cancellation_presence(&mut presence, &mut pending, grant, cancellations.scope.cx()), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(_, _)));
                assert!(pending.acknowledge());
            }
            drop(permit);
            assert!(lease.try_claim_publication().is_none(), "a cancelled lease can never claim a later publication unit");
            assert_eq!(serde_json::json!({ "committed": presence.generation_now() != 0 }), serde_json::json!({ "committed": case["committed"] }));
            pending.begin_close();
            for _ in 0..16 {
                if pending.terminal_is_empty() {
                    break;
                }
                close_cancellation_presence_publication(&mut pending, grant, cancellations.scope.cx());
            }
            assert!(pending.terminal_is_empty());
            lease.finish();
            cancellations.close_lease(lease);
            assert_eq!(cancellations.handle().active_operation_count(), 0);
            let mut close = presence.begin_retirement(std::sync::Arc::new(PublicationPresence::default()), |_| true).ok().unwrap();
            for _ in 0..2048 {
                if cancellations.scope.cx().with_retained_loan(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:64}, |same| { let issued = same.retained_grant(); let outcome = same.with_original_effect(issued, |_, effect| { let result = close.close_step(effect); semio_framework_value::RetirementPollExit::settle(effect, result) }).map_err(semio_framework_job::OriginalTurnFailure::from)?; let Some((poll, performed)) = outcome else { return Ok(false) }; same.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX)); let semio_framework_value::RetainedWorkPoll::Complete(turn) = poll else { return Ok(false) }; let step = turn.result.map_err(semio_framework_job::OriginalTurnFailure::from)?; Ok(matches!(step, RetainedCloneStep::Complete(_))) }).unwrap() {
                    break;
                }
            }
            assert!(close.terminal_is_empty());
            cancellations.close();
        }
        drop(original_scope);
        retained_closing_publication_retires_through_the_publication_unit::<A>().await;
    }

    fn fixture_latest_wins_key(scope: &Value) -> semio_framework_value_ordered::ordered::SharedOwner<String> {
        let parts = [scope["document"].as_str().unwrap(), scope["controller"].as_str().unwrap(), scope["tool"].as_str().unwrap(), scope["target"].as_str().unwrap()];
        use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
        let page = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:4096, maximum_capacity_bytes:4096, maximum_release_bytes:4096, maximum_depth:semio_framework_value_ordered::ordered::MAX_AVL_HEIGHT * 5 + 16 };
        let mut caller = semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original latest-wins key caller");
        let mut context = caller.context();
        let cx = &mut context;
        let (fresh, fresh_grant) = (semio_plugin_testing_laws::OriginalFixtureCaller::turn_fuel(), cx.retained_grant());
        let renew = |cx: &mut semio_framework_job::StepContext<'_>| semio_plugin_testing_laws::artifact_app_laws::fixture_renew_turn(cx, fresh, fresh_grant).unwrap();
        let instance = scope["instance"].as_u64().unwrap() as u32;
        let mut copy = None;
        let mut turns = 0;
        while !ToolLatestWinsKeyCopy::admit(&mut copy, instance, parts, cx).unwrap() { turns += 1; assert!(turns < 100_000, "full-domain key admission never funded"); renew(cx); }
        let mut copy = copy.expect("admitted key copy");
        while !copy.ready() { turns += 1; assert!(turns < 100_000, "full-domain key did not progress under the production grant"); copy.advance(parts, cx).unwrap(); renew(cx); }
        let mut key = None;
        while !copy.take_key(&mut key, cx).unwrap() { turns += 1; assert!(turns < 100_000, "full-domain key was never taken"); renew(cx); }
        while !copy.close_step(cx).unwrap() { turns += 1; assert!(turns < 100_000, "full-domain key copy never closed"); renew(cx); }
        let fuel = cx.fuel_remaining();
        drop(context);
        caller.retire(fuel).expect("original latest-wins key caller paid retirement");
        return key.expect("full-domain key taken");

    }

    #[test]
    fn latest_wins_owned_key_retains_zero_and_subexact_headers() {
        use semio_framework_value::retained_clone::RetainedCloneGrant;
        use semio_framework_value::retirement::arc_custody::original::SharedOriginalRelease as SharedRelease;
        let fixture:Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../🧪️tests/🧫️fixtures/🥇️tool-latest-wins.json")).unwrap();
        let scope=&fixture["first"];
        let parts=[scope["document"].as_str().unwrap(),scope["controller"].as_str().unwrap(),scope["tool"].as_str().unwrap(),scope["target"].as_str().unwrap()];
        let mut caller = semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original latest-wins key caller");
        let mut context = caller.context();
        let cx = &mut context;
        let (fresh, fresh_grant) = (semio_plugin_testing_laws::OriginalFixtureCaller::turn_fuel(), cx.retained_grant());
        let renew = |cx: &mut semio_framework_job::StepContext<'_>| semio_plugin_testing_laws::artifact_app_laws::fixture_renew_turn(cx, fresh, fresh_grant).unwrap();
        let mut copy = None;
        let mut turns = 0;
        while !ToolLatestWinsKeyCopy::admit(&mut copy, scope["instance"].as_u64().unwrap() as u32, parts, cx).unwrap() { turns += 1; assert!(turns < 100_000, "key admission never funded"); renew(cx); }
        let mut copy = copy.expect("admitted key copy");
        while !copy.ready() { turns += 1; assert!(turns < 100_000, "key did not progress"); copy.advance(parts, cx).unwrap(); renew(cx); }
        let pointer=copy.key.as_ref().unwrap().as_ptr();
        let expected=copy.key.as_ref().unwrap().clone();
        let demand=ToolLatestWinsKeyCopy::take_demands().unwrap();
        let exact=semio_framework_value_testing_admission::demand_grant(demand);
        for denied in [RetainedCloneGrant{maximum_items:0,..exact},RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes-1,..exact},RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes.saturating_sub(1),..exact}] {
            if denied==exact {continue;}
            let mut taken=None;
            assert!(!cx.with_retained_loan(denied,|same|copy.take_key(&mut taken,same)).unwrap());
            assert!(taken.is_none());
            assert_eq!(copy.key.as_ref().unwrap().as_ptr(),pointer);
        }
        let mut key=None;
        while !cx.with_retained_loan(exact,|same|copy.take_key(&mut key,same)).unwrap() { turns += 1; assert!(turns < 100_000, "key was never taken"); renew(cx); }
        let mut key=key.expect("taken key");
        assert_eq!(key.as_bytes(),expected.as_bytes());
        assert_eq!(key.as_bytes().as_ptr(),pointer);
        let mut alias=key.clone();
        assert_eq!(alias.as_bytes().as_ptr(),pointer);
        let release=semio_framework_value_testing_admission::demand_grant(key.retire_demand().unwrap());
        for denied in [RetainedCloneGrant{maximum_items:0,..release},RetainedCloneGrant{maximum_depth:release.maximum_depth-1,..release},RetainedCloneGrant{maximum_copy_bytes:release.maximum_copy_bytes-1,..release}] {
            let turn=key.retire_step(denied,4);assert_eq!(turn.work,0);assert!(turn.result.unwrap().is_none());assert!(!key.terminal_is_empty());
        }
        let turn=key.retire_step(release,4);assert_eq!(turn.work,4);let (released,progress)=turn.result.unwrap().expect("alias election funded");assert!(progress.fits(release));assert!(matches!(released,SharedRelease::Alias));assert!(key.terminal_is_empty());
        let turn=alias.retire_step(release,4);assert_eq!(turn.work,3);let (released,progress)=turn.result.unwrap().expect("last election funded");assert!(progress.fits(release));
        let SharedRelease::Original(mut owner)=released else{panic!("the last alias elects the original owner")};
        let text=owner.take_value().expect("unique original payload");assert_eq!(text,expected);assert_eq!(text.as_ptr(),pointer);assert!(alias.terminal_is_empty());
        while !copy.close_step(cx).unwrap() { turns += 1; assert!(turns < 100_000, "key copy never closed"); renew(cx); }
        let fuel = cx.fuel_remaining();
        drop(context);
        caller.retire(fuel).expect("original latest-wins key caller paid retirement");
    }

/// ♻️ LAW: a pending publication its store already closed (here an acknowledged one) is retired by the publication unit itself, not by a maintenance turn the host may never grant. Before, the unit answered `Ok` with a wait note on every call until the stall ceiling faulted the operation (`typed operation 'setContributions' advanced 4096 publication units without moving its ladder: waiting on the pending publication is closing`).
pub(super) async fn retained_closing_publication_retires_through_the_publication_unit<A: ArtifactApp<Presence = PublicationPresence, PresenceMutation = PublicationPresenceMutation> + Default>() {
    let mut original_scope = artifact_app_laws::OriginalFixtureScope::admit();
    let cx = original_scope.cx();
    let mounted_policy = artifact_app_laws::fixture_mounted_policy();
    let identity_started = std::time::Instant::now();
    let mut identity_progress = |progress: semio_framework_value::native_encoding::NativeEncodeProgress| progress.owned_bytes <= 1_048_576 && identity_started.elapsed() < std::time::Duration::from_secs(60);
    let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("original typed fixture identity");
    let mut app = VcsArtifactApp::<A>::new(A::default(), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), mounted_policy, &mut identity).await.expect("the reference snapshot births");
    semio_plugin_reactor_app::PluginApp::bind_instance_id(&mut app, 7).await;
    let revision = app.stores.store.content_revision_now();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(u64::from_be_bytes(revision[..8].try_into().unwrap())), semio_framework_job::Generation(app.stores.store.generation_now()), 17);
    artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app, cx).unwrap();
    let key = ToolOperationKey { app_instance_id: 7, document: ArtifactDocumentAuthority(7), operation_id: operation.operation, base_revision: operation.base_revision, generation: operation.generation };
    let mut lease = None;
    for _ in 0..artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        lease = app.tools.tool_cancellations.begin(&key, cx).unwrap();
        if lease.is_some() { break; }
    }
    let mut mounted = presence_publication_operation::<A>(operation, revision, lease.expect("original closing lease admitted"), cx);
    mounted.pending_artifact_publication = Some(PendingArtifactStorePublication::Presence(app.stores.presence_store.begin_publish_one(operation.operation, 0, ChangePublicationPresence { revision: 1 }.into(), Some(&TwoTurnPublicationPresencePreparationFactory), app.stores.presence_local_root_retirement_factory.clone()).unwrap()));
    for _ in 0..8 {
        let Some(PendingArtifactStorePublication::Presence(pending)) = mounted.pending_artifact_publication.as_ref() else { panic!("exact pending presence owner") };
        if pending.phase() == store::os_store::one_item_publication::ArtifactStoreOneItemPublicationPhase::AwaitingAck { break; }
        publish_mounted_fixture_unit(&mut app, &mut mounted, mounted_policy.maintenance, cx);
    }
    assert!(mounted.pending_artifact_publication.as_mut().unwrap().acknowledge(), "the published presence acknowledges");
    assert!(mounted.pending_artifact_publication.as_ref().unwrap().is_closing(), "the acknowledged publication is closing");
    mounted.ui_pending = false;
    let mut units = 0;
    while mounted.pending_artifact_publication.is_some() {
        publish_mounted_fixture_unit(&mut app, &mut mounted, mounted_policy.close, cx);
        units += 1;
        assert!(units < 256, "the closing publication must retire within a bounded number of publication units");
    }
    assert!(mounted.terminal_fault.is_none(), "an acknowledged publication retires without a fault");
    mounted.cancellation_lease.as_ref().unwrap().cancel();
    let mut units = 0;
    while mounted.stage != MountedTypedCommandFullOperationStage::AwaitingAck {
        publish_mounted_fixture_unit(&mut app, &mut mounted, mounted_policy.maintenance, cx);
        units += 1;
        assert!(units < 256, "the cancelled operation must reach its result page within a bounded number of publication units");
    }
    let mut page = present_mounted_page(&mut mounted, mounted_policy.preparation, cx).expect("the cancelled result page presents");
    let token = artifact_app_laws::close_fixture_result_page(&mut page, mounted_policy.close,cx).expect("original page closes");
    assert!(mounted.acknowledge_result_page(token).unwrap());
    retire_acknowledged_mounted_page(&mut mounted, mounted_policy.close, cx);
    close_mounted(&mut mounted, &app.tools.tool_cancellations, "closing", mounted_policy.close, cx);
    assert!(mounted.terminal_is_empty());
    close_app(&mut app, "closing", cx);
    assert!(app.close_terminal_is_empty());
}
