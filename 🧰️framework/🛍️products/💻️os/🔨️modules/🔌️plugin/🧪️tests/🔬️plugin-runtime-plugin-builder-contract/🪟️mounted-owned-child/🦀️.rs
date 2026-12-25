#![recursion_limit = "256"]

use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::child_emit_preparation::ChildEmitPreparation;
use semio_plugin_decl_emission::child_emit_preparation::ChildEmitPreparationStep;
use semio_plugin_decl_emission::Emit;
use semio_plugin_instance_ladders::ladders_plugin_app_impl::MAINTENANCE_STAGES;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_builder::Ready;
use semio_plugin_testing_laws::artifact_app_laws;
#[cfg(test)]
use semio_plugin_tests_02::publication_mounted_test_hosts::publication_mounted_unit_2::test_mounted_original_owned_publication;
use semio_plugin_composition_publication::test_original_pending_child_group_closure;
use semio_ui_contract::*;
use semio_framework::*;
use semio_framework::kernel::*;
use semio_plugin_abi::ArtifactAnalysis;
use semio_plugin_abi::ArtifactAnalyzer;
use semio_plugin_abi::ArtifactBuilder;
use semio_plugin_abi::ArtifactChildren;
use semio_plugin_abi::ArtifactComposer;
use semio_plugin_abi::ArtifactComposition;
use semio_plugin_abi::ArtifactDecomposer;
use semio_plugin_abi::ArtifactDeserializer;
use semio_plugin_decl_surface::ArtifactEditor;
use semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwner;
use semio_plugin_decl_app::tool_contract::ArtifactOwnedToolJobFactory;
use semio_plugin_decl_app::tool_contract::ArtifactReservedJob;
use semio_plugin_abi::ArtifactSerializer;
use semio_os_kernel::ArtifactStoreInitializationAuthority;
use semio_plugin_decl_surface::ArtifactViewer;
use semio_plugin_decl_emission::AsyncTaskRun;
use semio_plugin_decl_emission::AsyncTaskSource;
use semio_plugin_decl_views::child_view::ChildContentRetainers;
use semio_plugin_abi::DerivedArtifactSpec;
use semio_plugin_window_kits::LabelAxes;
use semio_plugin_decl_app::NaturalFileDecodeCursor;
use semio_os_kernel::io::SubsetValidator;
use semio_plugin_decl_emission::ToolCommandCatalog;
use semio_plugin_decl_views::tool_run_contract::ToolRunRetargetableJob;
use semio_plugin_window_config::WindowConfigOwner;
use semio_plugin_window_config::WindowConfigReplaceMutation;
use semio_plugin_window_kits::WindowKit;
use semio_plugin_window_transient::window_transient::WindowTransientOwner;
use semio_os_kernel::snapshot::ArtifactPack;
use semio_os_kernel::os_store::backbone::Backbone;
use semio_framework_diagnostic::FaultFrom;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_os_kernel::{MemberFactory, Mutation, SpaceMember};
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_count::SetCount;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_label::SetLabel;
use semio_plugin_tests_mounted_fixtures::plugin_runtime_plugin_builder_contract_support_1::{TestApp, contract_composed_app_raw, meta, prepare_original_fixture_child, register_test_child};
use semio_plugin_testing_fixtures::test_app_mutation_fixture::config::mutations::TestConfigMutation;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::TestMutation;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::TestSnapshot;
use serde_json::Value;
use semio_framework_job::InteractiveJob as _;
use semio_os_kernel as protocol;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use semio_plugin_tests_mounted_fixtures::plugin_runtime_plugin_builder_contract_support_1::TestMembers;

#[test]
fn mounted_owned_child_parent_fixture_requires_exact_original_mutation_admission() {
    assert!(<TestApp as ArtifactApp>::owned_mutation_batch_birth_bytes().is_some(), "the real declared-slot app must own its paired typed admission");
}

#[test]
fn mounted_owned_child_original_preparation_preserves_actual_operation_schema() {
    let mut emit: Emit<TestMutation, TestConfigMutation> = Emit::default();
    let original = vec![TestMutation::SetCount(SetCount { value: 5 }), TestMutation::SetLabel(SetLabel { value: "child 雪\0".into() })];
    let original_pointer = original.as_ptr();
    emit.child_preparations.push_back(ChildEmitPreparation::of_owned::<TestSnapshot, TestMutation>("slot", "child-1", original));
    for _ in 0..100000 {
        let before = emit.child_preparations.front().and_then(ChildEmitPreparation::accepted_prefix).map_or(0, |prefix| prefix.op_schema.0.len());
        let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| prepare_original_fixture_child(&mut emit,1,262144).unwrap());
        let after = emit.child_preparations.front().and_then(ChildEmitPreparation::accepted_prefix).map_or(before, |prefix| prefix.op_schema.0.len());
        assert!(after.saturating_sub(before) <= 64);
        assert!(heap.requested_bytes <= 262144 && heap.released_bytes <= 262144);
        if matches!(step, ChildEmitPreparationStep::Ready(_)) { break; }
    }
    assert_eq!(emit.owned_child_emits.len(), 1);
    assert!(emit.child_emits.is_empty());
    assert_eq!(emit.owned_child_emits[0].mutations::<TestMutation>().unwrap().as_ptr(), original_pointer);
    let schema = emit.owned_child_emits[0].metadata().unwrap().op_schema.0.clone();
    while !emit.owned_child_emits.is_empty() || emit.owned_child_emits.capacity() != 0 {
        let demand=emit.child_close_demands(262144).expect("original child retirement quote").expect("pending original child close");
        let turn=semio_plugin_ownership::bounded_ownership::plugin_demand_grant(demand);let step=semio_framework_value::testing::fx(turn,|effect|emit.close_child_original(effect)).unwrap();if let Some(PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress))=step{assert!(progress.fits(turn));}
    }
    assert_eq!(schema, "count.set-count", "owned typed source carries its first original operation's authored schema before mounted publication");
}

#[semio_framework_async_macros::async_test]
async fn mounted_owned_child_actual_publisher_commits_original_parent_and_children_before_result_ack() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut app = contract_composed_app_raw(semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await;
        let count = row["children"].as_u64().unwrap() as usize;
        for index in 0..count { register_test_child(&mut app, &format!("child-{}", index + 1)).await; }
        let mut emit: Emit<TestMutation, TestConfigMutation> = Emit::default();
        if row["parentTouched"].as_bool().unwrap() { emit.artifact_mutations.push(TestMutation::SetLabel(SetLabel { value: row["parentLabel"].as_str().unwrap().into() })); }
        for index in 0..count {
            emit.child_preparations.push_back(ChildEmitPreparation::of_owned::<TestSnapshot, TestMutation>("slot", format!("child-{}", index + 1), vec![TestMutation::SetCount(SetCount { value: row["childCounts"][index].as_i64().unwrap() as i32 }), TestMutation::SetLabel(SetLabel { value: row["childLabel"].as_str().unwrap().into() })]));
        }
        let (mutations, inverse_group, operation,mut caller) = semio_plugin_tests_02::publication_mounted_test_hosts::publication_mounted_unit_2::test_mounted_original_owned_publication(&mut app, emit, meta(), row["parentTouched"].as_bool().unwrap(), |app, emit, operation, caller, decoder| {
            use semio_plugin_tests_mounted_fixtures::plugin_runtime_plugin_builder_contract_support_1::{CompositeEditLadder, CompositeEditTarget};
            use semio_plugin_decl_views::AppOperationContext;
            let policy = artifact_app_laws::fixture_mounted_policy();
            let context = AppOperationContext { app_instance_id: meta().instance_id, parent_document_id: app.stores.store.envelope().id.clone(), operation_id: operation.operation.0, generation: operation.generation.0, canonical_base_revision: app.stores.store.content_revision_now(), retained: policy.preparation, authoring_seed: "mounted-owned-child".into() };
            let mut qualified = std::collections::VecDeque::new();
            for index in 0..count {
                let child_id = format!("child-{}", index + 1);
                let mut prebuilt = emit.child_preparations.pop_front();
                let mut source = Some(app.stores.store.snapshot_read().expect("actual parent snapshot owner"));
                let mut ladder = CompositeEditLadder::new();
                let mut result = None;
                for _ in 0..100000 {
                    caller.turn_with_decoder(policy.preparation, decoder, |cx| {
                        result = ladder.advance_prebuilt(&mut source, &app.child_composition.child_content_root, &context, CompositeEditTarget { slot: "slot", child_id: &child_id, value: row["childCounts"][index].as_i64().unwrap() as i32 }, &mut prebuilt, cx)?;
                        Ok(())
                    }).expect("qualify child batch under the publisher original caller");
                    if result.is_some() { break; }
                }
                qualified.push_back(result.expect("issued child authority qualifies the exact batch"));
                assert!(prebuilt.is_none());
                for _ in 0..100000 {
                    if ladder.terminal_is_empty() { break; }
                    caller.retirement_turn_with_decoder(policy.close, decoder, |cx| ladder.close_step(cx)).expect("retire child qualifier under its original caller");
                }
                assert!(ladder.terminal_is_empty());
            }
            emit.child_preparations = qualified;
            for _ in 0..100000 { if matches!(prepare_original_fixture_child(emit, 1, 262144).unwrap(), ChildEmitPreparationStep::Ready(_)) { break; } }
            assert_eq!(emit.owned_child_emits.len(), count);
            assert!(emit.child_emits.is_empty());
        }, |app| (0..count).map(|index| {
            let TestMembers::Child(child) = &app.child_composition.children.get(&("slot".into(), format!("child-{}", index + 1))).unwrap().member;
            child.snapshot_ref().count != 0
        }).collect()).await;
        assert!(operation != 0);
        assert_eq!(mutations.len(), row["expectedOperations"].as_u64().unwrap() as usize);
        assert_eq!(inverse_group.member_edits.len(), row["expectedMemberEdits"].as_u64().unwrap() as usize);
        assert!(inverse_group.member_edits.iter().all(|member| !member.edit_id.is_empty()));
        let expected: Vec<_> = (row["parentTouched"].as_bool().unwrap().then(|| TestMutation::SetLabel(SetLabel { value: row["parentLabel"].as_str().unwrap().into() }))).into_iter().chain((0..count).flat_map(|index| [TestMutation::SetCount(SetCount { value: row["childCounts"][index].as_i64().unwrap() as i32 }), TestMutation::SetLabel(SetLabel { value: row["childLabel"].as_str().unwrap().into() })])).collect();
        for (mutation, original) in mutations.iter().zip(&expected) {
            let semantics = protocol::SemanticMutation::semantics(original);
            assert_eq!(mutation.diff.schema.0, format!("{}.{}", semantics.entity, semantics.kind));
            assert_eq!(<TestMutation as protocol::OpBinary>::decode_op(&mutation.diff.payload.to_vec_owner()).unwrap(), *original);
            assert!(!mutation.id.0.is_empty());
            let inverses = protocol::decode_ops_vec(&mutation.inverse.inverse_diff.payload.to_vec_owner()).unwrap();
            assert!(!inverses.is_empty());
            for inverse in inverses { assert!(<TestMutation as protocol::OpBinary>::decode_op(&inverse).is_ok()); }
        }
        for index in 0..count {
            let TestMembers::Child(child) = &app.child_composition.children.get(&("slot".into(), format!("child-{}", index + 1))).unwrap().member;
            assert_eq!(child.snapshot_ref().count, row["childCounts"][index].as_i64().unwrap() as i32);
            assert_eq!(child.snapshot_ref().label, row["childLabel"].as_str().unwrap());
        }
        drop(mutations);
        drop(inverse_group);
        let policy=semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
        for _ in 0..64{for _ in 0..MAINTENANCE_STAGES{let grant=semio_framework_value::retained_clone::RetainedCloneGrant{maximum_items:1.min(policy.maintenance.maximum_items),..policy.maintenance};caller.turn(grant,|cx|{let demand=app.maintenance_retirement_demands(grant.maximum_copy_bytes,cx.fuel_remaining())?;semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|same,grant|Ok((PluginApp::maintenance_step(&mut app,same,grant)?,app.maintenance_terminal_is_empty()))).map(|_|()).map_err(Into::into)}).unwrap();}}
        for turn in 0..100000{if app.close_terminal_is_empty(){break}let grant=policy.close;caller.turn(grant,|cx|{let demand=app.close_retirement_demands(grant.maximum_copy_bytes)?;semio_plugin_ownership::bounded_ownership::original_lifecycle_step(cx,grant,demand,|same,grant|Ok((PluginApp::close_step(&mut app,same,grant)?,app.close_terminal_is_empty()))).map(|_|()).map_err(Into::into)}).unwrap();assert!(turn<99999,"original composed fixture full closure");}
        assert!(app.close_terminal_is_empty());caller.retire(policy.close);
    }
}

#[semio_framework_async_macros::async_test]
async fn mounted_owned_child_without_receipt_retires_more_than_outbox_capacity() {
    use semio_plugin_tests_mounted_fixtures::plugin_runtime_plugin_builder_contract_support_1::TestCommand;
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut identity = artifact_app_laws::fixture_identity();
    let mut app = contract_composed_app_raw(policy, &mut identity).await;
    register_test_child(&mut app, "child-1").await;
    let mut caller = artifact_app_laws::OriginalFixtureCaller::admit().expect("original event caller");
    let mut context = caller.context();
    let mut previous_operation = None;
    for value in 1..=65 {
        let command = TestCommand::CompositeEdit { slot: "slot".into(), child_id: "child-1".into(), child_value: value };
        let mut admitted = Some(artifact_app_laws::dispatch_original_fixture_command(&mut app, &command, &meta(), policy, &mut identity, &mut context).await.expect("admit the real typed child command"));
        let operation = admitted.as_ref().unwrap().output.get("operationId").and_then(semio_framework_value::DslValue::as_str).and_then(|id| id.parse::<u64>().ok()).expect("the mounted command names the operation");
        assert_ne!(previous_operation, Some(operation));
        previous_operation = Some(operation);
        let mut active = None;
        assert!(artifact_app_laws::retire_fixture_owned(&mut admitted, &mut active, policy.close, &mut context).expect("retire the original started reply"));
        let receipt = artifact_app_laws::settle_registered_typed_operation(&mut app, meta().instance_id, policy, &mut identity, &mut context).await.expect("complete and ACK the mounted operation");
        let TestMembers::Child(child) = &app.child_composition.children.get(&("slot".into(), "child-1".into())).unwrap().member;
        assert_eq!(child.snapshot_ref().count, value);
        assert!(child.returned_snapshot_read_count() <= 2, "edit {value} left {} returned reads in the live child's store", child.returned_snapshot_read_count());
        assert!(receipt.composed.is_empty(), "ordinary ingress must never enqueue a private composed receipt");
        assert_eq!(app.tools.typed_composed_outbox.len(), 0);
    }
    artifact_app_laws::close_registered_fixture_app(&mut app, policy, &mut context).expect("retire the mounted app and child");
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).expect("retire the original fixture caller");
}

#[semio_framework_async_macros::async_test]
async fn mounted_addressed_mutation_witness_demand_is_independent_of_composed_receipt() {
    use semio_framework::manifest::ActionAddress;
    use semio_framework_value::{DslValue, ToValue as _};
    use semio_plugin_decl_app::tool_contract::TypedOperationResultLane;
    use semio_plugin_tests_mounted_fixtures::plugin_runtime_plugin_builder_contract_support_1::TestCommand;
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/witness-demand.json")).unwrap();
    let mut caller = artifact_app_laws::OriginalFixtureCaller::admit().expect("original addressed caller");
    let mut context = caller.context();
    let cx = &mut context;
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut identity = artifact_app_laws::fixture_identity();
    for row in rows.as_array().unwrap() {
        let mut app = contract_composed_app_raw(policy, &mut identity).await;
        register_test_child(&mut app, "child-1").await;
        let count = row["childCount"].as_i64().unwrap() as i32;
        let command = TestCommand::CompositeEdit { slot: "slot".into(), child_id: "child-1".into(), child_value: count };
        let DslValue::Object(mut encoded) = command.to_value() else { panic!("composite command carries one exact argument object") };
        assert_eq!(encoded.len(), 1);
        let mut args = Some(encoded.pop().unwrap().1);
        let address = ActionAddress { plugin_id: "test".into(), app_id: TestApp::<false>::APP_ID.into(), mode_id: "edit".into(), window_kind_id: "main".into(), window_instance_id: "main-instance".into(), action_id: "compositeEdit".into() };
        let mut fault = None;
        let demand = row["demand"].as_bool().unwrap();
        let mut admitted = Some(semio_plugin_testing_instance_laws::dispatch_addressed_fixture_with_witness_on_original(&mut app, &address, &mut args, &mut fault, Some("edit"), demand, &meta(), &mut identity, cx).await.expect("the addressed mutation is admitted under its original Source"));
        let operation = admitted.as_ref().unwrap().output.get("operationId").and_then(semio_framework_value::DslValue::as_str).and_then(|id| id.parse::<u64>().ok()).expect("started receipt has the original operation");
        let generation = admitted.as_ref().unwrap().output.get("generation").and_then(semio_framework_value::DslValue::as_str).expect("started receipt has the immutable birth generation").to_owned();
        let mut active = None;
        assert!(artifact_app_laws::retire_fixture_owned(&mut admitted, &mut active, policy.close, cx).expect("retire addressed admission"));
        let receipt = artifact_app_laws::settle_registered_typed_operation(&mut app, meta().instance_id, policy, &mut identity, cx).await.expect("the mounted action commits and its exact pages are ACKed");
        assert_ne!(operation, 0);
        assert_eq!(receipt.lanes.contains(&TypedOperationResultLane::CommitWitness), row["witnessPages"].as_bool().unwrap());
        assert!(receipt.lanes.contains(&TypedOperationResultLane::Terminal));
        for (token, bytes) in &receipt.witness_pages {
            let witness: serde_json::Value = serde_json::from_slice(bytes).expect("witness page has canonical JSON");
            assert_eq!(token.receiver, meta().instance_id);
            assert_eq!(token.operation, operation);
            assert_eq!(witness["operationId"].as_str(), Some(operation.to_string().as_str()));
            assert_eq!(witness["generation"].as_str(), Some(generation.as_str()));
        }
        if demand {
            let (_, bytes) = receipt.witness_pages.last().expect("subscribed action publishes a witness terminal");
            let terminal: serde_json::Value = serde_json::from_slice(bytes).unwrap();
            assert_eq!(terminal["kind"], "terminal");
            assert_eq!(terminal["coverage"], "complete");
            assert!(terminal["committedCount"].as_u64().unwrap() > 0);
            assert!(receipt.lanes.iter().rposition(|lane| *lane == TypedOperationResultLane::CommitWitness).unwrap() < receipt.lanes.iter().position(|lane| *lane == TypedOperationResultLane::Terminal).unwrap());
        } else { assert!(receipt.witness_pages.is_empty()); }
        assert!(receipt.composed.is_empty());
        assert_eq!(app.tools.typed_composed_outbox.len(), 0);
        let TestMembers::Child(child) = &app.child_composition.children.get(&("slot".into(), "child-1".into())).unwrap().member;
        assert_eq!(child.snapshot_ref().count, count);
        artifact_app_laws::close_registered_fixture_app(&mut app, policy, cx).expect("retire the mounted action");
    }
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).expect("retire the addressed caller");
}

#[semio_framework_async_macros::async_test]
async fn mounted_addressed_no_group_witness_is_unavailable_before_normal_terminal() {
    use semio_framework::manifest::ActionAddress;
    use semio_plugin_decl_app::tool_contract::TypedOperationResultLane;
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/witness-no-group.json")).unwrap();
    let mut caller = artifact_app_laws::OriginalFixtureCaller::admit().expect("original addressed caller");
    let mut context = caller.context();
    let cx = &mut context;
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut identity = artifact_app_laws::fixture_identity();
    for row in rows.as_array().unwrap() {
        let mut app = contract_composed_app_raw(policy, &mut identity).await;
        let address = ActionAddress { plugin_id: "test".into(), app_id: TestApp::<false>::APP_ID.into(), mode_id: "edit".into(), window_kind_id: "main".into(), window_instance_id: "main-instance".into(), action_id: "increment".into() };
        let (mut args, mut fault) = (None, None);
        let demand = row["demand"].as_bool().unwrap();
        let mut admitted = Some(semio_plugin_testing_instance_laws::dispatch_addressed_fixture_with_witness_on_original(&mut app, &address, &mut args, &mut fault, Some("edit"), demand, &meta(), &mut identity, cx).await.expect("the addressed increment is admitted under its original Source"));
        let output = &admitted.as_ref().unwrap().output;
        let operation = output.get("operationId").and_then(semio_framework_value::DslValue::as_str).expect("started operation").to_owned();
        let generation = output.get("generation").and_then(semio_framework_value::DslValue::as_str).expect("started generation").to_owned();
        let mut active = None;
        assert!(artifact_app_laws::retire_fixture_owned(&mut admitted, &mut active, policy.close, cx).expect("retire addressed admission"));
        let receipt = artifact_app_laws::settle_registered_typed_operation(&mut app, meta().instance_id, policy, &mut identity, cx).await.expect("the mounted action and exact result ACKs settle");
        assert!(receipt.composed.is_empty());
        assert_eq!(app.tools.typed_composed_outbox.len(), 0);
        assert!(receipt.lanes.contains(&TypedOperationResultLane::Terminal));
        assert_eq!(!receipt.witness_pages.is_empty(), row["witnessPages"].as_bool().unwrap());
        if demand {
            assert_eq!(receipt.witness_pages.len(), 1);
            let (token, bytes) = &receipt.witness_pages[0];
            assert_eq!(token.receiver, meta().instance_id);
            assert_eq!(token.operation.to_string(), operation);
            let terminal: serde_json::Value = serde_json::from_slice(bytes).expect("bounded witness terminal JSON");
            assert_eq!(terminal["version"], 1);
            assert_eq!(terminal["kind"], "terminal");
            assert_eq!(terminal["operationId"].as_str(), Some(operation.as_str()));
            assert_eq!(terminal["generation"].as_str(), Some(generation.as_str()));
            assert_eq!(terminal["outcome"], "complete");
            assert_eq!(terminal["coverage"], "unavailable");
            assert_eq!(terminal["fragments"], 0);
            assert_eq!(terminal["totalBytes"], 0);
            assert_eq!(terminal["committedCount"], 0);
            assert_eq!(terminal["sha256"], "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
            assert!(receipt.lanes.iter().position(|lane| *lane == TypedOperationResultLane::CommitWitness).unwrap() < receipt.lanes.iter().position(|lane| *lane == TypedOperationResultLane::Terminal).unwrap());
        } else { assert!(receipt.witness_pages.is_empty()); assert!(!receipt.lanes.contains(&TypedOperationResultLane::CommitWitness)); }
        assert_eq!(app.snapshot().expect("committed parent").count, row["expectedCount"].as_i64().unwrap() as i32);
        artifact_app_laws::close_registered_fixture_app(&mut app, policy, cx).expect("retire the mounted action");
    }
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).expect("retire the addressed caller");
}

#[test]
fn original_pending_child_group_close_preserves_all_sources_and_full_grants(){
 let original:serde_json::Value=serde_json::from_str(include_str!("../../🔬️plugin-runtime-runtime-close-budget/🧫️fixtures/🧾️fixture-caller/🔣️.json")).unwrap();let policy=original["native"]["grant"].as_array().unwrap();let grant=RetainedCloneGrant{maximum_items:policy[0].as_u64().unwrap()as usize,maximum_copy_bytes:policy[1].as_u64().unwrap()as usize,maximum_capacity_bytes:policy[2].as_u64().unwrap()as usize,maximum_release_bytes:policy[3].as_u64().unwrap()as usize,maximum_depth:policy[4].as_u64().unwrap()as usize};
 for count in[0,1,17]{semio_plugin_composition_publication::test_original_pending_child_group_closure::<TestApp>(||{(0..count).map(|_|TestMutation::SetLabel(SetLabel{value:"original 雪".repeat(8192)})).collect()},grant);}
}
