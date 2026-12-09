#[path="../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📽️projection/👁️post/🧪️testing/🦀️.rs"]
mod post_fixture;
use super::*;
use post_fixture::PostFixture;
use protocol::{PagedOneItemEdit,PagedOneItemEditStep};
use semio_framework_job_context::{Generation,OperationId,OriginalJobDecodeOwner,OriginalTurnFailure,OriginalTurnPrimary};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{ArtifactOwnedValueRetirementFactory,OwnedValueRetirementFactory};
use semio_framework_value_clone_source_testing::{FixtureSource,drive::drive};
use std::sync::Arc;

const EDIT_WORK:u64=1<<17;
fn caller_grant()->RetainedCloneGrant{
    RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<25,maximum_release_bytes:1<<25,maximum_depth:256}
}
fn source_stock()->RetainedCloneGrant{
    RetainedCloneGrant{maximum_items:1<<22,maximum_copy_bytes:1<<29,maximum_capacity_bytes:1<<29,maximum_release_bytes:1<<29,maximum_depth:256}
}
fn grant(demand:RetirementDemand)->RetainedCloneGrant{
    RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth}
}
fn progress(step:&PagedOneItemEditStep<IdmlMutation>)->RetainedCloneProgress{
    match step{
        PagedOneItemEditStep::Progress(p)|PagedOneItemEditStep::Complete(p,_)|PagedOneItemEditStep::CompleteRows(p,_)|PagedOneItemEditStep::CompleteOutcome(p,..)|PagedOneItemEditStep::RefusedOutcome(p,_)=>*p,
    }
}
struct IdmlEditFixture{
    event:FixtureSource<IdmlMutation>,
    before:FixtureSource<IdmlSnapshot>,
    post:PostFixture<IdmlSnapshot>,
    edit:protocol::MutationApplyEdit<IdmlSnapshot,IdmlMutation>,
    caller:OriginalJobFixtureCaller,
    decoder:OriginalJobDecodeOwner,
}
impl IdmlEditFixture{
    fn before(&self)->&IdmlSnapshot{self.before.borrow().get()}
    fn mutation(&self)->&IdmlMutation{self.event.borrow().get()}
    fn advance(&mut self,body:usize)->PagedOneItemEditStep<IdmlMutation>{
        let Self{before,event,post,edit,caller,decoder}=self;
        let mode=edit.post_mode();
        if let Some(demand)=post.turn_demand(mode,body).unwrap(){
            assert_eq!(post.prepare_turn(mode,body,Default::default()).unwrap(),Some(Default::default()));
            let progress=post.prepare_turn(mode,body,grant(demand)).unwrap().expect("quoted original post work");
            assert!(progress.fits(grant(demand)));
            return PagedOneItemEditStep::Progress(progress)
        }
        let before=before.borrow();
        let event=event.borrow();
        let required=edit.advance_demands(before,event,post.read_mode(mode).unwrap(),body,EDIT_WORK).unwrap();
        let grant=grant(required);
        for _ in 0..128{
            let mut produced=None;
            let result=caller.turn_with_decoder(caller_grant(),decoder,|cx|{
                let mut source_refusal=None;
                let opened=cx.with_native_receiving_quoted(&mut source_refusal,(grant,EDIT_WORK),|receiving,_|{
                    let access=post.access(mode)?;
                    let (denied,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||edit.advance(before,event,access,body,Default::default(),receiving));
                    assert_eq!(progress(&denied.unwrap()),Default::default());
                    assert!(!heap.overflowed);
                    assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
                    let access=post.access(mode)?;
                    let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||edit.advance(before,event,access,body,grant,receiving));
                    let receipt=result.as_ref().map_or_else(|failure|failure.retained_progress(),progress);
                    if (heap.requested_bytes,heap.released_bytes)!=(receipt.retained_capacity_bytes,receipt.released_bytes){eprintln!("DBG heap={:?} receipt={:?} grant={:?} ok={}",(heap.requested_bytes,heap.released_bytes),receipt,grant,result.is_ok());if let Err(f)=&result{eprintln!("DBGERR {f:?}");}}
                    assert!(!heap.overflowed);
                    assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));
                    assert!(receipt.fits(grant));
                    produced=Some(result);
                    Ok(())
                })?;
                if !opened{return Ok(None)}
                if let Some(source)=source_refusal.take().filter(|outcome|outcome.source_refusal.is_some()||outcome.call.is_err()){
                    return Err(OriginalTurnFailure{effects:Default::default(),primary:OriginalTurnPrimary::NativeSource(source),receipt_refusal:None,context_refusal:None,work_refusal:None})
                }
                match produced.take().expect("native receiving selected one IDML edit turn"){
                    Ok(step)=>{cx.consume_receiving_retained(grant,progress(&step))?;Ok(Some(step))},
                    Err(failure)=>{let effects=failure.retained_progress();cx.consume_receiving_retained(grant,effects)?;Err(OriginalTurnFailure{effects,primary:OriginalTurnPrimary::Receiving(failure),receipt_refusal:None,context_refusal:None,work_refusal:None})},
                }
            }).unwrap();
            if let Some(step)=result{return step}
        }
        panic!("original native receiving fixture did not open")
    }
    fn finish(mut self)->IdmlSnapshot{
        let issuer:Arc<dyn ArtifactOwnedValueRetirementFactory<IdmlMutation>>=Arc::new(OwnedValueRetirementFactory::default());
        self.edit.begin_close();
        let body=4096;
        for _ in 0..100_000{
            if self.edit.terminal_is_empty(){break}
            let demand=self.edit.close_demands(&issuer,body).unwrap();
            let work=self.edit.close_work_demand(&issuer,body).unwrap();
            drive(grant(demand),work,|effect|self.edit.close_step(&issuer,effect)).result.unwrap();
        }
        assert!(self.edit.terminal_is_empty(),"actual IDML edit closes under its original work");
        for _ in 0..100_000{
            if self.decoder.terminal_is_empty(){break}
            self.caller.turn(caller_grant(),|cx|cx.with_original_retirement(|cx|self.decoder.close_on_source(cx))).unwrap();
        }
        assert!(self.decoder.terminal_is_empty(),"actual native receiving closes");
        let stock=self.caller.stock();
        self.caller.retire(stock);
        self.post.into_inner()
    }
}
fn fixture(event:&IdmlMutation,original:IdmlSnapshot,post:IdmlSnapshot)->IdmlEditFixture{
    IdmlEditFixture{
        event:FixtureSource::from_owner(event.clone()),
        before:FixtureSource::from_owner(original),
        post:PostFixture::new(post),
        edit:Default::default(),
        caller:OriginalJobFixtureCaller::admit(OperationId(1),Generation(1),source_stock(),||Some(0),u64::MAX,1<<27),
        decoder:OriginalJobDecodeOwner::empty(),
    }
}
fn close_messages(rows:Vec<MutationMessage>){
    let mut ledger=MutationMessageLedgerRetirement::new(String::new(),rows);
    while !ledger.terminal_is_empty(){
        let demand=semio_framework_value::ErasedSnapshotRetirement::next_demand(&ledger,4096).unwrap();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
        ledger.close_step(grant).unwrap();
    }
}
fn inputs(corpus:&serde_json::Value,row:&serde_json::Value)->(IdmlSnapshot,IdmlMutation){let base=IdmlSnapshot{schema:"stdio.idml".into(),dom_version:corpus["base"]["domVersion"].as_str().unwrap().into(),parts:corpus["base"]["parts"].as_array().unwrap().iter().map(|part|crate::schema::IdmlPart{path:part["path"].as_str().unwrap().into(),bytes:part["text"].as_str().unwrap().as_bytes().to_vec()}).collect()};let mutation=if row["kind"]=="replacePart"{IdmlMutation::ReplacePart{path:row["path"].as_str().unwrap().into(),bytes:row["text"].as_str().unwrap().as_bytes().to_vec()}}else{let mut document=base.clone();if row["append"].is_object(){document.parts.push(crate::schema::IdmlPart{path:row["append"]["path"].as_str().unwrap().into(),bytes:row["append"]["bytes"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as u8).collect()});}if let Some(path)=row["removePath"].as_str(){document.parts.retain(|part|part.path!=path);}if let Some(order)=row["order"].as_array(){let before=document.parts;document.parts=order.iter().map(|index|before[index.as_u64().unwrap()as usize].clone()).collect();}IdmlMutation::ReplacePackage{document}};(base,mutation)}
fn close_inverse(rows:Vec<IdmlMutation>){let mut source=FixtureSource::from_owner(rows);while !source.terminal_is_empty(){source.close_once().unwrap();}}
fn execute(event:&IdmlMutation,original:IdmlSnapshot,initial_post:IdmlSnapshot,body:usize)->(IdmlSnapshot,Vec<IdmlMutation>,Vec<MutationMessage>,bool){
    let mut edit=fixture(event,original.clone(),initial_post);let mut answer=None;
    for _ in 0..1_000_000{match edit.advance(body){PagedOneItemEditStep::Progress(_)=>{},PagedOneItemEditStep::CompleteOutcome(_,inverse,messages)=>{answer=Some((inverse,messages,true));break},PagedOneItemEditStep::RefusedOutcome(_,messages)=>{answer=Some((Vec::new(),messages,false));break},_=>panic!("unexpected issuer result")}}
    let(inverse,messages,accepted)=answer.expect("IDML original retained issuer progress");
    assert_eq!(edit.before(),&original);assert_eq!(edit.mutation(),event);
    (edit.finish(),inverse,messages,accepted)
}
#[test]
fn genuine_generic_issuer_decides_preflights_inverts_and_commits_idml(){let corpus:serde_json::Value=serde_json::from_str(include_str!("../🧪️fixtures/🔣️.json")).unwrap();for row in corpus["cases"].as_array().unwrap(){for body in [1024,4096,65536]{let(base,mutation)=inputs(&corpus,row);let original=base.clone();let expected=protocol::ColdMutation::diff(&mutation,&base);let(post,mut inverse,rows,admitted)=execute(&mutation,base.clone(),base,body);assert_eq!(admitted,row["admitted"].as_bool().unwrap());if admitted{let target=protocol::apply_diff_cold(expected.diff(),&original).unwrap();assert_eq!(post,target);assert_eq!(inverse.is_empty(),!row["changed"].as_bool().unwrap());let mut restored=post.clone();for mutation in &inverse{let decision=protocol::ColdMutation::diff(mutation,&restored);restored=protocol::apply_diff_cold(decision.diff(),&restored).unwrap();}assert_eq!(restored,original);}else{assert_eq!(post,original);}if let Some(code)=row["diagnostic"].as_str(){assert!(rows.iter().any(|message|message.code.0==code));}close_messages(rows);close_inverse(std::mem::take(&mut inverse));}}}
#[test]
fn cancellation_closes_real_semantic_and_central_issuer_frontiers(){let corpus:serde_json::Value=serde_json::from_str(include_str!("../🧪️fixtures/🔣️.json")).unwrap();for cut in [0,1,5,50,100,250]{let(base,mutation)=inputs(&corpus,&corpus["cases"][0]);let original=base.clone();let event=mutation.clone();let mut edit=fixture(&mutation,base.clone(),base);for _ in 0..cut{match edit.advance(1024){PagedOneItemEditStep::Progress(_)=>{},PagedOneItemEditStep::CompleteOutcome(_,inverse,rows)=>{close_messages(rows);close_inverse(inverse);break},PagedOneItemEditStep::RefusedOutcome(_,rows)=>{close_messages(rows);break},_=>panic!("unexpected issuer frontier")}}assert_eq!(edit.before(),&original);assert_eq!(edit.mutation(),&event);edit.finish();}}
