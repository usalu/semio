//! 📨️ A real Puzzle node crosses the original emission and paid publication boundary.
use crate::editor::puzzle2d::testkit::{app_with_registry,close_app,dispatch,fixture_of,meta};
use crate::editor::puzzle2d::snapshot::board_snapshot_nodes;
use crate::editor::puzzle2d::Puzzle2dPlayApp;
use crate::standards::v1::subsets::any::schema::{mutations::{create_node, Puzzle2dMutation},records::Puzzle2dNode};
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{DslValue,RetainedCloneProgress};
use semio_plugin::{EditorApp,Emit,PluginApp};
use semio_plugin::artifact_app_laws as laws;
use semio_plugin_job::original_emission::OriginalEmissionInput;

fn observed<T>(scope:&mut laws::OriginalFixtureScope,context:&str,run:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->(T,RetainedCloneProgress){
    let cx=scope.cx();let before=cx.retained_progress();
    let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||run(cx));
    let paid=cx.retained_progress();
    assert_eq!((heap.requested_bytes,heap.released_bytes),(paid.retained_capacity_bytes.checked_sub(before.retained_capacity_bytes).unwrap(),paid.released_bytes.checked_sub(before.released_bytes).unwrap()),"each original turn posts its actual heap changes: {context}");
    (result.unwrap(),paid)
}

fn visible(app:&crate::editor::puzzle2d::testkit::Puzzle2dApp,id:&str)->usize{
    board_snapshot_nodes(&fixture_of(app)).iter().filter(|node|node.get("id").and_then(|value|value.as_str())==Some(id)).count()
}

/// 🧾️ The real node emission preserves its source receipt, history inverse and actual paid heap.
#[semio_framework_async_macros::async_test]
async fn original_node_emission_publishes_and_undoes_with_exact_receipts(){
    let (sample,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||vec![0u8;32]);
    assert!(heap.requested_bytes>=32,"the test allocator observes real allocations");drop(sample);
    let case:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let id=case["nodeId"].as_str().unwrap();let expected=case["visibleCounts"].as_array().unwrap();
    let mut app=app_with_registry();let policy=laws::fixture_mounted_policy();let mut identity=laws::fixture_identity();
    assert_eq!(visible(&app,id),expected[0].as_u64().unwrap() as usize);
    let mutation:Puzzle2dMutation=create_node(Puzzle2dNode{id:id.into(),..Default::default()},None);
    let mut input=Some(OriginalEmissionInput::<EditorApp<Puzzle2dPlayApp>>{verb:"addNode".into(),meta:meta(protocol::LOCAL_ACTOR_ID),retain_composed_result:false,emit:Emit::mutations(vec![mutation])});
    let mut receipt=None;let mut admitted=false;
    laws::ensure_fixture_cancellation_issuer(&mut app.0,app.1.cx()).unwrap();
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns(){
        let owner=&mut app.0;
        let (done,_)=observed(&mut app.1,"original intake",|cx|{
            let mut task=std::task::Context::from_waker(std::task::Waker::noop());let mut dispatch=owner.dispatch_ctx();
            let mut future=std::pin::pin!(dispatch.dispatch_original_emission(&mut input,&mut receipt,cx));
            match std::future::Future::poll(future.as_mut(),&mut task){std::task::Poll::Ready(result)=>result,std::task::Poll::Pending=>panic!("original emission suspended")}
        });
        if done{admitted=true;break}assert!(receipt.is_none());
    }
    assert!(admitted&&input.is_none());
    let operation=match &receipt.as_ref().unwrap().output{DslValue::Object(fields)=>fields.iter().find_map(|(key,value)|match(key.as_str(),value){("operationId",DslValue::String(id))=>id.parse::<u64>().ok(),_=>None}).unwrap(),_=>panic!("missing original operation")};
    assert!(app.0.tools.tool_operations.get(operation).unwrap().borrows_original_emission_authority());
    let mut retirement=None;assert!(laws::retire_fixture_owned(&mut receipt,&mut retirement,policy.close,app.1.cx()).unwrap());
    let mut pages=0;let mut terminal=false;let mut fault=false;let mut awaiting=None;
    for turn in 0..laws::OriginalFixtureCaller::maximum_turns(){
        let context=format!("publication turn {turn}: {}",app.0.typed_operation_diagnostic());
        let owner=&mut app.0;
        let before=app.1.cx().retained_progress();
        let (_,_)=observed(&mut app.1,&context,|cx|{
            let mut task=std::task::Context::from_waker(std::task::Waker::noop());let mut future=std::pin::pin!(owner.advance_typed_operation_publication(&mut identity,cx));
            match std::future::Future::poll(future.as_mut(),&mut task){std::task::Poll::Ready(result)=>result.map_err(Into::into),std::task::Poll::Pending=>panic!("publication suspended")}
        });
        let after=app.1.cx().retained_progress();
        let delta=RetainedCloneProgress{copied_items:after.copied_items.checked_sub(before.copied_items).unwrap(),copied_bytes:after.copied_bytes.checked_sub(before.copied_bytes).unwrap(),retained_capacity_bytes:after.retained_capacity_bytes.checked_sub(before.retained_capacity_bytes).unwrap(),released_bytes:after.released_bytes.checked_sub(before.released_bytes).unwrap()};
        let preparation=app.0.take_typed_operation_preparation_receipt();let retired=app.0.take_typed_operation_retirement_receipt();
        let changed=after!=before;
        assert!(!changed||preparation.is_some()!=retired.is_some(),"each paid publication turn has one family receipt");
        if let Some((id,grant,progress,pending))=preparation{assert!(!pending);assert_eq!(id.0,operation);assert!(progress.fits(grant));assert_eq!(progress,delta);}
        if let Some((id,grant,progress))=retired{assert_eq!(id.0,operation);assert!(progress.fits(grant));assert_eq!(progress,delta);}
        assert!(app.0.take_typed_operation_effect().is_none());assert!(app.0.take_typed_operation_event().is_none());
        while app.0.take_typed_operation_ui_scope().is_some(){}
        while app.0.take_typed_operation_ui_progress().is_some(){}
        while crate::editor::puzzle2d::testkit::block_on(app.0.take_typed_operation_completion()).unwrap().is_some(){}
        if let Some(token)=awaiting.take(){if let Some(mounted)=app.0.tools.tool_operations.get(operation){assert!(mounted.result_page.as_ref().is_none_or(|page|page.token!=token)||mounted.result_page_retirement_pending());if mounted.result_page_retirement_pending(){awaiting=Some(token);continue}}if terminal{break}}
        let Some(mounted)=app.0.tools.tool_operations.get_mut(operation)else{break};
        let Some(mut page)=laws::present_fixture_mounted_page(mounted,policy.preparation,app.1.cx()).unwrap()else{continue};
        pages+=1;let token=page.token;terminal=matches!(page.lane,semio_plugin_decl_app::tool_contract::TypedOperationResultLane::Terminal|semio_plugin_decl_app::tool_contract::TypedOperationResultLane::Fault);fault|=matches!(page.lane,semio_plugin_decl_app::tool_contract::TypedOperationResultLane::Fault);
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns(){if page.terminal_is_empty(){break}observed(&mut app.1,"result page close",|cx|{let demand=page.next_close_demand(policy.close.maximum_copy_bytes)?;cx.with_retained_loan(policy.close,|same|semio_framework_job::close_original_retained_effect_step(same,demand,|effect|page.close_step(effect))).map(|_|())});}
        assert!(page.terminal_is_empty());assert!(mounted.acknowledge_result_page(token).unwrap());assert!(!mounted.acknowledge_result_page(token).unwrap());awaiting=Some(token);
    }
    assert!(terminal&&pages>0&&!fault,"the original emission has a successful terminal page");
    assert_eq!(visible(&app,id),expected[1].as_u64().unwrap() as usize);assert_eq!(app.0.history.command_log.len(),1);
    dispatch(&mut app,"undo",None,None).unwrap();assert_eq!(visible(&app,id),expected[2].as_u64().unwrap() as usize);
    dispatch(&mut app,"redo",None,None).unwrap();assert_eq!(visible(&app,id),expected[3].as_u64().unwrap() as usize);
    close_app(&mut app);
}
