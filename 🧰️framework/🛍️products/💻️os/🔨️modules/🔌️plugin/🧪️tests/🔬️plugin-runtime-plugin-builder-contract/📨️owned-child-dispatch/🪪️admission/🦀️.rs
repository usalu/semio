use semio_plugin_job::reserved_jobs::{FrameworkCopyJobFactory, FrameworkCutJobFactory, FrameworkImportMediaJobFactory, FrameworkPasteJobFactory, FrameworkRedoJobFactory, FrameworkUndoJobFactory};
use semio_ui_contract::*;
use semio_framework::*;
use semio_framework::kernel::*;
use semio_plugin_abi::{ArtifactAnalysis, ArtifactAnalyzer, ArtifactBuilder, ArtifactChildren, ArtifactComposer, ArtifactComposition, ArtifactDecomposer, ArtifactDeserializer, ArtifactSerializer, DerivedArtifactSpec};
use semio_plugin_decl_app::{ArtifactApp, NaturalFileDecodeCursor};
use semio_plugin_decl_surface::{ArtifactEditor, ArtifactViewer};
use semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwner;
use semio_plugin_decl_app::tool_contract::{ArtifactOwnedToolJobFactory, ArtifactReservedJob};
use pack::snapshot::ArtifactPack;
use store::ArtifactStoreInitializationAuthority;
use semio_plugin_decl_emission::{AsyncTaskRun, AsyncTaskSource, Emit, ToolCommandCatalog};
use semio_os_kernel::os_store::backbone::Backbone;
use semio_plugin_decl_views::child_view::ChildContentRetainers;
use semio_framework_diagnostic::FaultFrom;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin_window_kits::{LabelAxes, WindowKit};
use semio_os_kernel::{MemberFactory, Mutation, SpaceMember};
use semio_plugin_reactor_app::PluginApp;
use semio_os_kernel::io::SubsetValidator;
use semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::{TestApp, contract_composed_app_raw, drain_and_close_composed_fixture, meta};
use semio_plugin_decl_views::tool_run_contract::ToolRunRetargetableJob;
use serde_json::Value;
use semio_plugin_window_config::{WindowConfigOwner, WindowConfigReplaceMutation};
use semio_plugin_window_transient::window_transient::WindowTransientOwner;
use semio_framework_job::InteractiveJob as _;
#[cfg(any(test, feature = "artifact-app-testing"))]
use semio_plugin_testing_laws::artifact_app_laws;
#[test]
fn framework_reserved_emit_publication_contracts_match_neutral_routes(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 let declarations=[("copy",FrameworkCopyJobFactory::<TestApp>::PUBLICATION_CONTRACTS),("cut",FrameworkCutJobFactory::<TestApp>::PUBLICATION_CONTRACTS),("paste",FrameworkPasteJobFactory::<TestApp>::PUBLICATION_CONTRACTS),("import-media",FrameworkImportMediaJobFactory::<TestApp>::PUBLICATION_CONTRACTS),("undo",FrameworkUndoJobFactory::<TestApp>::PUBLICATION_CONTRACTS),("redo",FrameworkRedoJobFactory::<TestApp>::PUBLICATION_CONTRACTS)];
 for(row,(id,contracts))in law["routes"].as_array().unwrap().iter().zip(declarations){assert_eq!(row["id"].as_str().unwrap(),id);assert_eq!(contracts.len(),1);assert_eq!(contracts[0].tool_id,id);let actual=contracts[0].lanes.iter().map(|lane|format!("{lane:?}")).collect::<Vec<_>>();let expected=row["lanes"].as_array().unwrap().iter().map(|lane|lane.as_str().unwrap().to_string()).collect::<Vec<_>>();assert_eq!(actual,expected,"reserved route {id} declares its exact original durable emission authority");}
}

#[semio_framework_async_macros::async_test]
async fn framework_reserved_emit_admission_preserves_saturated_foreign_slots_and_original_lease(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 for row in law["cases"].as_array().unwrap(){
  let occupied=row["occupied"].as_u64().unwrap()as usize;
  let mut app=contract_composed_app_raw(semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await;
  let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();let mut decoder=semio_framework_job::OriginalJobDecodeOwner::empty();let mut cx=caller.context().with_original_decoder(&mut decoder);
  semio_plugin_testing_laws::artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app,&mut cx).expect("the fixture app owns its cancellation issuer");let admitted=app.dispatch_ctx().test_reserved_emit_admission_case(occupied,&meta(),&mut cx,&mut |cx|semio_plugin_testing_laws::artifact_app_laws::fixture_next_host_turn(cx));
  drain_and_close_composed_fixture(&mut app, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(),&mut cx);let fuel=cx.fuel_remaining();drop(cx);let fuel=caller.retire_decoder(&mut decoder,fuel).unwrap();caller.retire(fuel).unwrap();
  assert_eq!(admitted,row["admitted"].as_bool().unwrap());
 }
}

#[semio_framework_async_macros::async_test]
async fn framework_reserved_emit_cancelled_original_permit_keeps_its_exact_reservation_until_finish(){
 let mut app=contract_composed_app_raw(semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await;
 let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();let mut cx=caller.context();
 semio_plugin_testing_laws::artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app,&mut cx).expect("the fixture app owns its cancellation issuer");let retained=app.dispatch_ctx().test_reserved_emit_cancelled_worker_handoff(&meta(),semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().preparation).await;
 drain_and_close_composed_fixture(&mut app, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(),&mut cx);let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
 assert!(retained,"cancelled producer retains its original admitted permit and keyed reservation until explicit finish");
}

#[semio_framework_async_macros::async_test]
async fn framework_reserved_emit_busy_completion_keeps_original_fixed_owner(){
 let policy=semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();let mut app=contract_composed_app_raw(policy,&mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await;
 let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();let mut cx=caller.context();
 semio_plugin_testing_laws::artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app,&mut cx).expect("the fixture app owns its cancellation issuer");PluginApp::history_snapshot(&mut app).await.expect("the clipboard mount reads a loaded history");let operation=app.dispatch_ctx().test_mount_reserved_cut(&meta(),semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns(),&mut cx,&mut |cx|semio_plugin_testing_laws::artifact_app_laws::fixture_next_host_turn(cx)).await.unwrap().expect("the stepped cut mount settles its producer");
 let id=operation.operation.0;
 let retained={let mounted=app.tools.tool_operations.get_mut(id).expect("the settled cut producer owns its admitted slot");
  let retained=mounted.completion.is_some()&&mounted.reserved_producer.is_some()&&mounted.cancellation_lease.as_ref().is_some_and(|lease|!lease.token.is_cancelled_now())&&mounted.terminal_fault.is_none();
  mounted.user_cancel_requested=true;mounted.terminal_seen=true;mounted.cancellation_lease.as_ref().unwrap().cancel();retained};
 drain_and_close_composed_fixture(&mut app,policy,&mut cx);let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
 assert!(retained,"the original completion and producer stay in the same pre-admitted operation until bounded close");
}

#[semio_framework_async_macros::async_test]
async fn reserved_mounted_source_survives_denied_first_birth_and_reaches_the_actual_worker_candidate(){
 let policy=semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();let mut app=contract_composed_app_raw(policy,&mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await;
 let mut caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();let mut cx=caller.context();
 semio_plugin_testing_laws::artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app,&mut cx).expect("the fixture app owns its cancellation issuer");PluginApp::history_snapshot(&mut app).await.expect("the clipboard mount reads a loaded history");let operation=app.dispatch_ctx().test_mount_reserved_cut(&meta(),semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns(),&mut cx,&mut |cx|semio_plugin_testing_laws::artifact_app_laws::fixture_next_host_turn(cx)).await.unwrap().expect("the stepped cut mount settles its producer");
 let retained={let mounted=app.tools.tool_operations.get_mut(operation.operation.0).expect("the actual stepped reserved producer is mounted");
  assert!(mounted.reserved_producer.is_some()&&!mounted.terminal_seen);assert!(mounted.session.is_none()&&mounted.session_rejected.is_none());
  let original=mounted.reserved_producer.as_ref().unwrap().test_source_identity();let before=cx.retained_progress();
  let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(Default::default(),|same|mounted.drive_worker_step(same)));result.unwrap();
  assert_eq!(cx.retained_progress(),before);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(mounted.session_rejected.is_none());assert_eq!(mounted.reserved_producer.as_ref().unwrap().test_source_identity(),original);
  mounted.drive_worker_step(&mut cx).unwrap();
  let retained=mounted.session_rejected.is_some()&&mounted.session.is_none()&&format!("{:?}",mounted.stage)=="Worker"&&mounted.reserved_producer.as_ref().unwrap().test_source_identity()==original&&mounted.reserved_producer.as_ref().unwrap().test_bound_operation()==Some(operation);
  mounted.user_cancel_requested=true;mounted.terminal_seen=true;mounted.cancellation_lease.as_ref().unwrap().cancel();retained};
 drain_and_close_composed_fixture(&mut app,policy,&mut cx);let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).unwrap();
 assert!(retained,"the mounted source survives the denied first birth and keeps its exact producer and operation");
}
