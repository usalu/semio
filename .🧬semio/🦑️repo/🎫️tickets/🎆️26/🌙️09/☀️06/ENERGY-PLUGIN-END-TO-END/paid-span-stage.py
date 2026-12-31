from pathlib import Path
import hashlib, json, os
root=Path.cwd()
stage=Path(__file__).parent/'🗑️generated/h'
base='🧰️framework/🔨️modules/🎒️pack/🔤️json/'
source=base+'🧮️parser-and-grammar-cursor/🎟️work/👁️lookahead/📌️span/🦀️.rs'
test=base+'🧱️core/📦️packages/🦀️rust/tests/paid_span.rs'
fixture=base+'🧮️parser-and-grammar-cursor/🎟️work/👁️lookahead/🧪️tests/cases.json'
helper=r"""//! 📌️ Paid, source-borrowed spans for incremental JSON lookahead.
use crate::JsonReadSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;

#[derive(Debug,PartialEq,Eq)]
pub enum Byte { Value(u8), End }
pub struct PaidSpan<'a,S:JsonReadSource+?Sized>{source:&'a S,position:usize,span:&'a [u8]}
impl<'a,S:JsonReadSource+?Sized> PaidSpan<'a,S>{
 pub fn new(source:&'a S,position:usize)->Result<Self,ValueError>{if position>source.byte_len(){return Err(ValueError::invariant("span starts outside source"));}Ok(Self{source,position,span:&[]})}
 pub fn position(&self)->usize{self.position}
 pub fn next(&mut self,control:&mut NativeDecodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<Byte>>{
  let boundary=effect.performed_boundary();
  let result=(||{
   control.checkpoint()?;
   let needs_span=self.span.is_empty()&&self.position<self.source.byte_len();
   let lookup=if needs_span{self.source.byte_span_work_demand(self.position)?.ok_or_else(||ValueError::invariant("source has no quoted contiguous span"))?}else{0};
   if needs_span&&lookup==0{return Err(ValueError::invariant("source quoted zero span work"));}
   let work=lookup.checked_add(1).ok_or_else(||ValueError::invariant("span work overflow"))?;
   let demand=RetirementDemand{depth:1,..Default::default()};
   if effect.grant().maximum_items==0||effect.remaining_work_units()?<work||!effect.funds(demand,work)?{return Ok(None);}
   if !effect.performed(work)?{return Err(ValueError::invariant("span exceeded funded work"));}
   if needs_span{let source:&'a S=self.source;let span=source.byte_span_at(self.position).ok_or_else(||ValueError::invariant("quoted source span disappeared"))?;if span.is_empty()||span.len()>source.byte_len()-self.position{return Err(ValueError::invariant("invalid source span"));}self.span=span;}
   if let Some((&byte,rest))=self.span.split_first(){self.span=rest;self.position+=1;Ok(Some(Byte::Value(byte)))}else{Ok(Some(Byte::End))}
  })();
  match effect.performed_since(boundary){Ok(work)=>RetainedWorkOutcome{result,work},Err(error)=>RetainedWorkOutcome{result:Err(error),work:0}}
 }
}
"""
test_text=r"""//! 🧪️ Paid source span admission and retained continuation law.
#[path = "@HELPER@"] mod paid_span;
use paid_span::{Byte,PaidSpan};
use semio_framework_pack_json_core::JsonReadSource;
use semio_framework_value::{RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll,ValueError};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::cell::Cell;
struct Source<'a>{bytes:&'a [u8],lookup:u64,reads:Cell<usize>}
impl JsonReadSource for Source<'_>{
 fn byte_len(&self)->usize{self.bytes.len()}
 fn byte_at(&self,index:usize)->Option<u8>{self.bytes.get(index).copied()}
 fn byte_span_at(&self,index:usize)->Option<&[u8]>{self.reads.set(self.reads.get()+1);self.bytes.get(index..)}
 fn byte_span_work_demand(&self,_:usize)->Result<Option<u64>,ValueError>{Ok(Some(self.lookup))}
}
#[test]
fn denied_funds_cancel_and_continuation_use_one_borrowed_span(){
 let law:serde_json::Value=serde_json::from_str(include_str!("@FIXTURE@")).unwrap();let lookup=law["lookupWork"].as_u64().unwrap();
 let source=Source{bytes:b"{}",lookup,reads:Cell::new(0)};let mut cursor=PaidSpan::new(&source,0).unwrap();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_depth:1,..Default::default()};
 let mut bank=semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
 let mut allow=|_|true;let mut control=NativeDecodeControl::new_retained(&mut allow);
 let mut result=None;bank.run(grant,lookup,|effect|{let step=cursor.next(&mut control,effect);let work=step.work;result=Some(step);RetainedWorkPoll::<(),ValueError>::Complete(RetainedWorkOutcome{result:Ok(()),work})});assert_ne!(bank.take_admitted(),Some(false));let step=result.unwrap();assert_eq!(step.work,0);assert_eq!(step.result.unwrap(),None);assert_eq!(source.reads.get(),0);assert_eq!(cursor.position(),0);
 let mut cancel=|_|false;let mut cancelled=NativeDecodeControl::new_retained(&mut cancel);let mut result=None;bank.run(grant,lookup+1,|effect|{let step=cursor.next(&mut cancelled,effect);let work=step.work;result=Some(step);RetainedWorkPoll::<(),ValueError>::Complete(RetainedWorkOutcome{result:Ok(()),work})});assert_ne!(bank.take_admitted(),Some(false));assert!(result.unwrap().result.is_err());assert_eq!(source.reads.get(),0);
 for (expected,work) in [(Byte::Value(b'{'),lookup+1),(Byte::Value(b'}'),1),(Byte::End,1)]{let mut result=None;bank.run(grant,work,|effect|{let step=cursor.next(&mut control,effect);let spent=step.work;result=Some(step);RetainedWorkPoll::<(),ValueError>::Complete(RetainedWorkOutcome{result:Ok(()),work:spent})});assert_ne!(bank.take_admitted(),Some(false));let step=result.unwrap();assert_eq!(step.work,u128::from(work));assert_eq!(step.result.unwrap(),Some(expected));}assert_eq!(source.reads.get(),1);assert_eq!(cursor.position(),2);
 assert!(serde_json::from_slice::<serde_json::Value>(source.bytes).is_ok());
 let flat=b"[]".as_slice();let mut flat_cursor=PaidSpan::new(flat,0).unwrap();let mut result=None;bank.run(grant,2,|effect|{let step=flat_cursor.next(&mut control,effect);let spent=step.work;result=Some(step);RetainedWorkPoll::<(),ValueError>::Complete(RetainedWorkOutcome{result:Ok(()),work:spent})});assert_ne!(bank.take_admitted(),Some(false));let step=result.unwrap();assert_eq!(step.work,2);assert_eq!(step.result.unwrap(),Some(Byte::Value(b'[')));
}

#[test]
fn paged_source_matches_independent_json_and_stops_midstream(){
 let mut source=semio_framework_value_persistent::list::PagedList::<u8,64>::with_page_items(4);
 let bytes=b"[{},{}]";for &byte in bytes{while !source.has_reserved_slot(){let size=source.next_allocation_bytes().unwrap();assert!(source.reserve_one_granted(size,&mut None).unwrap().progressed);}source.push_reserved(byte).unwrap();}
 let mut cursor=PaidSpan::new(&source,0).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_depth:64,..Default::default()};
 let mut bank=semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
 let mut allow=|_|true;let mut control=NativeDecodeControl::new_retained(&mut allow);let mut output=Vec::new();
 for index in 0..bytes.len(){if index==3{let mut cancel=|_|false;let mut cancelled=NativeDecodeControl::new_retained(&mut cancel);let mut result=None;bank.run(grant,1<<20,|effect|{let step=cursor.next(&mut cancelled,effect);let work=step.work;result=Some(step);RetainedWorkPoll::<(),ValueError>::Complete(RetainedWorkOutcome{result:Ok(()),work})});assert_ne!(bank.take_admitted(),Some(false));assert!(result.unwrap().result.is_err());assert_eq!(cursor.position(),index);}let mut result=None;bank.run(grant,1<<20,|effect|{let step=cursor.next(&mut control,effect);let work=step.work;result=Some(step);RetainedWorkPoll::<(),ValueError>::Complete(RetainedWorkOutcome{result:Ok(()),work})});assert_ne!(bank.take_admitted(),Some(false));match result.unwrap().result.unwrap(){Some(Byte::Value(byte))=>output.push(byte),other=>panic!("unexpected span result: {other:?}")}}
 assert_eq!(output.as_slice(),bytes.as_slice());assert!(serde_json::from_slice::<serde_json::Value>(&output).is_ok());
}

"""
test_text=test_text.replace('@HELPER@',os.path.relpath(source,Path(test).parent)).replace('@FIXTURE@',os.path.relpath(fixture,Path(test).parent))
for name,text in [(source,helper),(test,test_text)]:
 path=stage/'tree'/name
 if len(str(path.resolve()).encode('utf-16-le'))//2>256:raise ValueError('path exceeds 256 UTF-16 units')
 if (root/name).exists():raise ValueError('new target exists')
 path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text)
 print(json.dumps({'path':name,'sha256':hashlib.sha256(text.encode()).hexdigest(),'units':len(str(path.resolve()).encode('utf-16-le'))//2},ensure_ascii=False))
