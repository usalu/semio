//! 🌲️ Actual tree frontiers obey finite work loans and preserve every cancelled prefix.
use semio_framework_value_native_tree_engine::*;
use semio_framework_value_native_owned::owned::NativeReceiver;
use semio_framework_value_intrinsic::DslValue;
use semio_framework_value_testing_admission::{EffectBank,Wallet};
#[path="../../../../../../../🧪️testing/📥️admission/receiver-driver.rs"]
mod driver;
const BODY:usize=4096;
fn observe<T>(f:impl FnOnce()->T)->(T,(usize,usize)){semio_framework_value_testing_allocator::observe_retirement_allocations(f)}
#[test]
fn actual_tree_zero_work_quotes_heap_receipts_and_cancelled_prefixes(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🎟️work/🔣️.json")).unwrap();
 let oracle=serde_json::to_string(&fixture["input"]).unwrap();assert_eq!(serde_json::from_str::<serde_json::Value>(&oracle).unwrap(),fixture["input"]);
 for cut in std::iter::once(None).chain(fixture["cancelCuts"].as_array().unwrap().iter().map(|v|Some(v.as_u64().unwrap()))){
  let mut bank=EffectBank::new(Wallet::from_profile(&fixture["stock"]));let source=driver::admit(&mut bank,DslValue::from(&fixture["input"]));
  let(mut receiver,heap)=observe(NativeTreeReceiver::<DslValue,DslValue>::new);assert_eq!(heap,(0,0));
  match driver::receive_cut(&mut receiver,source.borrow(),&mut bank,BODY,cut){
   Ok(Some(value))=>{assert!(cut.is_none());assert_eq!(value,DslValue::from(&fixture["input"]));driver::retire(value,&mut bank)},
   Ok(None)=>assert!(cut.is_some()),
   Err(error)=>panic!("{error}"),
  }
  driver::close(&mut receiver,&mut bank,BODY);assert!(receiver.terminal_is_empty());assert_eq!(observe(||drop(receiver)).1,(0,0));driver::close_source(source,&mut bank);
 }
}
