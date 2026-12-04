//! 🧪️ Exact finite-depth close of a real fallible mapped receiver.
use semio_framework_value_native_owned_try_map::{NativeReceiveTryMap,NativeTryMappedReceiver};
use semio_framework_value_native_owned::{RetainedCloneGrant,ValueError};
use semio_framework_value_native_owned::{DslValue,RetainedCloneProgress,RetainedWorkPoll,native_decoding::{NativeDecodeControl,NativeReceiver}};
#[path="../../../../🧪️testing/📥️admission/receiver-driver.rs"]
mod driver;
#[derive(semio_framework_value_derive::RetireOwned)]
#[value(crate="semio_framework_value_native_owned")]
struct Checked(String);
impl NativeReceiveTryMap<String> for Checked{fn try_from_native(value:&String,_:&mut NativeDecodeControl<'_>)->Result<Self,ValueError>{Ok(Self(value.clone()))}}
#[test]
fn exact_depth_closes_the_real_retained_inner_slot(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("depth.json")).unwrap();
 let body=fixture["body"].as_u64().unwrap() as usize;
 let mut bank=driver::bank();
 let source=driver::admit(&mut bank,DslValue::String(fixture["input"].as_str().unwrap().into()));
 let mut receiver=NativeTryMappedReceiver::<DslValue,String,Checked>::new();
 driver::none(driver::receive_cut(&mut receiver,source.borrow(),&mut bank,body,Some(fixture["cut"].as_u64().unwrap()))).unwrap();
 assert!(!receiver.terminal_is_empty());
 let start=receiver.begin_close_demand().unwrap();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:start.copy_bytes,maximum_capacity_bytes:start.capacity_bytes,maximum_release_bytes:start.release_bytes,maximum_depth:start.depth};
 let ((poll,_),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run(grant,1,|effect|driver::settle(effect,|effect,reply|receiver.begin_close_into(effect,reply))));
 let RetainedWorkPoll::Complete(turn)=poll else{panic!("mapped close start must settle")};
 let progress=turn.result.unwrap().progress();assert_ne!(progress,RetainedCloneProgress::default());assert_eq!(bank.take_admitted(),Some(true));bank.post(progress,grant,heap);
 let outer=receiver.close_demands(body).unwrap();
 assert_eq!(outer.depth,fixture["closeDepth"].as_u64().unwrap() as usize);
 driver::close(&mut receiver,&mut bank,body);assert!(receiver.terminal_is_empty());drop(receiver);driver::close_source(source,&mut bank);
}
