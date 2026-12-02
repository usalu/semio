//! 🧺️ Original batch source Work admission through its public construction port.
use semio_os_store_one_item_publication::{ArtifactStoreBatchItemAuthority, ArtifactStoreBatchSource, ArtifactStoreBatchSourceOf, ArtifactStoreOneItemPreparation, ArtifactStoreOneItemPreparationRequest};
use semio_os_store_one_item::{ArtifactStoreOneItemFootprint, ArtifactStoreOneItemGrant};
use semio_os_store_command::HistoryLane;
use semio_framework_value::{ErasedSnapshotRetirement, NativeEncodeControl, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkPoll, OriginalRetirementFailure, ValueError};
use semio_framework_value::retained_clone::RetainedCloneBirthDemand;
use semio_framework_value::native_encoding::{OriginalWorkAuthority, OriginalWorkRecipient, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalSourceTurnIdentity};

struct Authority;
impl ArtifactStoreBatchItemAuthority<(),()> for Authority {
    type Input=u8;
    fn preflight(&self,_:&u8,_:HistoryLane)->Result<ArtifactStoreOneItemFootprint,String>{unreachable!()}
    fn begin_demand(&self,_:&u8,_:HistoryLane)->Result<RetainedCloneBirthDemand,ValueError>{unreachable!()}
    fn begin_copy_byte_demand(&self,_:&u8,_:HistoryLane)->Result<usize,ValueError>{unreachable!()}
    fn begin(&self,request:ArtifactStoreOneItemPreparationRequest<(),u8,()>,_:ArtifactStoreOneItemGrant)->Result<(Box<dyn ArtifactStoreOneItemPreparation<(),()>>,RetainedCloneProgress),(ValueError,ArtifactStoreOneItemPreparationRequest<(),u8,()>)>{let _=request;unreachable!()}
    fn input_retirement_birth_bytes(&self,_:&u8)->usize{unreachable!()}
    fn retire_input(&self,_:&mut Option<u8>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<(Box<dyn ErasedSnapshotRetirement>,RetainedCloneProgress),OriginalRetirementFailure>{unreachable!()}
    fn authority_retirement_work(&self)->Result<u64,ValueError>{Ok(1)}
    fn into_retirement_authorities(self)->[Option<semio_framework_value::FactoryAuthority>;2]{[None,None]}
}
struct BoundedWork;
impl OriginalWorkRecipient for BoundedWork {
    type Context<'turn,'source> = u64 where 'source:'turn;
    fn validate_context<'turn,'source>(&self, _: &u64) -> Result<(), ValueError> where 'source:'turn { Ok(()) }
    fn source_turn<'turn,'source>(&self, _: &u64) -> Option<OriginalSourceTurnIdentity> where 'source:'turn { None }
    fn admits<'reply,'turn,'source>(&mut self, limit: &mut u64, quote: OriginalWorkQuote<'reply>, observed: u64, additional: u64) -> OriginalWorkQuoteComplete<'reply> where 'source:'turn { quote.complete(Ok(observed.checked_add(additional).is_some_and(|total| total <= *limit))) }
    fn settle_partial<'reply,'turn,'source>(&mut self, _: &mut u64, check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source:'turn { check.complete(Ok(())) }
    fn recover_partial<'reply,'turn,'source>(&mut self, _: &mut u64, check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source:'turn { check.complete(Ok(())) }
}
#[test]
fn original_batch_source_backing_waits_for_selected_work() {
    let mut source=ArtifactStoreBatchSourceOf::<(),(),Authority>::new(Authority,Vec::with_capacity(2),None,None);
    let law:serde_json::Value=serde_json::from_str(include_str!("../../🔣️batch-source-work.json")).unwrap();
    let bytes=source.inputs.capacity();
    assert!(bytes>0);
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:bytes,maximum_depth:8};
    assert_eq!(source.next_close_work(grant.maximum_copy_bytes).unwrap(),law["quote"].as_u64().unwrap());
    let mut observer=|_|true;
    let mut native=NativeEncodeControl::new_retained(&mut observer);
    let mut issuer=OriginalWorkAuthority::new(BoundedWork);
    let mut denied=0;
    let blocked=issuer.with_loan(&mut denied,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,source.next_close_work(grant.maximum_copy_bytes).unwrap(),|_,effect|source.close_step(effect)))).unwrap().unwrap();
    assert!(blocked.is_none());
    assert_eq!(source.inputs.capacity(),bytes);
    let short=RetainedCloneGrant{maximum_release_bytes:bytes-1,..grant};
    let mut physical_budget=1;
    let poll=issuer.with_loan(&mut physical_budget,|loan|native.with_work_recipient(loan,|native|native.with_effect(short,source.next_close_work(short.maximum_copy_bytes).unwrap(),|_,effect|source.close_step(effect)))).unwrap().unwrap().unwrap();
    let RetainedWorkPoll::Complete(turn)=poll else {panic!("physically denied close stayed pending")};
    assert_eq!(turn.work,u128::from(law["deniedWork"].as_u64().unwrap()));
    assert_eq!(turn.result.unwrap().progress(),Default::default());
    assert_eq!(source.inputs.capacity(),bytes);
    let mut budget=1;
    let poll=issuer.with_loan(&mut budget,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,source.next_close_work(grant.maximum_copy_bytes).unwrap(),|_,effect|source.close_step(effect)))).unwrap().unwrap().unwrap();
    let RetainedWorkPoll::Complete(turn)=poll else {panic!("funded source close stayed pending")};
    assert_eq!(turn.work,u128::from(law["fundedWork"].as_u64().unwrap()));
    assert_eq!(turn.result.unwrap().progress().released_bytes,bytes);
    assert_eq!(source.inputs.capacity(),0);
    let mut budget=1;
    let poll=issuer.with_loan(&mut budget,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,source.next_close_work(grant.maximum_copy_bytes).unwrap(),|_,effect|source.close_step(effect)))).unwrap().unwrap().unwrap();
    let RetainedWorkPoll::Complete(turn)=poll else {panic!("authority return stayed pending")};
    assert_eq!(turn.work,1);
    assert!(turn.result.is_ok());
    assert!(source.terminal_is_empty());
}

#[test]
fn cancelled_single_input_returns_original_before_funded_backing_release(){
    let row:serde_json::Value=serde_json::from_str(include_str!("../../../📦️input-pages/🧪️tests/🔣️cancel-single.json")).unwrap();
    let original=row["original"].as_u64().unwrap();
    let denied_work=row["deniedWork"].as_u64().unwrap();
    let accepted_work=row["acceptedWork"].as_u64().unwrap();
    let mut pages=semio_os_store_one_item_publication::ArtifactMutationPages::new(1).unwrap();
    let full=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:8};
    let page=pages.admit_page(full).unwrap();
    let directory=pages.directory_bytes();
    pages.push(original).unwrap();
    let mut output=None;
    let mut wallet=semio_framework_value::AuthoringWallet::self_funded();
    let denied=wallet.run(full,denied_work,|effect|pages.return_single(&mut output,effect)).unwrap().unwrap().output.unwrap();
    assert!(denied.is_none());assert_eq!(pages.len(),1);assert_eq!(output,None);
    let returned=wallet.run(full,accepted_work,|effect|pages.return_single(&mut output,effect)).unwrap().unwrap().output.unwrap().unwrap();
    assert_eq!(output,Some(original));assert_eq!(returned.copied_items,row["expectedItems"].as_u64().unwrap() as usize);
    let mut released=0;
    while !pages.terminal_is_empty(){let step=wallet.run(full,accepted_work,|effect|pages.close_empty_step(effect)).unwrap().unwrap().output.unwrap();released+=step.released_bytes;}
    assert_eq!(released,page.retained_capacity_bytes+directory);
}

