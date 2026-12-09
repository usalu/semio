//! 📥️ Default producers obey finite work, grants, denial, refusal and every cancelled prefix through the shared receiver driver.
use semio_framework_value_native_default::{NativeDefault,NativeDefaultCursor,NativeDefaultValue};
use semio_framework_value_native_owned::*;
use semio_framework_value_native_owned::owned::NativeReceiver;
use semio_framework_value_native_owned::native_decoding::{OriginalEffectReply,OriginalEffectReplyComplete,OriginalReceivingPrimary};
use semio_framework_value_native_owned::retirement::RetireOwned;
use semio_framework_value_testing_admission::{EffectBank,Wallet,session_nested,session_open};
use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
#[path="../../../../../🧪️testing/📥️admission/receiver-driver.rs"]mod driver;
#[path="../../../../../🧪️testing/📥️admission/default-receiver.rs"]mod default_receiver;
use default_receiver::DefaultReceiver;
const BODY:usize=4096;
fn law()->serde_json::Value{serde_json::from_str(include_str!("../📐️.json")).unwrap()}
fn bank()->EffectBank{EffectBank::new(Wallet::from_profile(&law()["stock"]))}
fn run<T:NativeDefault>(cut:Option<u64>,fault:Option<u128>,check:impl FnOnce(&T))->(Result<(),String>,driver::Trace){
 let mut bank=driver::bank();let source=driver::admit(&mut bank,DslValue::Null);let mut receiver=DefaultReceiver(T::default_cursor());let mut trace=driver::Trace::default();
 let received=driver::receive_traced::<DslValue,T,_>(&mut receiver,source.borrow(),&mut bank,BODY,cut,fault,&mut trace);
 let outcome=match received{Ok(Some(value))=>{assert!(cut.is_none());check(&value);driver::retire(value,&mut bank);Ok(())},Ok(None)=>{assert!(cut.is_some());Ok(())},Err(error)=>Err(error)};
 driver::close(&mut receiver,&mut bank,BODY);assert!(receiver.terminal_is_empty());drop(receiver);driver::close_source(source,&mut bank);(outcome,trace)
}
fn work(trace:&driver::Trace)->u128{trace.advance.iter().sum::<u128>()+trace.take}
#[test]fn actual_native_default_array_and_tuple_are_owned_phased_and_match_independent_serde(){let law=law();run::<[f64;3]>(None,None,|v|assert_eq!(serde_json::to_value(v).unwrap(),law["smallArray"])).0.unwrap();run::<(String,bool)>(None,None,|v|assert_eq!(serde_json::to_value(v).unwrap(),law["tuple"])).0.unwrap();for cut in law["cancelCuts"].as_array().unwrap(){run::<[String;3]>(Some(cut.as_u64().unwrap()),None,|_|{}).0.unwrap();}}
#[test]fn refused_array_allocation_leaves_the_default_failed_until_its_paid_close(){let law=law();for(outcome,trace)in[run::<[String;3]>(None,Some(1),|_|{}),run::<[f64;3]>(None,Some(1),|_|{})]{outcome.unwrap();assert!(trace.shapes.iter().any(|shape|shape[1]>0));}assert_eq!(law["smallArray"].as_array().unwrap().len(),3);}
#[test]fn actual_native_default_large_zero_sized_array_cannot_collapse_into_one_cpu_turn(){let law=law();let(outcome,trace)=run::<[();4097]>(None,None,|v|{assert_eq!(v.len(),law["largeZeroSizedCount"].as_u64().unwrap()as usize);assert_eq!(serde_json::to_value(v.iter().collect::<Vec<_>>()).unwrap(),serde_json::json!(vec![serde_json::Value::Null;4097]));});outcome.unwrap();assert!(work(&trace)>=u128::from(law["minimumLargeWork"].as_u64().unwrap()));}
#[test]fn actual_native_empty_array_default_returns_the_real_empty_value(){let law=law();run::<[u8;0]>(None,None,|value|assert_eq!(serde_json::to_value(value).unwrap(),law["emptyArray"])).0.unwrap();}
#[test]fn actual_default_leaf_payload_writes_differ_from_empty_owner_headers(){
 let law=law();
 macro_rules! check{($ty:ty,$kind:literal,$expected:expr)=>{{
  let(outcome,trace)=run::<$ty>(None,None,|value|{assert_eq!(*value,$expected);assert_eq!(serde_json::to_value(value).unwrap(),law["freshDefaultValues"][$kind]);});outcome.unwrap();
  assert_eq!(trace.shapes[0][0],std::mem::size_of::<Option<$ty>>());assert_eq!(trace.advance,vec![1]);
 }};}
 check!(bool,"bool",false);check!(u64,"u64",0);check!(f64,"f64",0.0);check!(String,"string",String::new());check!((),"unit",());
}
#[test]fn zero_work_default_does_not_start_original_effect(){
 let f:serde_json::Value=serde_json::from_str(include_str!("🧫️admission/🔣️.json")).unwrap();
 for row in f["cases"].as_array().unwrap().iter().filter(|r|r["kind"]=="boolean"&&r["budget"]==0){
  let mut bank=bank();let mut cursor=<bool as NativeDefault>::default_cursor();let budget=row["budget"].as_u64().unwrap();let g=bank.loan(1,BODY);let mut answer=None;
  let((poll,_),heap)=observe(||bank.run(g,budget,|effect|{let reply=OriginalEffectReply::borrow(&mut answer).unwrap();drop(cursor.advance_local(BODY,effect,reply).unwrap());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<(),ValueError>(()),work:effect.performed_work()})}));
  let RetainedWorkPoll::Complete(turn)=poll else{panic!("zero-work default stayed pending")};turn.result.unwrap();assert_eq!(turn.work,0);assert_eq!(bank.take_admitted(),None);assert_eq!(answer.unwrap().unwrap().progress(),Default::default());assert_eq!(heap,(0,0));assert!(!cursor.output_ready());assert!(cursor.terminal_is_empty());
 }
}
#[test]fn default_effect_honors_both_original_grants(){let f:serde_json::Value=serde_json::from_str(include_str!("🧫️grants/🔣️.json")).unwrap();let parse=|row:&serde_json::Value|{let a=row.as_array().unwrap();RetainedCloneGrant{maximum_items:a[0].as_u64().unwrap() as usize,maximum_copy_bytes:a[1].as_u64().unwrap() as usize,maximum_capacity_bytes:a[2].as_u64().unwrap() as usize,maximum_release_bytes:a[3].as_u64().unwrap() as usize,maximum_depth:a[4].as_u64().unwrap() as usize}};for row in f["cases"].as_array().unwrap(){let actual=parse(&row["caller"]).restricted_by(parse(&row["recipient"]));assert_eq!(actual,parse(&row["expected"]));}}
#[test]fn nested_refusal_before_any_original_effect_leaves_default_retryable(){
 let f:serde_json::Value=serde_json::from_str(include_str!("🧫️outcome/🔣️.json")).unwrap();assert_eq!(f["cases"].as_array().unwrap().iter().find(|c|c["outcome"]=="pre_effect_refusal").unwrap()["retryable"],true);
 let mut bank=bank();let mut cursor=<bool as NativeDefault>::default_cursor();session_open(&mut bank);let g=bank.loan(1,BODY);
 let poll=session_nested(&mut bank,g,|control,witness|cursor.advance_nested(control,witness,BODY,1,g));let RetainedWorkPoll::Complete(turn)=poll else{panic!("nested default refusal stayed pending")};assert_eq!(turn.work,0);assert!(turn.result.is_err());assert!(!cursor.output_ready());
 assert_eq!(cursor.demands(BODY,1).unwrap(),<bool as NativeDefaultValue>::default_demand());assert_eq!(<bool as NativeDefaultValue>::default_work_demand().unwrap(),1);
 assert!(cursor.terminal_is_empty());drop(cursor);run::<bool>(None,None,|value|assert!(!value)).0.unwrap();
}
struct Overrun(bool);
impl RetireOwned for Overrun{type RetirementCursor=<bool as RetireOwned>::RetirementCursor;fn retirement_seed(self)->Self::RetirementCursor{self.0.retirement_seed()}fn controlled_retirement_supported()->bool{true}}
impl NativeDefaultValue for Overrun{
 fn default_demand()->RetirementDemand{<bool as NativeDefaultValue>::default_demand()}
 fn default_work_demand()->Result<u64,ValueError>{Ok(1)}
 fn admit_default<'r>(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalReceivingPrimary>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{if !effect.performed(2)?{return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"default exceeded its original work").into())))}*output=Some(Overrun(false));Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
 fn recover_default<'r>(_:&mut Option<Self>,_:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalReceivingPrimary>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{Ok(reply.pending())}
}
impl NativeDefault for Overrun{type Cursor=semio_framework_value_native_default::NativeDefaultValueCursor<Self>;fn default_cursor()->Self::Cursor{semio_framework_value_native_default::NativeDefaultValueCursor::new()}}
/// 🛟️ A refused original work settlement is a failure outcome: no output is published, and the cursor closes empty.
#[test]fn refused_default_work_settlement_keeps_output_unready_for_paid_close(){
 let f:serde_json::Value=serde_json::from_str(include_str!("🧫️outcome/🔣️.json")).unwrap();assert_eq!(f["cases"].as_array().unwrap().iter().find(|c|c["outcome"]=="failure").unwrap()["ready"],false);
 let mut bank=bank();let mut cursor=<Overrun as NativeDefault>::default_cursor();let g=bank.loan(1,BODY);let mut answer=None;
 let((poll,_),_)=observe(||bank.run(g,1,|effect|{let before=effect.performed_work();let reply=OriginalEffectReply::borrow(&mut answer).unwrap();drop(cursor.advance_local(BODY,effect,reply).unwrap());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<(),ValueError>(()),work:effect.performed_work()-before})}));
 let RetainedWorkPoll::Complete(turn)=poll else{panic!("overrun default stayed pending")};turn.result.unwrap();assert!(answer.unwrap().is_err());assert!(!cursor.output_ready());assert!(cursor.terminal_is_empty());
}
