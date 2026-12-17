//! 📤️ Real Puzzle3d edits cross the original emission and paid publication boundary through the mounted editor app: the document equals the cold result, every turn posts its exact receipt and undo restores the document byte for byte.
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{DslValue,RetainedCloneProgress};
use semio_plugin::artifact_app_laws::{self as laws,close_registered_fixture_app,fixture_identity,fixture_mounted_policy,meta,new_app_with_registry,settle_history_verb,OriginalFixtureScope};
use semio_plugin::{App,EditorApp,Emit,PluginApp,VcsArtifactApp};
use semio_plugin::app::TypedOperationResultLane;
use semio_plugin_job::original_emission::OriginalEmissionInput;
use semio_s_artifact_puzzle_3d_editor::{create_puzzle3d_app,Puzzle3dPlayApp};
use semio_s_artifact_puzzle_3d_mutations::{apply_puzzle3d_mutation,Puzzle3dMutation,Puzzle3dSnapshot};
use store::snapshot::ArtifactPack;

type Mounted=VcsArtifactApp<EditorApp<Puzzle3dPlayApp>>;
type World=(Box<Mounted>,OriginalFixtureScope);

fn corpus()->serde_json::Value{serde_json::from_str(include_str!("🔣️.json")).unwrap()}
fn tool(kind:&str)->String{corpus()["tools"][kind].as_str().unwrap().to_string()}
fn typed(row:&serde_json::Value)->Puzzle3dMutation{serde_json::from_value(row.clone()).unwrap()}

fn observed<T>(scope:&mut OriginalFixtureScope,context:&str,run:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->(T,RetainedCloneProgress){
    observed_or_failure(scope,context,run).unwrap_or_else(|failure|panic!("{context}: {failure:?}"))
}

fn observed_or_failure<T>(scope:&mut OriginalFixtureScope,context:&str,run:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->Result<(T,RetainedCloneProgress),OriginalTurnFailure>{
    let cx=scope.cx();let before=cx.retained_progress();
    let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||run(cx));
    let paid=cx.retained_progress();
    assert_eq!((heap.requested_bytes,heap.released_bytes),(paid.retained_capacity_bytes.checked_sub(before.retained_capacity_bytes).unwrap(),paid.released_bytes.checked_sub(before.released_bytes).unwrap()),"each original turn posts its actual heap changes: {heap:?} {context}");
    result.map(|value|(value,paid))
}

async fn world()->World{
    let mut scope=OriginalFixtureScope::admit();
    let mut app=Box::new(new_app_with_registry::<EditorApp<Puzzle3dPlayApp>>(||App{definition:create_puzzle3d_app(),examples:Vec::new()},semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),fixture_mounted_policy(),&mut fixture_identity()).await);
    app.bind_instance_id(1).await;
    laws::ensure_fixture_cancellation_issuer(&mut *app,scope.cx()).unwrap();
    (app,scope)
}

fn document(app:&World)->semio_framework_pack_json::Value{semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(app.0.snapshot().expect("snapshot").typed()))}
fn bytes(app:&World)->Vec<u8>{app.0.snapshot().expect("snapshot").encode_pack()}
fn cold_document(cold:&Puzzle3dSnapshot)->semio_framework_pack_json::Value{semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(cold))}

/// 📨️ Emits one mutation through the original emission and settles its publication; returns the terminal page text and whether it was a fault.
async fn emit(app:&mut World,verb:&str,mutation:Puzzle3dMutation)->(String,bool){
    let policy=fixture_mounted_policy();let mut identity=fixture_identity();
    let mut input=Some(OriginalEmissionInput::<EditorApp<Puzzle3dPlayApp>>{verb:verb.into(),meta:meta(protocol::LOCAL_ACTOR_ID),emit:Emit::mutations(vec![mutation])});
    let mut receipt=None;let mut admitted=false;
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
    let mut pages=0;let mut terminal=false;let mut fault=false;let mut awaiting=None;let mut text=String::new();
    for turn in 0..laws::OriginalFixtureCaller::maximum_turns(){
        let context=format!("publication turn {turn}: {}",app.0.typed_operation_diagnostic());
        let before=app.1.cx().retained_progress();
        let owner=&mut app.0;
        let turn_result=observed_or_failure(&mut app.1,&context,|cx|{
            let mut task=std::task::Context::from_waker(std::task::Waker::noop());let mut future=std::pin::pin!(owner.advance_typed_operation_publication(&mut identity,cx));
            match std::future::Future::poll(future.as_mut(),&mut task){std::task::Poll::Ready(result)=>result.map_err(Into::into),std::task::Poll::Pending=>panic!("publication suspended")}
        });
        if let Err(failure)=turn_result{panic!("{context}: {failure:?} AFTER: {}",app.0.typed_operation_diagnostic())}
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
        while app.0.take_typed_operation_completion().await.unwrap().is_some(){}
        if let Some(token)=awaiting.take(){if let Some(mounted)=app.0.tools.tool_operations.get(operation){assert!(mounted.result_page.as_ref().is_none_or(|page|page.token!=token)||mounted.result_page_retirement_pending());if mounted.result_page_retirement_pending(){awaiting=Some(token);continue}}if terminal{break}}
        let Some(mounted)=app.0.tools.tool_operations.get_mut(operation)else{break};
        let Some(mut page)=laws::present_fixture_mounted_page(mounted,policy.preparation,app.1.cx()).unwrap()else{continue};
        pages+=1;let token=page.token;terminal=matches!(page.lane,TypedOperationResultLane::Terminal|TypedOperationResultLane::Fault);fault|=matches!(page.lane,TypedOperationResultLane::Fault);
        if terminal{text=String::from_utf8_lossy(page.bytes()).into_owned()}
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns(){if page.terminal_is_empty(){break}observed(&mut app.1,"result page close",|cx|{let demand=page.next_close_demand(policy.close.maximum_copy_bytes)?;cx.with_retained_loan(policy.close,|same|semio_framework_job::close_original_retained_effect_step(same,demand,|effect|page.close_step(effect))).map(|_|())});}
        assert!(page.terminal_is_empty());assert!(mounted.acknowledge_result_page(token).unwrap());assert!(!mounted.acknowledge_result_page(token).unwrap());awaiting=Some(token);
    }
    assert!(terminal&&pages>0,"the original emission reaches a terminal page");
    (text,fault)
}

/// 🧾️ One edit over a seeded document: the document equals the cold result, one history entry is added, and undo restores the exact bytes; a refused edit changes nothing and says why.
async fn one_case(case:&serde_json::Value,shared:&[serde_json::Value]){
    let setup=case.get("setup").and_then(|rows|rows.as_array()).map_or(shared,|rows|rows.as_slice());
    let id=case["id"].as_str().unwrap();let policy=fixture_mounted_policy();
    let mut app=world().await;
    let mut cold=Puzzle3dSnapshot::default();
    for row in setup{let m=typed(row);apply_puzzle3d_mutation(&mut cold,&m).unwrap_or_else(|_|panic!("{id}: cold setup"));let (_,fault)=emit(&mut app,&tool(row["mutation"].as_str().unwrap()),m).await;assert!(!fault,"{id}: setup publishes");}
    if !setup.is_empty(){assert_eq!(document(&app),cold_document(&cold),"{id}: seeded document equals the cold result");}
    let before_bytes=bytes(&app);let before_log=app.0.history.command_log.len();
    let row=&case["mutation"];let m=typed(row);
    let mut cold_next=cold.clone();
    let verdict=apply_puzzle3d_mutation(&mut cold_next,&m);
    let (text,fault)=emit(&mut app,&tool(row["mutation"].as_str().unwrap()),m).await;
    match case["outcome"].as_str().unwrap(){
        "admitted"=>{
            assert!(verdict.is_ok()&&!fault,"{id}: admitted by the cold path and by the emission");
            assert_eq!(document(&app),cold_document(&cold_next),"{id}: document equals the cold result");
            assert_eq!(app.0.history.command_log.len(),before_log+1,"{id}: one history entry");
            assert_ne!(bytes(&app),before_bytes,"{id}: the edit changed the document");
            let instance=1;
            settle_history_verb(&mut *app.0,"undo",instance,policy,&mut fixture_identity(),app.1.cx()).await;
            assert_eq!(bytes(&app),before_bytes,"{id}: undo restores the document byte for byte");
            settle_history_verb(&mut *app.0,"redo",instance,policy,&mut fixture_identity(),app.1.cx()).await;
            assert_eq!(document(&app),cold_document(&cold_next),"{id}: redo restores the edit");
        },
        "refused"=>{
            let reason=verdict.expect_err("the cold path refuses");
            assert_eq!(bytes(&app),before_bytes,"{id}: a refused edit changes nothing");
            assert_eq!(app.0.history.command_log.len(),before_log,"{id}: a refused edit writes no history");
            assert!(fault||!text.is_empty(),"{id}: the refusal reaches a terminal page");
            assert!(text.contains(&format!("{reason:?}"))||reason.to_string().split('"').filter(|part|part.len()>1).all(|part|text.contains(part)),"{id}: the terminal page says why: {text}");
        },
        other=>panic!("{id}: unknown outcome {other}"),
    }
    close_registered_fixture_app(&mut *app.0,policy,app.1.cx()).expect("original caller paid app close");
}

#[test]
fn every_emission_case_publishes_and_undoes_with_exact_receipts(){
    let corpus=corpus();let setup=corpus["setup"].as_array().unwrap().clone();
    let mut failures=Vec::new();
    for case in corpus["cases"].as_array().unwrap(){
        let case=case.clone();let setup=setup.clone();
        let id=case["id"].as_str().unwrap().to_string();
        let joined=std::thread::Builder::new().name(id.clone()).stack_size(64<<20).spawn(move||futures_executor_block(one_case(&case,&setup))).unwrap().join();
        if let Err(payload)=joined{failures.push(format!("{id}: {}",payload.downcast_ref::<String>().cloned().or_else(||payload.downcast_ref::<&str>().map(|text|text.to_string())).unwrap_or_default().lines().next().unwrap_or("")))}
    }
    assert!(failures.is_empty(),"{} emission cases failed:\n{}",failures.len(),failures.join("\n"));
}

fn futures_executor_block<F:std::future::Future>(future:F)->F::Output{
    let mut future=std::pin::pin!(future);let mut task=std::task::Context::from_waker(std::task::Waker::noop());
    loop{if let std::task::Poll::Ready(value)=std::future::Future::poll(future.as_mut(),&mut task){return value}}
}
