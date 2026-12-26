//! 🧰️ Command fixtures and retained lanes of the CAD editor unit tests: the every-command fixture, the example admission, the retained factory proofs and the wire round trips. See [`super`].

use super::*;
use semio_framework_test_fixtures::fixture_path;

//#region 🔖️Fixtures

/// 🧪️ The shell's example picker reaches the production bridge and produces the typed command
/// that replaces the CAD document instead of falling through to the framework-only action path.
#[semio_framework_async_macros::async_test]
async fn production_action_bridge_loads_the_declared_example() {
    let command = <CadPlayApp as ArtifactEditor>::command_from_action("setActiveExample", &mut Some(semio_framework_pack_json::to_dsl_value(&json!({ "exampleId": CAD_EXAMPLE_FOREST_LEFT }))), &mut None).expect("declared example action");
    assert!(matches!(command, CadCommand::SetActiveExample(set_active_example::SetActiveExample { example_id }) if example_id == CAD_EXAMPLE_FOREST_LEFT));
    let contributions = <CadPlayApp as ArtifactEditor>::command_from_action("setContributions", &mut Some(semio_framework_pack_json::to_dsl_value(&json!({ "json": "[{\"id\":\"cad\"}]" }))), &mut None).expect("declared host command");
    assert!(matches!(contributions, CadCommand::SetContributions(set_contributions::SetContributions { json }) if json == "[{\"id\":\"cad\"}]"));
    assert!(<CadPlayApp as ArtifactEditor>::command_from_action("notACadAction", &mut None, &mut None).is_err());
}

/// 🚪️ The React shell announces the first example by dispatching `setActiveExample` through the
/// retained typed-operation lane. It used to be classified `BatchOnlyPendingRewrite`, which the host
/// refuses outright (`dispatch-failed … interactive-job classification BatchOnlyPendingRewrite`), and
/// the whole-document load it publishes then met the trait-default initializer refusal
/// (`artifact-store.persisted-initializer-refused`). Every offered example must be admitted, publish
/// ONE `LoadDocument`, settle `Ready` through the host's archive door and become the live document.
#[semio_framework_async_macros::async_test]
async fn every_example_load_is_admitted_and_settles_through_the_host_document_archive_door() {
    use semio_plugin::app::TypedOperationResultLane;
    let definition = create_cad_app();
    let declared = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window)).filter(|action| action.id == "setActiveExample").map(|action| action.semantics.execution.interactive_job).chain(definition.commands.iter().filter(|command| command.id == "setActiveExample").map(|command| command.semantics.execution.interactive_job)).collect::<Vec<_>>();
    assert!(!declared.is_empty() && declared.iter().all(|classification| *classification == InteractiveJobClassification::Migrated), "setActiveExample must be a live interactive job: {declared:?}");
    const INSTANCE: u32 = 7;
    for (archive_id, example_id) in [(91_u64, CAD_EXAMPLE_FOREST_LEFT), (92, semio_s_artifact_cad_cad_examples::ID), (93, "")] {
        let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_registered_app(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(INSTANCE).await;
        let admitted = dispatch_original_fixture_command(&mut app, &CadCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: example_id.into() }), &semio_plugin::ActionMeta { expected_document_revision:None, actor: "fixture".into(), instance_id: INSTANCE, view_state: None }, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.expect("setActiveExample is admitted");
        let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.unwrap_or_else(|fault| panic!("{example_id:?}: the retained operation settles: {fault:?}"));
        assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault), "{example_id:?}: the retained operation publishes no fault page");
        assert!(receipt.lanes.contains(&TypedOperationResultLane::Terminal), "{example_id:?}: the retained operation reaches its terminal page");
        let mut loads = admitted.requested_effects.into_iter().chain(receipt.effects).filter_map(|effect| match effect {
            semio_framework::kernel::Effect::LoadDocument { pack, spr } => Some((pack, spr, None)),
            semio_framework::kernel::Effect::LoadOperationDocument { pack, spr, origin } => Some((pack, spr, Some(origin))),
            _ => None,
        });
        let loaded = loads.next();
        assert!(loads.next().is_none(), "{example_id:?}: one example switch is one whole-document load across admission and settlement");
        let (parent_pack, parent_spr, origin) = loaded.unwrap_or_else(|| panic!("{example_id:?}: an example publishes one whole-document load"));
        let origin = origin.expect("the retained command load carries its operation authority");
        assert_eq!(origin.receiver, INSTANCE, "the load targets the admitting instance");
        let operation = origin.operation.parse::<u64>().expect("the load carries a canonical operation id");
        assert_eq!(receipt.completion_operations, [operation], "the load belongs to the exact completed operation");
        assert!(origin.generation.parse::<u64>().is_ok(), "the load carries its operation generation");
        let expected = <CadSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&parent_pack).expect("the load carries a CAD document");
        admit_document_archive_load(&mut app, archive_id, protocol::DocumentArchivePack { parent_pack, parent_spr, members: Vec::new() }, scope.cx()).expect("archive admission");
        settle_document_archive_load(&mut app, archive_id, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.unwrap_or_else(|fault| panic!("{example_id:?}: archive load must settle Ready: {fault:?}"));
        let live = app.snapshot().expect("loaded snapshot");
        assert_eq!(live, expected, "{example_id:?} became the live document");
        {
            type Actor = semio_plugin::EditorApp<CadPlayApp>;
            let fixture: serde_json::Value = serde_json::from_str(include_str!("🔐️projection-law.json")).unwrap();
            {
                let root = &*app.stores.store;
                let read = root.snapshot_read().expect("the live CAD Store issues its own current read");
                let parent = root.log.envelope.id.as_str();
                let projection = semio_plugin::artifact_app_child_projection_for_parent::<Actor>(root, &read, parent).expect("parent-bound real Store read projects");
                assert_eq!(projection.len(), <Actor as semio_plugin::ArtifactApp>::child_restore_projection(app.snapshot_ref()).unwrap().len());
                assert!(semio_plugin::artifact_app_child_projection_for_parent::<Actor>(root, &read, fixture["foreignParent"].as_str().unwrap()).is_err());
                let generation = root.cursor.generation(&root.wire);
                let revision = root.cursor.content_revision(&root.wire);
                let demand = semio_plugin::child_projection_paid_demand();
                let grant = semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
                let denied = semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes - 1, maximum_depth: demand.depth, ..Default::default() };
                let refused = run_original_effect(denied, |effect| app.child_projection_for_parent_paid(&read, parent, effect, &mut semio_framework_value::RetainedCloneProgress::default())).expect("original projection denial turn");
                assert_eq!(if refused.result.unwrap().is_none() { "pending" } else { "admitted" }, fixture["paidProjection"]["underfunded"].as_str().unwrap());
                let foreign = run_original_effect(grant, |effect| app.child_projection_for_parent_paid(&read, fixture["foreignParent"].as_str().unwrap(), effect, &mut semio_framework_value::RetainedCloneProgress::default())).expect("original foreign parent turn");
                assert_eq!(if foreign.result.is_err() { "refused" } else { "admitted" }, fixture["paidProjection"]["foreignParent"].as_str().unwrap());
                drop(foreign);
                {
                    let registry = protocol::SnapshotReadRegistryHandle::new();
                    assert!(registry.publish_authority(generation, revision));
                    let same_snapshot = root.snapshot_owner();
                    let lease = registry.try_issue(same_snapshot.clone()).unwrap();
                    let foreign_read = store::os_store::snapshot_read::SnapshotRead::new(same_snapshot, lease);
                    assert!(foreign_read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, root.snapshot_ref())));
                    let foreign = run_original_effect(grant, |effect| app.child_projection_for_parent_paid(&foreign_read, parent, effect, &mut semio_framework_value::RetainedCloneProgress::default())).expect("original foreign issuer turn");
                    assert_eq!(if foreign.result.is_err() { "refused" } else { "admitted" }, fixture["paidProjection"]["foreignIssuer"].as_str().unwrap());
                    drop(foreign);
                    let mut foreign_frame = semio_plugin::ChildRestoreProjection::empty_recipient();
                    let mut foreign_row = semio_plugin::InlineChildRowSlot::empty();
                    let foreign_query = run_original_effect(grant, |effect| app.child_row_for_parent_paid(&foreign_read, parent, 0, &mut foreign_frame, &mut foreign_row, effect, &mut semio_framework_value::RetainedCloneProgress::default())).expect("foreign scoped issuer turn");
                    assert_eq!(if foreign_query.result.is_err() { "refused" } else { "admitted" }, fixture["retainedSource"]["foreignIssuer"].as_str().unwrap());
                    assert!(foreign_frame.is_empty());
                    assert!(foreign_row.terminal_is_empty());
                    drop(foreign_read);
                    assert!(registry.terminal_is_empty());
                }
                let turn = run_original_effect(grant, |effect| app.child_projection_for_parent_paid(&read, parent, effect, &mut semio_framework_value::RetainedCloneProgress::default())).expect("original projection turn");
                let paid_projection = turn.result.unwrap().expect("funded typed projection");
                assert_eq!(fixture["paidProjection"]["equal"].as_str().unwrap(), "admitted");
                assert_eq!(paid_projection.len(), projection.len());
                for index in 0..projection.len() { assert_eq!(paid_projection.get(index), projection.get(index)); }
                drop(paid_projection);
                let row_grant = semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes + 4 * std::mem::size_of::<semio_plugin::InlineChildRow>() + 6 * 256, maximum_depth: demand.depth, ..Default::default() };
                let mut query_frame = semio_plugin::ChildRestoreProjection::empty_recipient();
                let mut query_row = semio_plugin::InlineChildRowSlot::empty();
                let pending = run_original_effect(denied, |effect| app.child_row_for_parent_paid(&read, parent, 0, &mut query_frame, &mut query_row, effect, &mut semio_framework_value::RetainedCloneProgress::default())).expect("original row denial");
                assert_eq!(pending.result.unwrap(), semio_plugin::ChildRowQueryStep::Pending);
                assert!(query_row.terminal_is_empty());
                let ready = run_original_effect(row_grant, |effect| app.child_row_for_parent_paid(&read, parent, 0, &mut query_frame, &mut query_row, effect, &mut semio_framework_value::RetainedCloneProgress::default())).expect("original row query");
                assert_eq!(ready.result.unwrap(), semio_plugin::ChildRowQueryStep::Ready);
                assert!(query_row.row().unwrap().matches_projection(&projection, 0));
                let unfunded_clear = semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_depth: 1, ..Default::default() };
                let refused_clear = run_original_effect(unfunded_clear, |effect| query_row.clear(effect)).expect("original row retirement denial");
                assert_eq!(refused_clear.result.unwrap().copied_items, 0);
                assert!(query_row.row().is_some());
                let clear = run_original_effect(row_grant, |effect| query_row.clear(effect)).expect("original row retirement");
                assert_eq!(clear.result.unwrap().copied_items, 1);
                assert!(query_row.terminal_is_empty());
                let end = run_original_effect(row_grant, |effect| app.child_row_for_parent_paid(&read, parent, projection.len(), &mut query_frame, &mut query_row, effect, &mut semio_framework_value::RetainedCloneProgress::default())).expect("original row end");
                assert_eq!(end.result.unwrap(), semio_plugin::ChildRowQueryStep::End);
                let invalid = run_original_effect(row_grant, |effect| app.child_row_for_parent_paid(&read, parent, projection.len() + 1, &mut query_frame, &mut query_row, effect, &mut semio_framework_value::RetainedCloneProgress::default())).expect("original row refusal");
                assert!(invalid.result.is_err());
                assert!(query_row.terminal_is_empty());
                {
                    use semio_framework_job::{OriginalSourceBinding, receive_original_retained_work, close_original_effect_step};
                    use semio_framework_value::{RetainedCloneProgress, RetirementDemand};
                    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
                    type Snapshot = <Actor as semio_plugin::ArtifactApp>::Snapshot;
                    let mut caller = OriginalWorkFixture::new();
                    let stock = OriginalWorkFixture::stock();
                    let (read, binding) = caller.turn(stock, |cx| {
                        let bytes = std::mem::size_of::<store::os_store::snapshot_read::SnapshotRead<Snapshot>>();
                        assert!(cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }));
                        let read = root.snapshot_read_original()?;
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                        cx.consume_fuel(1);
                        Ok((read, OriginalSourceBinding::borrow(cx)))
                    }).expect("paid Store read issuance");
                    let mut foreign_caller = OriginalWorkFixture::new();
                    let foreign_matches = foreign_caller.turn(stock, |cx| Ok(binding.matches(cx))).expect("foreign caller check");
                    assert_eq!(if foreign_matches { "admitted" } else { "refused" }, fixture["retainedSource"]["foreignCaller"].as_str().unwrap());
                    foreign_caller.finish();
                    let mut staging = semio_framework_value_snapshot_read::SnapshotReadSourceStaging::<Snapshot>::default();
                    staging.begin(read).unwrap_or_else(|_| panic!("original read enters staging"));
                    let mut source = None;
                    caller.turn(Default::default(), |cx| {
                        assert!(binding.matches(cx));
                        let grant = cx.retained_grant();
                        if let Some((turn, _)) = cx.with_original_effect(grant, |_, effect| staging.step(&mut source, effect))? {
                            assert_eq!(turn.work, 0);
                            receive_original_retained_work(cx, turn)?;
                        }
                        Ok(())
                    }).expect("underfunded source admission");
                    assert_eq!(if source.is_none() { "pending" } else { "admitted" }, fixture["retainedSource"]["underfunded"].as_str().unwrap());
                    assert!(staging.original_authority().is_some());
                    for _ in 0..256 {
                        if staging.terminal_is_empty() { break; }
                        caller.turn(stock, |cx| {
                            assert!(binding.matches(cx));
                            let grant = cx.retained_grant();
                            if let Some((turn, _)) = cx.with_original_effect(grant, |_, effect| staging.step(&mut source, effect))? {
                                receive_original_retained_work(cx, turn)?;
                            }
                            Ok(())
                        }).expect("paid read source admission");
                    }
                    assert!(staging.terminal_is_empty());
                    let sealed = source.as_ref().expect("funded source publication");
                    assert_eq!(sealed.try_borrow().is_ok(), fixture["retainedSource"]["published"].as_bool().unwrap());
                    let retained_read = sealed.original_authority().expect("source retains the original read");
                    let mut retained_frame = app.child_query_frame();
                    let mut unborn_row = semio_plugin::InlineChildRowSlot::empty();
                    let unborn = caller.turn(stock, |cx| app.child_row_with_owned_frame_paid(retained_read, parent, 0, &mut retained_frame, &mut unborn_row, cx));
                    assert_eq!(if unborn.is_err() { "refused" } else { "admitted" }, fixture["retainedSource"]["unbornFrame"].as_str().unwrap());
                    assert!(unborn_row.terminal_is_empty());
                    caller.turn(Default::default(), |cx| { app.admit_child_query_frame(cx, &mut retained_frame)?; Ok(()) }).expect("underfunded frame admission");
                    assert_eq!(!retained_frame.has_frame(), fixture["retainedSource"]["frameBirthDenied"].as_bool().unwrap());
                    let mut frame_ready = false;
                    for _ in 0..256 {
                        if frame_ready { break; }
                        caller.turn(stock, |cx| {
                            if app.admit_child_query_frame(cx, &mut retained_frame)? == semio_framework_job::OriginalConstructionStatus::Ready { frame_ready = retained_frame.reset_admission(cx)?; }
                            Ok(())
                        }).expect("paid frame admission");
                    }
                    assert!(frame_ready);
                    for _ in 0..256 {
                        if retained_frame.admission_is_empty() { break; }
                        caller.turn(stock, |cx| cx.with_original_retirement(|cx| { retained_frame.close_admission(cx)?; Ok(()) })).expect("frame construction retirement");
                    }
                    assert!(retained_frame.admission_is_empty());
                    let mut retained_row = semio_plugin::InlineChildRowSlot::empty();
                    let mut other_caller = OriginalWorkFixture::new();
                    let refused = other_caller.turn(stock, |cx| app.child_row_with_owned_frame_paid(retained_read, parent, 0, &mut retained_frame, &mut retained_row, cx));
                    assert_eq!(if refused.is_err() { "refused" } else { "admitted" }, fixture["retainedSource"]["foreignCaller"].as_str().unwrap());
                    assert!(retained_row.terminal_is_empty());
                    other_caller.finish();
                    let step = caller.turn(stock, |cx| {
                        assert!(binding.matches(cx));
                        Ok(app.child_row_with_owned_frame_paid(retained_read, parent, 0, &mut retained_frame, &mut retained_row, cx)?.expect("query effect"))
                    }).expect("query from admitted source");
                    assert_eq!(if step == semio_plugin::ChildRowQueryStep::Ready { "ready" } else { "other" }, fixture["retainedSource"]["row"].as_str().unwrap());
                    assert!(retained_row.row().unwrap().matches_projection(&projection, 0));

                    caller.turn(stock, |cx| {
                        let grant = cx.retained_grant();
                        let (turn, _) = cx.with_original_effect(grant, |_, effect| retained_row.clear(effect))?.expect("row close effect");
                        cx.consume_retained(turn.result?)?;
                        Ok(())
                    }).expect("paid row close");
                    assert!(retained_row.terminal_is_empty());
                    let mut partial_caller = OriginalWorkFixture::new();
                    let mut partial_owner = app.paged_child_query();
                    for _ in 0..3 { partial_caller.turn(stock, |cx| app.admit_paged_child_query_page(&mut partial_owner, cx)).expect("partial cancelled page admission"); }
                    partial_caller.cancel().cancel_now();
                    let mut partial_closed = false;
                    for _ in 0..256 { if partial_closed { break; } partial_caller.turn(stock, |cx|cx.with_original_retirement(|cx|{partial_closed=partial_owner.close(cx)?;Ok(())})).expect("cancelled partial owner close"); }
                    assert_eq!(partial_closed && partial_owner.terminal_is_empty(), fixture["pagedOwner"]["partialCancelledClosed"].as_bool().unwrap());
                    partial_caller.finish();
                    let paged_foreign_registry = protocol::SnapshotReadRegistryHandle::new();
                    assert!(paged_foreign_registry.publish_authority(generation, revision));
                    let paged_foreign_snapshot = root.snapshot_owner();
                    let paged_foreign_lease = paged_foreign_registry.try_issue(paged_foreign_snapshot.clone()).unwrap();
                    let paged_foreign_read = store::os_store::snapshot_read::SnapshotRead::new(paged_foreign_snapshot, paged_foreign_lease);
                    assert!(paged_foreign_read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, root.snapshot_ref())));
                    let mut paged = app.paged_child_query();
                    let denied_page = caller.turn(Default::default(), |cx| app.admit_paged_child_query_page(&mut paged, cx)).expect("underfunded page admission");
                    assert_eq!(if !denied_page { "pending" } else { "ready" }, fixture["pagedOwner"]["underfunded"].as_str().unwrap());
                    caller.turn(stock, |cx| app.admit_paged_child_query_page(&mut paged, cx)).expect("paged source binding");
                    let one_item = semio_framework_job::RetainedCloneGrant { maximum_items: 1, ..stock };
                    let item_starved = caller.turn(one_item, |cx| app.admit_paged_child_query_page(&mut paged, cx)).expect("item-starved page admission");
                    assert_eq!(if !item_starved { "pending" } else { "ready" }, fixture["pagedOwner"]["itemStarved"].as_str().unwrap());
                    for _ in 0..3 { caller.turn(stock, |cx| app.admit_paged_child_query_page(&mut paged, cx)).expect("partial page admission"); }
                    let partial = caller.turn(stock, |cx| app.child_row_with_paged_query_paid(retained_read, parent, 0, &mut paged, &mut retained_row, cx));
                    assert_eq!(if partial.is_err() { "refused" } else { "admitted" }, fixture["pagedOwner"]["partial"].as_str().unwrap());
                    let mut foreign_paged_caller = OriginalWorkFixture::new();
                    let foreign_page = foreign_paged_caller.turn(stock, |cx| app.admit_paged_child_query_page(&mut paged, cx));
                    assert_eq!(if foreign_page.is_err() { "refused" } else { "admitted" }, fixture["pagedOwner"]["foreignCaller"].as_str().unwrap());
                    foreign_paged_caller.finish();
                    let mut pages_ready = false;
                    for _ in 0..256 { if pages_ready { break; } pages_ready = caller.turn(stock, |cx| app.admit_paged_child_query_page(&mut paged, cx)).expect("paid page admission"); }
                    assert!(pages_ready);
                    let underfunded_bind = caller.turn(Default::default(), |cx| app.child_row_with_paged_query_paid(retained_read, parent, 0, &mut paged, &mut retained_row, cx)).expect("unfunded root binding");
                    assert_eq!(if underfunded_bind.is_none() { "pending" } else { "admitted" }, fixture["pagedOwner"]["rootBindUnderfunded"].as_str().unwrap());
                    let foreign_issuer = caller.turn(stock, |cx| app.child_row_with_paged_query_paid(&paged_foreign_read, parent, 0, &mut paged, &mut retained_row, cx));
                    assert_eq!(if foreign_issuer.is_err() { "refused" } else { "admitted" }, fixture["pagedOwner"]["foreignIssuer"].as_str().unwrap());
                    assert!(retained_row.terminal_is_empty());
                    let bind = caller.turn(stock, |cx| app.child_row_with_paged_query_paid(retained_read, parent, 0, &mut paged, &mut retained_row, cx)).expect("funded root binding");
                    assert_eq!(if bind.is_none() { "pending" } else { "admitted" }, fixture["pagedOwner"]["rootBindYield"].as_str().unwrap());
                    assert!(retained_row.terminal_is_empty());
                    let page_row = caller.turn(stock, |cx| app.child_row_with_paged_query_paid(retained_read, parent, 0, &mut paged, &mut retained_row, cx)).expect("paged actor query").expect("paged query effect");
                    assert_eq!(if page_row == semio_plugin::ChildRowQueryStep::Ready { "ready" } else { "other" }, fixture["pagedOwner"]["ready"].as_str().unwrap());
                    assert!(retained_row.row().unwrap().matches_projection(&projection, 0));
                    caller.turn(stock, |cx| { let grant=cx.retained_grant(); let (turn,_)=cx.with_original_effect(grant, |_,effect|retained_row.clear(effect))?.expect("paged row close"); cx.consume_retained(turn.result?)?; Ok(()) }).expect("paid paged row close");
                    let foreign_parent = caller.turn(stock, |cx| app.child_row_with_paged_query_paid(retained_read, fixture["foreignParent"].as_str().unwrap(), 0, &mut paged, &mut retained_row, cx));
                    assert_eq!(if foreign_parent.is_err() { "refused" } else { "admitted" }, fixture["pagedOwner"]["foreignParentAfterBind"].as_str().unwrap());
                    let foreign_again = caller.turn(stock, |cx| app.child_row_with_paged_query_paid(&paged_foreign_read, parent, 0, &mut paged, &mut retained_row, cx));
                    assert_eq!(if foreign_again.is_err() { "refused" } else { "admitted" }, fixture["pagedOwner"]["foreignIssuerAfterBind"].as_str().unwrap());
                    assert!(retained_row.terminal_is_empty());
                    let mut interrupted_caller = OriginalWorkFixture::new();
                    let mut interrupted_root = app.root_read_owner();
                    for _ in 0..3 { interrupted_caller.turn(stock, |cx| app.admit_owned_root_read(parent, &mut interrupted_root, cx)).expect("partial root read admission"); }
                    assert!(!interrupted_root.is_ready());
                    let mut partial_staging_copied = false;
                    for _ in 0..256 {
                        let (copied, ready) = interrupted_caller.turn(stock, |cx| {
                            let before = cx.retained_progress().copied_bytes;
                            let ready = app.admit_owned_root_read(parent, &mut interrupted_root, cx)?;
                            Ok((cx.retained_progress().copied_bytes.checked_sub(before).expect("staging copy receipt is cumulative"), ready))
                        }).expect("funded partial staging");
                        if !ready && copied > 2 * std::mem::size_of::<bool>() { partial_staging_copied = true; break; }
                        assert!(!ready, "root read sealed before a partial staging copy could be observed");
                    }
                    assert_eq!(partial_staging_copied, fixture["ownedRootRead"]["partialStagingCopied"].as_bool().unwrap());
                    assert!(!interrupted_root.is_ready());
                    interrupted_caller.cancel().cancel_now();
                    for _ in 0..10000 { if interrupted_root.terminal_is_empty() { break; } interrupted_caller.turn(stock, |cx| cx.with_original_retirement(|cx| { interrupted_root.close(cx)?; Ok(()) })).expect("partial root read retirement"); }
                    assert_eq!(interrupted_root.terminal_is_empty(), fixture["ownedRootRead"]["partialCancelledClosed"].as_bool().unwrap());
                    interrupted_caller.finish();
                    let mut owned_caller = OriginalWorkFixture::new();
                    let mut owned_root = app.root_read_owner();
                    let denied = owned_caller.turn(Default::default(), |cx| app.admit_owned_root_read(parent, &mut owned_root, cx)).expect("unfunded root read admission");
                    assert_eq!(if denied { "admitted" } else { "pending" }, fixture["ownedRootRead"]["underfunded"].as_str().unwrap());
                    for _ in 0..512 { if owned_root.is_ready() { break; } owned_caller.turn(stock, |cx| app.admit_owned_root_read(parent, &mut owned_root, cx)).expect("owned root read admission"); }
                    assert_eq!(owned_root.is_ready(), fixture["ownedRootRead"]["ready"].as_bool().unwrap());
                    let foreign_parent = owned_caller.turn(stock, |cx| app.admit_owned_root_read(fixture["foreignParent"].as_str().unwrap(), &mut owned_root, cx));
                    assert_eq!(if foreign_parent.is_err() { "refused" } else { "admitted" }, fixture["ownedRootRead"]["foreignParent"].as_str().unwrap());
                    let mut other = OriginalWorkFixture::new();
                    let refused = other.turn(stock, |cx| app.admit_owned_root_read(parent, &mut owned_root, cx));
                    assert_eq!(if refused.is_err() { "refused" } else { "admitted" }, fixture["ownedRootRead"]["foreignCaller"].as_str().unwrap());
                    other.finish();
                    let mut owned_query = app.paged_child_query();
                    let mut pages_ready = false;
                    for _ in 0..256 { if pages_ready { break; } pages_ready = owned_caller.turn(stock, |cx| app.admit_paged_child_query_page(&mut owned_query, cx)).expect("owned read query pages"); }
                    assert!(pages_ready);
                    let mut owned_row = semio_plugin::InlineChildRowSlot::empty();
                    let first = owned_caller.turn(stock, |cx| app.child_row_with_owned_root_read_paid(&owned_root, parent, 0, &mut owned_query, &mut owned_row, cx)).expect("owned read root binding");
                    assert!(first.is_none());
                    let row = owned_caller.turn(stock, |cx| app.child_row_with_owned_root_read_paid(&owned_root, parent, 0, &mut owned_query, &mut owned_row, cx)).expect("owned read row").expect("owned read row effect");
                    assert_eq!(if row == semio_plugin::ChildRowQueryStep::Ready { "ready" } else { "other" }, fixture["ownedRootRead"]["row"].as_str().unwrap());
                    assert!(owned_row.row().unwrap().matches_projection(&projection, 0));
                    let (mut owned_root, mut owned_query) = (owned_root, owned_query);
                    owned_caller.turn(stock, |cx| { let grant=cx.retained_grant(); let (turn,_)=cx.with_original_effect(grant, |_,effect|owned_row.clear(effect))?.expect("owned row close"); cx.consume_retained(turn.result?)?; Ok(()) }).expect("paid owned row close");
                    for _ in 0..256 { if owned_query.terminal_is_empty() { break; } owned_caller.turn(stock, |cx| cx.with_original_retirement(|cx| { owned_query.close(cx)?; Ok(()) })).expect("owned query retirement"); }
                    assert_eq!(owned_query.terminal_is_empty(), fixture["ownedRootRead"]["queryClosed"].as_bool().unwrap());
                    drop(owned_query);
                    owned_caller.cancel().cancel_now();
                    let closed = owned_caller.turn(Default::default(), |cx| cx.with_original_retirement(|cx| owned_root.close(cx))).expect("unfunded owned read close");
                    assert_eq!(if closed { "closed" } else { "pending" }, fixture["ownedRootRead"]["closeUnderfunded"].as_str().unwrap());
                    for _ in 0..10000 { if owned_root.terminal_is_empty() { break; } owned_caller.turn(stock, |cx| cx.with_original_retirement(|cx| { owned_root.close(cx)?; Ok(()) })).expect("cancelled owned read retirement"); }
                    assert_eq!(owned_root.terminal_is_empty(), fixture["ownedRootRead"]["cancelledClosed"].as_bool().unwrap());
                    owned_caller.finish();
                    let mut partial_member_caller = OriginalWorkFixture::new();
                    let mut partial_member = app.member_read_birth();
                    partial_member_caller.turn(stock, |cx| partial_member.admit(cx)).expect("partial member birth");
                    assert!(!partial_member.admission_is_empty());
                    partial_member_caller.cancel().cancel_now();
                    for _ in 0..1024 {
                        if partial_member.terminal_is_empty() { break; }
                        partial_member_caller.turn(stock, |cx| cx.with_original_retirement(|cx| { partial_member.close(cx)?; Ok(()) })).expect("partial member birth retirement");
                    }
                    assert_eq!(partial_member.terminal_is_empty(), fixture["memberRead"]["partialBirthClosed"].as_bool().unwrap());
                    partial_member_caller.finish();
                    let mut member_caller = OriginalWorkFixture::new();
                    let mut member = app.member_read_birth();
                    let denied = member_caller.turn(Default::default(), |cx| member.admit(cx)).expect("unfunded member birth");
                    assert_eq!(if denied == semio_framework_job::OriginalConstructionStatus::Pending { "pending" } else { "admitted" }, fixture["memberRead"]["underfunded"].as_str().unwrap());
                    for _ in 0..1024 { if member.is_ready() { break; } member_caller.turn(stock, |cx| member.admit(cx)).expect("paid member birth"); }
                    assert_eq!(member.is_ready(), fixture["memberRead"]["birthReady"].as_bool().unwrap());
                    for _ in 0..1024 { if member.admission_is_empty() { break; } member_caller.turn(stock, |cx| { if member.reset_admission(cx)? { member.close_admission(cx)?; } Ok(()) }).expect("settled member birth"); }
                    assert_eq!(member.admission_is_empty(), fixture["memberRead"]["birthSettled"].as_bool().unwrap());
                    let mut selected = None;
                    for _ in 0..1024 {
                        if selected.is_some() { break; }
                        selected = member_caller.turn(stock, |cx| app.advance_member_read(parent, 0, member.member_mut(cx)?, cx)).expect("paid mounted member read");
                    }
                    assert_eq!(if selected == Some(semio_plugin::ChildRowQueryStep::Ready) { "ready" } else { "other" }, fixture["memberRead"]["row"].as_str().unwrap());
                    member_caller.turn(stock, |cx| { assert!(app.member_read_row(parent, 0, member.member_mut(cx)?, cx)?.unwrap().matches_projection(&projection, 0)); Ok(()) }).expect("original row borrow");
                    assert_eq!(if member_caller.turn(stock, |cx| app.member_read_row(parent, 1, member.member_mut(cx)?, cx).map(|_| ())).is_err() { "refused" } else { "admitted" }, fixture["memberRead"]["foreignIndex"].as_str().unwrap());
                    assert_eq!(if member_caller.turn(stock, |cx| app.member_read_row(fixture["foreignParent"].as_str().unwrap(), 0, member.member_mut(cx)?, cx).map(|_| ())).is_err() { "refused" } else { "admitted" }, fixture["memberRead"]["foreignParent"].as_str().unwrap());
                    let mut foreign_member_caller = OriginalWorkFixture::new();
                    assert_eq!(if foreign_member_caller.turn(stock, |cx| member.member_mut(cx).map(|_| ())).is_err() { "refused" } else { "admitted" }, fixture["memberRead"]["foreignCaller"].as_str().unwrap());
                    foreign_member_caller.finish();
                    member_caller.cancel().cancel_now();
                    let closed = member_caller.turn(Default::default(), |cx| cx.with_original_retirement(|cx| member.close(cx))).expect("unfunded member retirement");
                    assert_eq!(if closed { "closed" } else { "pending" }, fixture["memberRead"]["closeUnderfunded"].as_str().unwrap());
                    for _ in 0..10000 {
                        if member.terminal_is_empty() { break; }
                        member_caller.turn(stock, |cx| cx.with_original_retirement(|cx| { member.close(cx)?; Ok(()) })).expect("paid member retirement");
                    }
                    assert_eq!(member.terminal_is_empty(), fixture["memberRead"]["cancelledClosed"].as_bool().unwrap());
                    member_caller.finish();
                    caller.cancel().cancel_now();
                    let paged_cancelled = caller.turn(stock, |cx| app.child_row_with_paged_query_paid(retained_read, parent, 0, &mut paged, &mut retained_row, cx)).expect("cancelled paged query");
                    assert_eq!(if paged_cancelled.is_none() { "pending" } else { "admitted" }, fixture["pagedOwner"]["cancelled"].as_str().unwrap());
                    let mut pages_closed = false;
                    for _ in 0..256 { if pages_closed { break; } caller.turn(stock, |cx|cx.with_original_retirement(|cx|{pages_closed=paged.close(cx)?;Ok(())})).expect("paid paged query close"); }
                    assert_eq!(pages_closed && paged.terminal_is_empty(), fixture["pagedOwner"]["closed"].as_bool().unwrap());
                    drop(paged);
                    drop(paged_foreign_read);
                    assert!(paged_foreign_registry.terminal_is_empty());
                    let cancelled = caller.turn(stock, |cx| app.child_row_with_owned_frame_paid(retained_read, parent, 0, &mut retained_frame, &mut retained_row, cx)).expect("cancelled query turn");
                    assert_eq!(if cancelled.is_none() { "pending" } else { "admitted" }, fixture["retainedSource"]["cancelled"].as_str().unwrap());
                    assert!(retained_row.terminal_is_empty());
                    let denied_close = caller.turn(Default::default(), |cx| cx.with_original_retirement(|cx| retained_frame.close(cx))).expect("underfunded frame close");
                    assert_eq!(!denied_close && !retained_frame.terminal_is_empty(), fixture["retainedSource"]["frameCloseDenied"].as_bool().unwrap());
                    let mut frame_closed = false;
                    for _ in 0..256 {
                        if frame_closed { break; }
                        caller.turn(stock, |cx| cx.with_original_retirement(|cx| { frame_closed = retained_frame.close(cx)?; Ok(()) })).expect("paid frame retirement");
                    }
                    assert_eq!(frame_closed && retained_frame.terminal_is_empty(), fixture["retainedSource"]["frameClosed"].as_bool().unwrap());
                    drop(retained_frame);
                    let mut sealed = source.take().unwrap();
                    for _ in 0..10000 {
                        if sealed.terminal_is_empty() { break; }
                        caller.turn(stock, |cx| cx.with_original_retirement(|cx| {
                            assert!(binding.matches(cx));
                            let demand = sealed.next_close_demand(cx.retained_grant().maximum_copy_bytes)?;
                            close_original_effect_step(cx, demand, |effect| sealed.close_step(effect.grant().maximum_copy_bytes, effect))?;
                            Ok(())
                        })).expect("paid source retirement");
                    }
                    assert_eq!(sealed.terminal_is_empty(), fixture["retainedSource"]["closed"].as_bool().unwrap());
                    caller.finish();
                }
                let mut recipient = semio_plugin::InlineChildRowRecipient::new(projection.cursor());
                let demand = recipient.next_demand().expect("CAD has a first pane row");
                let denied = semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes - 1, maximum_depth: demand.depth, ..Default::default() };
                let paid = semio_framework_job::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
                let turn = run_original_effect(denied, |effect| recipient.receive(effect)).expect("original denied turn");
                assert_eq!(turn.work, 0);
                assert!(recipient.row().is_none());
                let turn = run_original_effect(paid, |effect| recipient.receive(effect)).expect("original funded turn");
                assert_eq!(turn.result.unwrap().progress().copied_items, 1);
                let row = recipient.row().expect("paid row remains owned");
                assert_eq!(semio_plugin::artifact_app_child_row_matches_for_parent::<Actor>(root, &read, parent, generation, revision, 0, row).unwrap(), fixture["handoff"]["same"].as_bool().unwrap());
                assert_eq!(semio_plugin::artifact_app_child_row_matches_for_parent::<Actor>(root, &read, fixture["foreignParent"].as_str().unwrap(), generation, revision, 0, row).is_err(), fixture["handoff"]["foreignParent"] == "refused");
                assert_eq!(semio_plugin::artifact_app_child_row_matches_for_parent::<Actor>(root, &read, parent, generation + 1, revision, 0, row).is_err(), fixture["handoff"]["staleGeneration"] == "refused");
                assert_eq!(semio_plugin::artifact_app_child_row_matches_for_parent::<Actor>(root, &read, parent, generation, revision, projection.len(), row).unwrap(), fixture["handoff"]["foreignIndex"].as_bool().unwrap());
                let turn = run_original_effect(paid, |effect| recipient.clear(effect)).expect("original paid clear");
                assert_eq!(turn.result.unwrap().copied_items, 1);
                assert!(recipient.terminal_is_empty());
                drop(recipient);
                drop(projection);
                drop(read);
            }
            let projection = <Actor as semio_plugin::ArtifactApp>::child_restore_projection(app.snapshot_ref()).expect("the real actor projects its loaded parent");
            for pane in CadPaneId::all() {
                let Some(child) = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(app.snapshot_ref(), pane) else { continue };
                let slot = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model_slot(pane);
                let (_, row) = (0..projection.len()).filter_map(|index| projection.get(index)).find(|(name, row)| *name == slot && row.child_id == child.child_id.as_str()).expect("actor projection carries the exact pane edge");
                assert_eq!(row.artifact_id, child.target.artifact_id.as_str());
                assert_eq!(row.artifact_kind, child.target.dialect.artifact_kind.as_str());
                assert_eq!(row.standard, child.target.dialect.standard.as_str());
                assert_eq!(row.subset, child.target.dialect.subset.as_str());
            }
            let value = |key: &str| fixture[key].as_str().unwrap();
            let mut distinct = live.clone();
            let child = distinct.shape_model.as_mut().expect("shape pane child");
            child.child_id = value("child").into();
            child.target.artifact_id = value("artifact").into();
            let projection = <Actor as semio_plugin::ArtifactApp>::child_restore_projection(&distinct).expect("actor projects distinct logical and target ids");
            let (_, row) = (0..projection.len()).filter_map(|index| projection.get(index)).find(|(slot, row)| *slot == value("slot") && row.child_id == value("child")).expect("distinct edge is present");
            assert_eq!((row.artifact_id, row.artifact_kind, row.standard, row.subset), (value("artifact"), value("kind"), value("standard"), value("subset")));
            assert!(projection.admit_complete((0..projection.len()).map(|index| projection.get(index).unwrap())).is_ok());
            assert!(projection.admit_complete((0..projection.len()).map(|index| {
                let (slot, mut fields) = projection.get(index).unwrap();
                if slot == value("slot") { fields.artifact_id = value("foreignArtifact"); }
                (slot, fields)
            })).is_err());
            assert!(projection.admit_complete((0..projection.len()).map(|index| {
                let (slot, mut fields) = projection.get(index).unwrap();
                if slot == value("slot") { fields.subset = value("foreignSubset"); }
                (slot, fields)
            })).is_err());
        }
        for pane in CadPaneId::all() {
            let Some(child) = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(&live, pane) else { continue };
            assert!(app.child_store(semio_s_artifact_cad_cad_model::snapshot::cad_pane_model_slot(pane), &child.child_id).await.is_some(), "{example_id:?}: the genesis-derived {pane:?} model member is live after the load");
            let genesis = semio_s_artifact_cad_cad_play::cad_bundled_pane_scene(&child.child_id).unwrap_or_else(|| panic!("{example_id:?}: the loaded {pane:?} pane names a genesis scene"));
            let objects = pane_objects(&app, pane).await;
            assert_eq!(objects, semio_s_artifact_cad_cad_model::snapshot::cad_scene_pane_objects(&genesis, pane), "{example_id:?}: the loaded {pane:?} pane's child holds its genesis objects exactly");
            assert_eq!(objects.is_empty(), example_id.is_empty(), "{example_id:?}: only the empty document loads empty panes ({pane:?})");
        }
        close_registered_fixture_app(&mut app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
    }
}


#[semio_framework_async_macros::async_test]
async fn typed_spatial_archive_load_publishes_the_original_model_and_topology_children() {
    use semio_s_artifact_cad_cad_io::spatial::{decode_modelspace, modelspace_archive};
    use semio_s_artifact_cad_cad_model::{geometry::objects_from_model_snapshot, snapshot::cad_pane_model_slot};
    use protocol::os_store::SpaceMember;

    let fixture = include_str!("../../../../🚪️io/🗺️spatial/🧪️tests/🧫️fixtures/🔣️.json");
    let value = semio_framework_pack_json::from_json_str(fixture, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let input = decode_modelspace(&value).unwrap();
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut app = new_registered_app(policy, &mut identity).await;
    app.bind_instance_id(7).await;

    let archive = {
        let store = &*app.stores.store;
        let parent = store.artifact_ref().expect("mounted CAD artifact identity");
        let owner = store.log.envelope().owner.as_ref();
        modelspace_archive(&input, &parent, owner).expect("exact archived spatial members")
    };
    assert_eq!(archive.members.len(), input.models.len() + input.breps.len());
    admit_document_archive_load(&mut app, 104, archive, scope.cx()).expect("spatial archive admission");
    settle_document_archive_load(&mut app, 104, &mut identity, scope.cx()).await.expect("spatial archive reaches Ready");

    for member in &input.models {
        assert!(app.child_store(cad_pane_model_slot(member.pane), &member.child_id).await.is_some());
        assert_eq!(pane_objects(&app, member.pane).await, objects_from_model_snapshot(&member.model));
    }
    for member in &input.breps {
        assert!(app.child_store("breps", &member.child_id).await.is_some());
    }
    close_registered_fixture_app(&mut app, policy, scope.cx()).expect("original caller paid app close");
}

/// 🛂️ An example id the app does not ship is refused by name — never a silent no-op that leaves the
/// previous document standing while the shell's picker claims the switch happened.
#[test]
fn an_unknown_example_is_refused_by_name() {
    let Err(fault) = drive_result(&CadPlayApp, &forest_play_scene(), "setActiveExample", Some(json!({ "exampleId": "not-an-example" })), &CadConfig::default()) else { panic!("an unknown example must be refused") };
    assert!(fault.message.starts_with("cad.example.unknown"), "{fault:?}");
}

#[test]
fn retained_command_factories_keep_event_sourced_publication_contracts() {
    assert!(<CadPlayApp as ArtifactEditor>::build_artifact_store_one_item_preparation_factory().is_some());
    assert!(<CadPlayApp as ArtifactEditor>::build_config_store_one_item_preparation_factory().is_some());
    let factory = CadRetainedCommandJobFactory::new("s.cad.cad@1/*#editor");
    let expected_keys = CAD_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new("s.cad.cad@1/*#editor", *tool_id)).collect::<Vec<_>>();
    assert_eq!(ToolJobFactory::keys(&factory), expected_keys);
    assert_eq!(ToolJobFactory::payload_schema_id(&factory), CAD_RETAINED_COMMAND_SCHEMA);
    assert_eq!(ToolJobFactory::classification(&factory), InteractiveJobClassification::Migrated);
    assert_eq!(<CadRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS, CAD_RETAINED_PUBLICATION_CONTRACTS);
    assert_eq!(<CadPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().len(), CAD_RETAINED_TOOL_IDS.len());
}

#[semio_framework_async_macros::async_test]
async fn retained_cad_presence_close_empty_lanes_have_exact_owners() {
    let fixture: Value = semio_framework_pack_json::parse(std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/🧪️tests/🧫️fixtures/♻️retirement/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/🧪️tests/🧫️fixtures/♻️retirement/🔣️.json").leak(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let maximum_items = fixture["grant"]["maximumItems"].as_u64().unwrap() as usize;
    let maximum_bytes = fixture["grant"]["maximumBytes"].as_u64().unwrap() as usize;
    let envelope = store::os_store::document_materialize::create_document_envelope::<NoDraft, NoDraftMutation>("draft.empty", "cad-draft-close", NoDraft::default(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut draft = store::DraftStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();
    let birth = <CadPlayApp as ArtifactEditor>::draft_store_owners_source_demands().expect("CAD draft owner source quote");
    let owners = store::os_store::document_store_owners::fund_document_store_owners(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: birth.capacity_bytes, depth: birth.depth.max(1) }, |grant| <CadPlayApp as ArtifactEditor>::build_draft_store_owners(grant).expect("CAD publishes a draft owner catalog")).expect("CAD draft owners are funded by their own quote");
    draft.install_document_store_owners_exact(owners).unwrap_or_else(|(error, _)| panic!("CAD draft store refused its exact owner catalog: {error}"));
    let quoted = |demand: semio_framework_value::RetirementDemand, items: usize| semio_framework_value::RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: demand.copy_bytes.max(maximum_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
    let mut disposer = <CadPlayApp as ArtifactEditor>::build_draft_store_disposer().unwrap();
    for turn in 0..100_000 {
        let grant = quoted(disposer.retirement_demands(&draft, maximum_bytes).expect("CAD draft store close quote"), maximum_items);
        match crate::run_original_effect(grant, |effect| disposer.close_step(&mut draft, effect)).expect("funded fixture effect").unwrap() {
            semio_plugin::PluginLifecycleStep::Progress(progress) => assert!(progress.copied_items <= maximum_items && progress.released_bytes <= grant.maximum_release_bytes),
            semio_plugin::PluginLifecycleStep::Blocked { reason } => panic!("empty CAD draft close blocked: {reason}"),
            semio_plugin::PluginLifecycleStep::AwaitingInput { reason } => panic!("fresh CAD fixture unexpectedly awaits external input: {reason}"),
            semio_plugin::PluginLifecycleStep::Complete(_) => break,
        }
        assert!(turn < 99_999);
    }
    assert!(disposer.terminal_is_empty(&draft));
    let mut transient = store::TransientStore::new(semio_plugin::NoTransient::default());
    let mut disposer = <CadPlayApp as ArtifactEditor>::build_transient_store_disposer().unwrap();
    let demand = disposer.retirement_demands(&transient, maximum_bytes).expect("CAD transient store close quote");
    assert_eq!(crate::run_original_effect(quoted(demand, 0), |effect| disposer.close_step(&mut transient, effect)).expect("funded fixture effect").unwrap(), semio_plugin::PluginLifecycleStep::Progress(Default::default()));
    for turn in 0..100_000 {
        let grant = quoted(disposer.retirement_demands(&transient, maximum_bytes).expect("CAD transient store close quote"), maximum_items);
        if matches!(crate::run_original_effect(grant, |effect| disposer.close_step(&mut transient, effect)).expect("funded fixture effect").unwrap(), semio_plugin::PluginLifecycleStep::Complete(_)) {
            break;
        }
        assert!(turn < 99_999);
    }
    assert!(disposer.terminal_is_empty(&transient));
}

#[semio_framework_async_macros::async_test]
async fn retained_factory_proofs_activate_the_real_cad_manifest_and_close_under_the_production_grant() {
    let fixture: Value = semio_framework_pack_json::parse(std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json").leak(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("CAD activation fixture");
    let activation = &fixture["activation"];
    let controller = activation["controller"].as_str().expect("controller");
    let bus = semio_framework::ActionBus::new();
    let definition = create_cad_app();
    let host_route = fixture["routes"].as_array().unwrap().iter().find(|route| route["id"] == "setContributions").unwrap();
    assert_eq!(host_route["disposition"], "migrated");
    let host_command = definition.commands.iter().find(|command| command.id == host_route["id"].as_str().unwrap()).expect("host command declaration");
    assert_eq!(host_command.semantics.execution.interactive_job, InteractiveJobClassification::Migrated);
    let registry = AppActionRegistry::from_definition(&definition);
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::VcsArtifactApp::<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>::with_registry_on_bus(EditorApp::<CadPlayApp>::default(), registry, bus.clone(), semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("the reference snapshot births");
    settle_store_constructor(&mut app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT);
    assert_eq!(app.app_id().await, controller);
    assert_eq!(<CadPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().len(), activation["proofRows"].as_u64().expect("proof rows") as usize);
    let mut admitted = std::collections::BTreeSet::new();
    for tool_id in CAD_RETAINED_TOOL_IDS {
        let admission = bus.admit_exact_wire(controller, *tool_id, CAD_RETAINED_COMMAND_SCHEMA, &[]).expect("real CAD factory is live before proof validation");
        assert_eq!(admission.factory_type_id, std::any::TypeId::of::<CadRetainedCommandJobFactory>());
        assert_eq!(admission.factory_type_name, std::any::type_name::<CadRetainedCommandJobFactory>());
        assert!(admitted.insert(*tool_id));
    }
    assert!(admitted.contains(activation["injectedTool"].as_str().expect("injected tool")));
    close_registered_fixture_app(&mut app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
    assert!(app.close_terminal_is_empty(), "the real mounted CAD owner must reach its empty terminal shell");
}

#[test]
fn retained_config_store_preparation_is_bounded_exact_and_reversible() {
    let base = CadConfig::default();
    let mut next = base.clone();
    next.selected_node_ids.push("node-retained".into());
    let mutation = CadConfigMutation::Set(SetEdit { config: Box::new(next.clone()) });
    let footprint = admit_cad_config_mutation(&mutation).expect("bounded CAD config mutation");
    let (post, inverse) = prepare_cad_config(&base, &mutation).expect("exact CAD config preparation");
    assert_eq!(post, next);
    assert_eq!(inverse, vec![CadConfigMutation::Set(SetEdit { config: Box::new(base.clone()) })]);
    assert_eq!(footprint.work_items, 1 + inverse.len(), "config footprint must cover forward + inverse rows");
    assert_eq!(footprint, store::os_store::one_item::ArtifactStoreOneItemFootprint::for_leaf(&mutation, footprint.retained_bytes));
    let oversized = CadConfigMutation::SetContributions(SetContributionsEdit { json: "x".repeat(CAD_CONFIG_STORE_MAXIMUM_BYTES + 1) });
    assert!(admit_cad_config_mutation(&oversized).is_err());
}

/// 🧺️ The one-invertible-item declaration (`admit_cad_artifact_mutation`) is only exact while every
/// `CadMutation` inverts to at most one row against the forest document.
#[test]
fn every_cad_mutation_inverse_fits_the_one_invertible_item_footprint() {
    let base = forest_play_scene();
    let history = empty_history();
    let doc = ArtifactView::new(&base, &history);
    let config = CadConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let io_commands = ["importCadFile", "saveSelected", "saveInPlay", "saveCurrent", "loadRawRequest", "setActiveExample"];
    for command in every_command().into_iter().filter(|command| !io_commands.contains(&command.command_id())) {
        let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), None, CadWorldWindowTransient::default());
        let Ok(emit) = command.dispatch(&doc, &cfg, &mut ctx) else { continue };
        for mutation in &emit.artifact_mutations {
            let inverse = <CadMutation as protocol::ColdMutation<CadSnapshot>>::inverse(mutation, &base).expect("valid retained mutation inverse fixture");
            assert!(inverse.len() <= 1, "{} inverts to {} rows; the artifact lane declares one invertible item", command.command_id(), inverse.len());
        }
    }
}

#[test]
fn retained_artifact_store_preparation_is_bounded_exact_and_reversible() {
    let base = empty_cad_snapshot();
    let node = CadNode { id: "node-retained".into(), label: "Retained".into(), kind: "group".into() };
    let mutation = CadMutation::CreateNode(semio_s_artifact_cad_cad_mut_nodes::create_node::CreateNode { node: node.clone() , index: None });
    let footprint = admit_cad_artifact_mutation(&mutation).expect("bounded CAD Artifact mutation");
    let (post, inverse) = prepare_cad_artifact(&base, &mutation).expect("exact CAD Artifact preparation");
    assert_eq!(post.nodes, vec![node]);
    assert_eq!(footprint.work_items, 1 + inverse.len(), "artifact footprint must cover forward + inverse rows");
    assert_eq!(footprint, store::os_store::one_item::ArtifactStoreOneItemFootprint::for_leaf(&mutation, footprint.retained_bytes));
    let mut restored = post;
    for operation in inverse {
        let outcome = <CadMutation as protocol::ColdMutation<CadSnapshot>>::diff(&operation, &restored);
        restored = protocol::apply_diff_cold(outcome.diff(), &restored).expect("exact inverse");
    }
    assert_eq!(restored, base);
}

#[test]
fn retained_route_fixture_matches_the_exact_owner_manifest_and_laws() {
    let fixture: Value = semio_framework_pack_json::parse(std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json").leak(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("CAD retained route fixture");
    let routes = fixture.get("routes").and_then(Value::as_array).expect("route array");
    let route_ids = routes.iter().map(|route| route.get("id").and_then(Value::as_str).expect("route id")).collect::<std::collections::BTreeSet<_>>();
    let command_ids = every_command().iter().map(CadCommand::command_id).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(routes.len(), command_ids.len());
    assert_eq!(route_ids, command_ids);
    assert_eq!(fixture.get("admittedRoutes"), Some(&Value::Array(CAD_RETAINED_TOOL_IDS.iter().map(|id| Value::from(*id)).collect())));
    assert_eq!(fixture.get("childEditRoutes"), Some(&Value::Array(semio_s_artifact_cad_cad_editor::testing::CAD_RETAINED_CHILD_EDIT_TOOL_IDS.iter().map(|id| Value::from(*id)).collect())));
    assert_eq!(fixture.get("ownChildRoutes"), Some(&json!(["addObject", "importCadFile"])));
    assert_eq!(fixture.pointer("/limits/closePageBytes").and_then(Value::as_u64), Some(semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES as u64));
    assert_eq!(fixture.get("laws"), Some(&json!(["ownerLocal", "progress", "cancel", "freshness", "ackBeforeClose", "incrementalClose", "terminalEmpty"])));
    assert!(routes.iter().all(|route| {
        let id = route.get("id").and_then(Value::as_str);
        let disposition = route.get("disposition").and_then(Value::as_str);
        let blocker = route.get("blocker").and_then(Value::as_str);
        if id.is_some_and(|id| CAD_RETAINED_TOOL_IDS.contains(&id)) {
            disposition == Some("migrated") && blocker == Some("none")
        } else {
            disposition == Some("batchOnlyPendingRewrite") && blocker.is_some_and(|blocker| blocker != "none")
        }
    }));
    let manifest = create_cad_app();
    for tool_id in CAD_RETAINED_TOOL_IDS {
        let mut declarations = 0;
        for commands in std::iter::once(&manifest.commands).chain(manifest.modes.iter().map(|mode| &mode.commands)) {
            let matches = commands.iter().filter(|command| command.id == *tool_id).collect::<Vec<_>>();
            if matches.is_empty() {
                continue;
            }
            assert_eq!(matches.len(), 1, "{tool_id} requires exactly one declaration per command scope");
            assert_eq!(matches[0].semantics.execution.interactive_job, InteractiveJobClassification::Migrated, "{tool_id}");
            declarations += 1;
        }
        for window in &manifest.window_kinds {
            let actions = semio_framework::window_kind_actions(&manifest, window).into_iter().filter(|action| action.id == *tool_id).collect::<Vec<_>>();
            if actions.is_empty() {
                continue;
            }
            assert_eq!(actions.len(), 1, "{tool_id} requires exactly one declaration per window scope");
            assert_eq!(actions[0].semantics.execution.interactive_job, InteractiveJobClassification::Migrated, "{tool_id}");
            declarations += 1;
        }
        assert!(declarations > 0, "{tool_id} requires a manifest command or window declaration");
    }
    assert_eq!(manifest.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&manifest, window)).find(|action| action.id == SET_ACTIVE_UTILITY_ACTION_ID).map(|action| action.semantics.execution.interactive_job), Some(InteractiveJobClassification::Migrated));
    assert!(manifest.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&manifest, window)).filter(|action| route_ids.contains(action.id.as_str())).all(|action| {
        let expected = if CAD_RETAINED_TOOL_IDS.contains(&action.id.as_str()) { InteractiveJobClassification::Migrated } else { InteractiveJobClassification::BatchOnlyPendingRewrite };
        action.semantics.execution.interactive_job == expected
    }));
}

/// ⚖️ LAW: the one-action spot check above is not enough — this is the framework's own harness,
/// which walks EVERY action this app's window kinds render, stages each one's declared args the way
/// the host does, and skips the framework-injected ids. It is what catches the next
/// `setActiveExample`: chrome that declares an action no command row backs.
#[semio_framework_async_macros::async_test]
async fn every_rendered_action_bridges_through_the_framework_harness() {
    assert_declared_actions_bridge_to_commands().await;
}

/// ⚖️ Text and binary are two projections of the same command, and every printed line starts with
/// that row's wire keyword — the guard that a command decomposition cannot silently rename a row.
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_text_and_binary_under_its_own_wire_keyword() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
        let printed = protocol::OpText::print_op(&command);
        let keyword = printed.split_whitespace().next().unwrap_or_default().to_string();
        assert!(!keyword.is_empty(), "a command must print a leading wire keyword: {printed:?}");
        let decoded = <CadCommand as protocol::OpText>::parse_op(&printed).expect("re-parse");
        assert_eq!(decoded, command, "printed line must re-parse to the same command: {printed:?}");
    }
}

/// 🪆️ LAW: every route that publishes on the Child lane runs a work that qualifies its existing children: the one child-edit work, `addObject`'s own work or the import work.
#[test]
fn every_child_lane_route_runs_a_qualifying_work() {
    let mut child_lane: Vec<&str> = CAD_RETAINED_PUBLICATION_CONTRACTS.iter().filter(|contract| contract.lanes.contains(&ArtifactToolPublicationLane::Child)).map(|contract| contract.tool_id).collect();
    child_lane.sort_unstable();
    let mut qualified: Vec<&str> = semio_s_artifact_cad_cad_editor::testing::CAD_RETAINED_CHILD_EDIT_TOOL_IDS.iter().copied().chain(["addObject", "importCadFile"]).collect();
    qualified.sort_unstable();
    assert_eq!(child_lane, qualified);
}

/// 📣️ LAW: the typed child-edit refusals carry their pane and fill both notice languages.
#[test]
fn child_edit_refusals_are_typed_and_fill_in_both_languages() {
    use semio_s_artifact_cad_cad_editor::testing::{cad_child_edit_fault, CAD_CHILD_EDIT_AUTHORITY_REFUSED, CAD_CHILD_EDIT_CHILD_STALE, CAD_CHILD_EDIT_PANE_UNCOMPOSED};
    let notices = <CadPlayApp as ArtifactEditor>::fault_notices();
    let table = semio_framework::fault_notice_definitions(notices);
    assert!(semio_framework::validate_fault_notices(&table).is_empty());
    for code in [CAD_CHILD_EDIT_PANE_UNCOMPOSED, CAD_CHILD_EDIT_CHILD_STALE, CAD_CHILD_EDIT_AUTHORITY_REFUSED] {
        for pane in CadPaneId::all() {
            let fault = cad_child_edit_fault(code, pane);
            assert_eq!(fault.code.0, code);
            for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
                let shown = semio_framework::fault_notice_text(&table, &fault.code.0, fault.params.as_deref(), semio_ui_locale::Terminology::Native, locale).unwrap_or_else(|| panic!("{code} fills in {locale:?}"));
                assert!(!shown.contains('{') && !shown.contains('}'), "{code} leaves no unfilled placeholder in {locale:?}: {shown}");
                assert!(shown.contains(pane.model_definition_id()), "{code} names its pane in {locale:?}: {shown}");
            }
        }
    }
}

/// 🪆️ LAW: ONE command over objects of two panes qualifies and publishes both touched children through the retained child lane.
#[semio_framework_async_macros::async_test]
async fn translate_across_two_panes_qualifies_every_touched_child() {
    let mut app = new_app().await;
    dispatch_original_fixture_command(&mut app.0, &CadCommand::AddObject(add_object::AddObject { typology: Some("spatial.shape.primitive.box".into()) }), &window_meta("cad-window-building", building::WINDOW_KIND_ID), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("add dispatch");
    settle(&mut app).await;
    let shape = pane_objects(&app, CadPaneId::Shape).await.first().expect("the demo document holds shape objects").clone();
    let building = pane_objects(&app, CadPaneId::Building).await.last().expect("the building pane holds the added object").clone();
    dispatch_original_fixture_command(&mut app.0, &CadCommand::TranslateSelection(translate_selection::TranslateSelection { object_ids: vec![shape.id.clone(), building.id.clone()], dx: 1.0, dy: 2.0, dz: 3.0 }), &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("translate dispatch");
    settle(&mut app).await;
    for (pane, before) in [(CadPaneId::Shape, shape), (CadPaneId::Building, building)] {
        let after = pane_objects(&app, pane).await.into_iter().find(|object| object.id == before.id).expect("the object survives the move");
        assert_eq!(after.origin, [before.origin[0] + 1.0, before.origin[1] + 2.0, before.origin[2] + 3.0], "{pane:?} child carries the new origin");
    }
    close(&mut app);
}
//#endregion 🔖️Fixtures
