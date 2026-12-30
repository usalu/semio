//! 🛑️ Cancels the actual selected receiver before its committed memo handoff.
use super::*;

#[semio_framework_async_macros::async_test]
async fn funded_selected_receiver_cancellation_preserves_the_committed_memo() {
 let case:serde_json::Value=serde_json::from_str(include_str!("cancellation.json")).unwrap();let window="fixture-cancel-receiver";let selected="part:zones-none";let owner=format!("window:{window}");
 let live=semio_s_artifact_norm_din4108_inferences::live::retire;live(&owner);
 let mut scope=laws::OriginalFixtureScope::admit();let policy=semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
 let mut app=laws::new_app_with_registry::<EditorApp<Din4108PlayApp>>(||semio_plugin::App{definition:create_din4108_app(),examples:Vec::new()},semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),policy,&mut laws::fixture_identity()).await;
 let mut meta=laws::meta("local");::semio_framework_async::poll::resolve_ready(app.bind_instance_id(meta.instance_id));
 let kind=windows::standard::standard().window_id(StandardWindow::Checks);
 let view=ViewModel{window_id:Some(window.into()),focused_window_id:Some(window.into()),window_instances:vec![ViewWindowInstance{id:window.into(),window_kind_id:kind.into()}],..ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native)};meta.view_state=Some(view.clone().into());
 let initial_zones=app.snapshot().expect("initial committed snapshot").zones.len();
 assert!(initial_zones>0);
 for index in (0..initial_zones).rev() {
     let command=Din4108Command::RemoveItem(crate::commands::remove_item::RemoveItem{path:"zones".into(),index:index as u32});
     laws::dispatch_original_fixture_command(&mut app,&command,&meta,policy,&mut laws::fixture_identity(),scope.cx()).await.expect("remove original zone");
     laws::settle_registered_typed_operation(&mut app,meta.instance_id,policy,&mut laws::fixture_identity(),scope.cx()).await.expect("zone removal settles");
 }
 assert_eq!(app.snapshot().expect("committed empty-zone snapshot").zones.len(),case["committedZoneCount"].as_u64().unwrap() as usize);
 let source=EvaluationSource{app_instance_id:meta.instance_id,generation:app.stores.store.generation_now(),canonical_revision:app.stores.store.content_revision_now()};let body=windows::standard::standard().body_key(StandardWindow::Checks,false);
 for _ in 0..10_000{laws::render_registered_fixture_app(&mut app,body,&view,scope.cx()).await.expect("checks paint");if semio_s_artifact_norm_din4108_inferences::live::settled(&owner)&&semio_s_artifact_norm_din4108_inferences::live::test_memo(window,source,selected).is_some(){break}}
 let before=semio_s_artifact_norm_din4108_inferences::live::test_memo(window,source,selected).expect("committed selected memo");let _diagnostic=FirstReceiveGuard::register(source,window);
 let command=Din4108Command::EvaluateUnits(semio_s_plugin_norm_app_surface::EvaluateUnitsArguments{units:Some(vec![selected.into()]),reason:"manual".into()});
 laws::dispatch_original_fixture_command(&mut app,&command,&meta,policy,&mut laws::fixture_identity(),scope.cx()).await.expect("funded evaluation dispatch");
 for _ in 0..100_000{if peek_local_admission(source,window){break}let(_,_,complete)=laws::advance_registered_typed_operation_within(&mut app,meta.instance_id,policy,&mut laws::fixture_identity(),scope.cx(),1).await.expect("bounded evaluation turn");assert!(!complete,"evaluation ended before local admission");}
 assert_eq!(peek_first_receive(source,window),case["receiverFlags"].as_u64().unwrap() as u8,"real receiver observation");assert_eq!(peek_local_admission(source,window),case["localAdmissionBorn"].as_bool().unwrap(),"local admission born while observed result remains resident");
 let operation=app.tools.operation_progress_snapshot().into_iter().find(|row|row.tool_id=="evaluateUnits"&&row.window_id.as_deref()==Some(window)).expect("original operation mounted");assert!(!operation.cancelling);
 let args=semio_framework_value::DslValue::Object(vec![("operationId".into(),semio_framework_value::DslValue::String(format!("{:016x}",operation.operation_id))),("generation".into(),semio_framework_value::DslValue::String(format!("{:016x}",operation.generation)))]);
 let mut result=Some(app.tools.dispatch_operation_cancellation(Some(&args),&meta).await.expect("exact cancellation"));let mut active=None;assert!(laws::retire_fixture_owned(&mut result,&mut active,policy.close,scope.cx()).expect("cancel response retires"));assert!(result.is_none()&&active.is_none());
 assert_eq!(app.tools.operation_progress_snapshot().iter().any(|row|row.operation_id==operation.operation_id&&row.generation==operation.generation&&row.cancelling),case["cancelAccepted"].as_bool().unwrap(),"original lease accepted cancellation");
 let failure=match laws::settle_registered_typed_operation(&mut app,meta.instance_id,policy,&mut laws::fixture_identity(),scope.cx()).await{Err(failure)=>failure,Ok(_)=>panic!("cancelled operation presents its fault")};
 assert_eq!(failure.plain_refusal().unwrap_or_else(||panic!("terminal cancellation did not yield its fault: {failure:?}")).code.as_str(),case["faultCode"].as_str().unwrap(),"terminal cancellation failure: {failure:?}");let mut failure=Some(failure);let mut active=None;assert!(laws::retire_fixture_owned(&mut failure,&mut active,policy.close,scope.cx()).expect("fault retires"));assert!(failure.is_none()&&active.is_none());
 laws::settle_registered_typed_operation(&mut app,meta.instance_id,policy,&mut laws::fixture_identity(),scope.cx()).await.expect("cancelled owner closes");
 assert_eq!(semio_s_artifact_norm_din4108_inferences::live::test_memo(window,source,selected)==Some(before),case["memoUnchanged"].as_bool().unwrap());assert_eq!(app.stores.store.generation_now(),source.generation);assert_eq!(app.stores.store.content_revision_now(),source.canonical_revision);
 laws::close_registered_fixture_app(&mut app,policy,scope.cx()).expect("paid fixture closes");live(&owner);
}
