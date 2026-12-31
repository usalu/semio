use super::*;
use semio_framework_value_factory::OwnedValueRetirementFactory;
use semio_framework_value::retained_clone::RetainedCloneClose;
use crate::effect::{bank,finish,settled,with_effect};
use semio_framework_value_testing_admission::EffectBank;
use semio_framework_trace::observe_heap_allocations_on_this_thread as observe;
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes.max(4096),maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn checked<T>(bank:&mut EffectBank,g:RetainedCloneGrant,call:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->(T,RetainedCloneProgress))->T{let(((value,p),heap),_)=with_effect(bank,g,1<<20,|effect|observe(||call(effect)));assert!(p.fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes));value}
fn close_value<T:semio_framework_value::retirement::RetireOwned>(bank:&mut EffectBank,value:T){let mut value=Some(value);let mut close=RetainedCloneClose::default();for _ in 0..10000{if value.is_none()&&close.is_empty(){return;}let g=grant(close.next_owner_demands::<T>(value.is_some(),&None,4096).unwrap());checked(bank,g,|e|{let p=if let Some(step)=close.begin_granted(&mut value,e).result.unwrap(){step}else{settled(close.step_granted(4096,e)).result.unwrap()};((),p.progress())});}panic!("original fixture owner remains");}
fn retire_slots(bank:&mut EffectBank,ledger:&mut ArtifactHistoryLedger<Vec<String>>){while ledger.retained_terminal_slot_count()>0{let g=RetainedCloneGrant{maximum_items:1,maximum_depth:1,..Default::default()};let(visibility,progress)=ledger.retire_terminal_slot(g).unwrap();if let Some(visibility)=visibility{close_authority(bank,visibility);}assert!(progress.fits(g));}}
fn close_authority(bank:&mut EffectBank,view:Arc<dyn semio_framework_value::FactoryRetirement>){let mut authority=FactoryAuthority::new(view);for _ in 0..10000{if authority.terminal_is_empty(){return;}let g=grant(authority.demands(4096).unwrap());checked(bank,g,|e|{let step=settled(authority.step(4096,e)).result.unwrap();((),step.progress())});}panic!("visibility authority remains");}
#[test]
fn original_history_input_returns_same_backing_and_captured_issuer(){
 let mut bank=bank();
 let corpus:serde_json::Value=serde_json::from_str(include_str!("./🧫️fixtures/🔣️.json")).unwrap();
 for case in corpus["cases"].as_array().unwrap(){let original:Vec<String>=serde_json::from_value(case["operations"].clone()).unwrap();let backing=original.as_ptr();let mut ledger=ArtifactHistoryLedger::new();ledger.try_push(original).unwrap();let key=ledger.retained_read_key_at(0).unwrap();let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<Vec<String>>>=Arc::new(OwnedValueRetirementFactory::<Vec<String>>::default());let g=grant(OriginalHistorySource::<Vec<String>>::constructor_demand());let mut source=checked(&mut bank,g,|_|OriginalHistorySource::admit(key,&factory,g).unwrap().unwrap());let mut projections=Vec::new();
  for it in 0..64{assert!(it<63,"history root retention stayed pending");let d=source.root_demands(&ledger,4096).unwrap();let g=grant(d);for axis in 0..5{let mut denied=g;match axis{0=>denied.maximum_items=0,1 if d.copy_bytes>0=>denied.maximum_copy_bytes=d.copy_bytes-1,2 if d.capacity_bytes>0=>denied.maximum_capacity_bytes-=1,3 if d.release_bytes>0=>denied.maximum_release_bytes-=1,4 if d.depth>0=>denied.maximum_depth-=1,_=>continue};checked(&mut bank,denied,|e|{let turn=source.advance_root(&mut ledger,e);assert_eq!(turn.work,0);let step=turn.result.unwrap();assert_eq!(step.progress(),Default::default());((),step.progress())});assert_eq!(source.root_demands(&ledger,4096).unwrap(),d);}let complete=checked(&mut bank,g,|e|{let turn=source.advance_root(&mut ledger,e);let _work=turn.work;let step=turn.result.unwrap();(matches!(step,RetainedCloneStep::Complete(_)),step.progress())});if complete{break;}}
  assert_eq!(source.borrow_original().unwrap().get().as_ptr(),backing);
  for index in case["readOrder"].as_array().unwrap(){let index=index.as_u64().unwrap()as usize;let mut output=OriginalHistoryInput::<String>::default();for _ in 0..16{let d=source.projection_demands(&ledger,4096,&output,index+1,|rows|&rows[index]).unwrap();let g=grant(d);for axis in 0..5{let mut denied=g;match axis{0=>denied.maximum_items=0,1 if d.copy_bytes>0=>denied.maximum_copy_bytes=d.copy_bytes-1,2 if d.capacity_bytes>0=>denied.maximum_capacity_bytes-=1,3 if d.release_bytes>0=>denied.maximum_release_bytes-=1,4 if d.depth>0=>denied.maximum_depth-=1,_=>continue};let((turn,heap),_)=with_effect(&mut bank,denied,1<<20,|e|observe(||source.advance(&mut ledger,&mut output,index+1,|rows|&rows[index],e)));assert_eq!(turn.work,0);let step=turn.result.unwrap();assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(source.projection_demands(&ledger,4096,&output,index+1,|rows|&rows[index]).unwrap(),d);}
   checked(&mut bank,g,|e|{let turn=source.advance(&mut ledger,&mut output,index+1,|rows|&rows[index],e);let _work=turn.work;let step=turn.result.unwrap();((),step.progress())});if output.is_some(){break;}}
   let projection=output.take().unwrap();assert_eq!(projection.borrow().unwrap().get().as_ptr(),ledger.get(0).unwrap()[index].as_ptr());projections.push(projection);
  }
  let actual:Vec<&str>=projections.iter().map(|p|p.borrow().unwrap().get().as_str()).collect();assert_eq!(serde_json::to_value(actual).unwrap(),case["expected"]);source.begin_close();for mut p in projections{for _ in 0..10000{if p.terminal_is_empty(){break;}let g=grant(p.close_demand(4096).unwrap());checked(&mut bank,g,|e|{let step=settled(p.close_step(4096,e)).result.unwrap();((),step.progress())});}assert!(p.terminal_is_empty());}
  for _ in 0..10000{if source.terminal_is_empty(){break;}let g=grant(source.close_demands(&ledger,4096).unwrap());checked(&mut bank,g,|e|{let turn=source.close_step(&mut ledger,e);let _work=turn.work;let step=turn.result.unwrap();((),step.progress())});}assert!(source.terminal_is_empty());assert_eq!(ledger.get(0).unwrap().as_ptr(),backing);assert!(ledger.get_mut(0).is_some());close_value(&mut bank,ledger.pop().unwrap());while ledger.retained_terminal_slot_count()>0{let g=RetainedCloneGrant{maximum_items:1,maximum_depth:1,..Default::default()};let(visibility,progress)=ledger.retire_terminal_slot(g).unwrap();assert!(progress.fits(g));if let Some(visibility)=visibility{close_authority(&mut bank,visibility);}}while !ledger.backing_is_empty(){let g=RetainedCloneGrant{maximum_items:1,maximum_release_bytes:ledger.next_empty_page_release_byte_demand().unwrap(),maximum_depth:1,..Default::default()};checked(&mut bank,g,|_|{let step=ledger.release_empty_page(g).unwrap();((),step.progress())});}let mut issuer=FactoryAuthority::new(factory);while !issuer.terminal_is_empty(){let g=grant(issuer.demands(4096).unwrap());checked(&mut bank,g,|e|{let step=settled(issuer.step(4096,e)).result.unwrap();((),step.progress())});}
 }
 finish(bank);
}
#[test]
fn original_history_input_cancellation_restores_each_partial_birth_and_waits_for_live_producer(){
 let mut bank=bank();
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 let cancellation=&law["cancellation"];
 let expected=&cancellation["expected"];
 for cutoff in 0..cancellation["fundedFrontiers"].as_u64().unwrap(){let original=vec![cancellation["original"].as_str().unwrap().repeat(cancellation["repeat"].as_u64().unwrap() as usize)];let pointer=original[0].as_ptr();let mut ledger=ArtifactHistoryLedger::new();ledger.try_push(original).unwrap();let key=ledger.retained_read_key_at(0).unwrap();let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<Vec<String>>>=Arc::new(OwnedValueRetirementFactory::<Vec<String>>::default());let g=grant(OriginalHistorySource::<Vec<String>>::constructor_demand());let mut source=checked(&mut bank,g,|_|OriginalHistorySource::admit(key,&factory,g).unwrap().unwrap());let mut output=OriginalHistoryInput::<String>::default();
  for _ in 0..cutoff{let g=grant(source.projection_demands(&ledger,4096,&output,1,|ops|&ops[0]).unwrap());checked(&mut bank,g,|e|{let turn=source.advance(&mut ledger,&mut output,1,|ops|&ops[0],e);let _work=turn.work;let step=turn.result.unwrap();((),step.progress())});}
  source.begin_close();let mut waited=output.is_none();for _ in 0..10000{if source.terminal_is_empty(){break;}let g=grant(source.close_demands(&ledger,4096).unwrap());let((turn,heap),_)=with_effect(&mut bank,g,1<<20,|e|observe(||source.close_step(&mut ledger,e)));let _work=turn.work;match turn.result{Ok(step)if step.progress()==RetainedCloneProgress::default()&&output.is_some()=>{assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let p=output.as_mut().unwrap();assert_eq!(p.borrow().unwrap().get().as_ptr(),pointer);while !p.terminal_is_empty(){let g=grant(p.close_demand(4096).unwrap());checked(&mut bank,g,|e|{let step=settled(p.close_step(e)).result.unwrap();((),step.progress())});}output.vacate();waited=true;},Ok(step)=>{assert!(step.progress().fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));},Err(error)=>{assert_eq!(error.kind,ValueRefusalKind::WorkLimit);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let p=output.as_mut().expect("producer holds the original projection");assert_eq!(p.borrow().unwrap().get().as_ptr(),pointer);while !p.terminal_is_empty(){let g=grant(p.close_demand(4096).unwrap());checked(&mut bank,g,|e|{let step=settled(p.close_step(e)).result.unwrap();((),step.progress())});}output.vacate();waited=true;}}}
  assert_eq!(source.terminal_is_empty(),expected["sourceEmpty"].as_bool().unwrap());assert_eq!(waited,expected["producerReturned"].as_bool().unwrap());assert_eq!(ledger.get(0).unwrap()[0].as_ptr()==pointer,expected["originalRestored"].as_bool().unwrap());close_value(&mut bank,ledger.pop().unwrap());while ledger.retained_terminal_slot_count()>0{let g=RetainedCloneGrant{maximum_items:1,maximum_depth:1,..Default::default()};let(visibility,progress)=ledger.retire_terminal_slot(g).unwrap();assert!(progress.fits(g));if let Some(visibility)=visibility{close_authority(&mut bank,visibility);}}while !ledger.backing_is_empty(){let g=RetainedCloneGrant{maximum_items:1,maximum_release_bytes:ledger.next_empty_page_release_byte_demand().unwrap(),maximum_depth:1,..Default::default()};checked(&mut bank,g,|_|{let step=ledger.release_empty_page(g).unwrap();((),step.progress())});}let mut issuer=FactoryAuthority::new(factory);while !issuer.terminal_is_empty(){let g=grant(issuer.demands(4096).unwrap());checked(&mut bank,g,|e|{let step=settled(issuer.step(4096,e)).result.unwrap();((),step.progress())});}
 }
 finish(bank);
}


#[test]
fn original_history_slot_feeds_bounded_spr_and_returns_the_same_owner() {
 use semio_framework_dsl_record::native_encoding::{FieldProjectionSource, FieldProjectionView};
 use semio_os_spr::history::BorrowedProjectedOperation;
 struct TextProjection<'a>(&'a str);
 impl FieldProjectionSource for TextProjection<'_> {
  fn projection_identity(&self)->usize { self.0.as_ptr() as usize }
  fn projection_view(&self,path:&[usize])->Result<FieldProjectionView<'_>,ValueError> {
   match path { []=>Ok(FieldProjectionView::Record(&[1])), [0]=>Ok(FieldProjectionView::IntrinsicText(self.0)), _=>Err(ValueError::invariant("original text projection path changed")) }
  }
 }
 fn hex(bytes:&[u8])->String { bytes.iter().map(|byte|format!("{byte:02x}")).collect() }
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/history-spr-source.json")).unwrap();
 let mut bank=bank();
 for row in law["cases"].as_array().unwrap() {
  let original=row["text"].as_str().unwrap().repeat(row["repeat"].as_u64().unwrap() as usize);
  for width in law["widths"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as usize).filter(|width|original.len()<1000||*width==64) {
   for cut in law["cancelTurns"].as_array().unwrap().iter().map(|n|Some(n.as_u64().unwrap() as usize)).chain([Some(usize::MAX),None]) {
    let mut ledger=ArtifactHistoryLedger::new();
    ledger.try_push(vec![original.clone()]).unwrap();
    let key=ledger.retained_read_key_at(0).unwrap();
    let backing=ledger.get(0).unwrap()[0].as_ptr();
    let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<Vec<String>>>=Arc::new(OwnedValueRetirementFactory::<Vec<String>>::default());
    let g=grant(OriginalHistorySource::<Vec<String>>::constructor_demand());
    let mut source=checked(&mut bank,g,|_|OriginalHistorySource::admit(key,&factory,g).unwrap().unwrap());
    for _ in 0..10000 {
     let d=source.root_demands(&ledger,4096).unwrap(); let g=grant(d);
     let done=checked(&mut bank,g,|effect|{let turn=source.advance_root(&mut ledger,effect);let step=turn.result.unwrap();(matches!(step,RetainedCloneStep::Complete(_)),step.progress())});
     if done {break;}
    }
    assert!(source.borrow_original().is_ok());
    assert!(ledger.get_mut(0).is_none());
    let frontier=[17u64,18,19,20];
    let mut cursor={let root=source.borrow_original().unwrap();let projected=TextProjection(root.get()[0].as_str());assert_eq!(projected.0.as_ptr(),backing);BorrowedProjectedOperation::new(&projected,frontier,semio_os_pack::pack_rt::BorrowedWireValue::RECORD)};
    let mut output=Vec::new();
    for index in 0..2_000_000 {
     if cut==Some(index)||(cut==Some(usize::MAX)&&!output.is_empty())||cursor.is_complete(){break;}
     let mut d=cursor.advance_demands().unwrap();d.depth=d.depth.max(1);let g=grant(d);let denied=RetainedCloneGrant{maximum_items:0,..g};
     let root=source.borrow_original().unwrap();let projected=TextProjection(root.get()[0].as_str());let mut denied_out=[73u8;64];
     checked(&mut bank,denied,|effect|{let step=cursor.advance(&projected,frontier,&mut denied_out[..width],effect).unwrap();assert_eq!(step.written,0);((),step.progress)});
     assert_eq!(denied_out,[73u8;64]);
     let mut bytes=[0u8;64];let step=checked(&mut bank,g,|effect|{let step=cursor.advance(&projected,frontier,&mut bytes[..width],effect).unwrap();let progress=step.progress;(step,progress)});
     output.extend_from_slice(&bytes[..step.written]);
    }
    if cut.is_none(){assert!(cursor.is_complete());let mut hash=semio_framework_hash::Sha256::new();hash.update(&output);assert_eq!(hex(&hash.finalize()),row["frameSha256"].as_str().unwrap());if let Some(golden)=row["frameHex"].as_str().filter(|value|!value.is_empty()){assert_eq!(hex(&output),golden);}}
    while !cursor.terminal_is_empty(){let mut d=cursor.retirement_demands().unwrap();d.depth=d.depth.max(1);let g=grant(d);checked(&mut bank,g,|effect|{let step=cursor.close(effect).unwrap();((),step.progress)});}
    assert_eq!(source.borrow_original().unwrap().get()[0].as_ptr(),backing);
    source.begin_close();
    for _ in 0..10000 {if source.terminal_is_empty(){break}let g=grant(source.close_demands(&ledger,4096).unwrap());checked(&mut bank,g,|effect|{let turn=source.close_step(&mut ledger,effect);let step=turn.result.unwrap();((),step.progress())});}
    assert!(source.terminal_is_empty());assert_eq!(ledger.get(0).unwrap()[0].as_ptr(),backing);assert!(ledger.get_mut(0).is_some());
    close_value(&mut bank,ledger.pop().unwrap());retire_slots(&mut bank,&mut ledger);
    while !ledger.backing_is_empty(){let g=RetainedCloneGrant{maximum_items:1,maximum_release_bytes:ledger.next_empty_page_release_byte_demand().unwrap(),maximum_depth:1,..Default::default()};checked(&mut bank,g,|_|{let step=ledger.release_empty_page(g).unwrap();((),step.progress())});}
    let mut issuer=FactoryAuthority::new(factory);while !issuer.terminal_is_empty(){let g=grant(issuer.demands(4096).unwrap());checked(&mut bank,g,|effect|{let step=settled(issuer.step(4096,effect)).result.unwrap();((),step.progress())});}
   }
  }
 }
 finish(bank);
}
