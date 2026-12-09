use super::*;
use semio_framework_value_native_owned::DslValue;
use crate::driver as base;
#[path="📥️driver/🦀️.rs"]mod driver;
use driver::{fixture,bank,BODY};
struct OriginalStringSeed;
impl NativeReceiverSeed<DslValue,String,<String as NativeReceive<DslValue>>::Receiver> for OriginalStringSeed{fn seed(subset:bool)->Option<<String as NativeReceive<DslValue>>::Receiver>{if subset{<String as NativeReceive<DslValue>>::record_subset_receiver()}else{Some(<String as NativeReceive<DslValue>>::receiver())}}}
fn receiver()->NativeSharedReceiver<DslValue,String,<String as NativeReceive<DslValue>>::Receiver,OriginalStringSeed>{NativeSharedReceiver::new(false)}
#[test]
fn native_shared_original_receive_exact_prefix_cancellation_and_transfer(){let vectors=fixture();for law in vectors["cases"].as_array().unwrap(){let mut complete=0;for cut in 0..1000{let mut bank=bank();let original=base::admit(&mut bank,DslValue::String(law["original"].as_str().unwrap().to_owned()));let foreign=base::admit(&mut bank,DslValue::String(law["original"].as_str().unwrap().to_owned()));let(mut receiver,h)=crate::observe_retirement_allocations(receiver);assert_eq!(h,(0,0));let mut trace=base::Trace::default();let mut turns=0;while !receiver.output_ready()&&turns<cut{base::none(base::receive_traced(&mut receiver,original.borrow(),&mut bank,BODY,Some(1),None,&mut trace)).unwrap();turns+=1;if receiver.binding.is_some()&&!receiver.output_ready(){assert!(receiver.demands(foreign.borrow(),BODY,1<<20).is_err());}}if receiver.output_ready(){complete=turns;assert!(!receiver.child.reserved());assert!(receiver.retired_header.is_none());assert!(receiver.raw.is_none());let pointer=receiver.output.as_ref().unwrap().get().as_ptr();let value=base::receive_cut(&mut receiver,original.borrow(),&mut bank,BODY,None).unwrap().expect("an uncut receive publishes");assert_eq!(value.get().as_ptr(),pointer);assert_eq!(value.get(),law["expected"].as_str().unwrap());base::retire(value,&mut bank);}base::close(&mut receiver,&mut bank,BODY);base::close_source(original,&mut bank);base::close_source(foreign,&mut bank);if complete>0&&cut>complete{break}}assert!(complete>0)}}
#[test]
fn native_shared_original_callback_refusal_retains_paid_child_authority(){let mut bank=bank();let original=base::admit(&mut bank,DslValue::String("authored original".to_owned()));let mut receiver=receiver();let admitted=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));let mut trace=base::Trace{admit:Some(admitted.clone()),..Default::default()};for _ in 0..100{if receiver.phase==Phase::Receive{break}base::none(base::receive_traced(&mut receiver,original.borrow(),&mut bank,BODY,Some(1),None,&mut trace)).unwrap();}assert!(receiver.child.initialized());assert!(receiver.child.address().is_some());admitted.store(false,std::sync::atomic::Ordering::SeqCst);let mut refused=false;for _ in 0..100{if receiver.output_ready(){break}let before=receiver.child.address();if base::receive_traced(&mut receiver,original.borrow(),&mut bank,BODY,Some(1),None,&mut trace).is_err(){assert_eq!(receiver.child.address(),before);refused=true;break}}assert!(refused);assert!(!receiver.output_ready());admitted.store(true,std::sync::atomic::Ordering::SeqCst);base::close(&mut receiver,&mut bank,BODY);base::close_source(original,&mut bank);}

#[test]
fn pending_original_effect_gates_native_receiver_close(){
let recovery:serde_json::Value=serde_json::from_str(include_str!("../../../🏭️construction/📦️effect/🧪️fixtures/🛟️recovery/🔣️.json")).unwrap();
 let pending=recovery["cases"].as_array().unwrap().iter().find(|row|row["phase"]=="EffectStarted").unwrap();
 assert_eq!(pending["closeAllowed"],false);
 let law=fixture();let original=law["cases"][0]["original"].as_str().unwrap().to_owned();let pointer_source=DslValue::String(original);
 let mut bank=bank();let source=base::admit(&mut bank,pointer_source);let mut receiver=receiver();let mut trace=base::Trace::default();
 for _ in 0..1000{
  if receiver.output_ready(){break}
  base::none(base::receive_traced(&mut receiver,source.borrow(),&mut bank,BODY,Some(1),None,&mut trace)).unwrap();
  if receiver.advance_pending(){assert!(receiver.begin_close_demand().is_err());assert!(!receiver.closing)}else{assert!(receiver.begin_close_demand().is_ok())}
 }
 assert!(receiver.output_ready());assert!(!receiver.closing);
 base::close(&mut receiver,&mut bank,BODY);assert!(receiver.terminal_is_empty());drop(receiver);base::close_source(source,&mut bank);
}
