//! 🧪️ Neutral wire vectors and original intrinsic values exercise bounded reconstruction.
use super::*;
use serde_json::Value;
use semio_framework_replication_codec::PackLimits;
use semio_framework_pack_record_retained::RetainedValueCursor;
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneStep};
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll};
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};

thread_local!{static BANK:std::cell::RefCell<EffectBank>=std::cell::RefCell::new(EffectBank::new(Wallet::new(RetainedCloneGrant{maximum_items:1<<30,maximum_copy_bytes:1<<40,maximum_capacity_bytes:1<<40,maximum_release_bytes:1<<40,maximum_depth:1<<10},1<<50)));}
/// 🪙️ The finite Source stock a normal cursor turn is funded from.
fn stock()->RetainedCloneGrant{BANK.with(|bank|bank.borrow().wallet().remaining())}
/// 🧵️ Runs one cursor turn inside a real original action and returns its result with the heap its operation alone requested and released.
fn turn<T>(grant:RetainedCloneGrant,call:impl FnOnce(&mut RetainedAllocationEffect<'_>)->T)->(T,usize,usize){
 BANK.with(|bank|{
  let mut bank=bank.borrow_mut();let units=bank.wallet().remaining_work();let mut heap=(0,0);
  let poll=bank.run(grant,units,|effect|{let before=effect.performed_work();let(result,requests,releases)=semio_framework_trace_memory_testing::observe_backing(||call(&mut *effect));heap=(requests,releases);RetainedWorkPoll::Complete(RetainedWorkOutcome::<T,()>{result:Ok(result),work:effect.performed_work()-before})}).0;
  assert_ne!(bank.take_admitted(),Some(false));
  match poll{RetainedWorkPoll::Complete(done)=>(done.result.unwrap_or_else(|()|unreachable!("a cursor turn reports no failure of its own")),heap.0,heap.1),RetainedWorkPoll::Pending{..}=>unreachable!("a synchronous cursor turn completes in its own original action")}
 })
}

#[path="../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod effect;
/// 🧵️ Runs one cursor turn under a genuine original producer invocation funded by the remaining Source stock.
fn invoked<T>(grant:RetainedCloneGrant,call:impl FnOnce(&mut RetainedAllocationEffect<'_>)->T)->T{let units=BANK.with(|bank|bank.borrow().wallet().remaining_work());effect::with_effect(grant,units,&mut None,call)}
fn corpus()->Value{serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}
fn hex(text:&str)->Vec<u8>{text.as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect()}
fn close_grant(d:semio_framework_value::RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn close(cursor:&mut RetainedIntrinsicBody<'_>){
 for _ in 0..100000{
  if cursor.terminal_is_empty(){return}
  let d=cursor.original_close_demands(4096).unwrap();let grant=close_grant(d);assert_eq!(cursor.original_close_demands(grant.maximum_copy_bytes).unwrap(),d);let step=invoked(grant,|effect|cursor.close_original_step(effect)).result.unwrap();assert!(step.progress().fits(grant));
 }
 panic!("retained intrinsic close did not terminate");
}
#[test]
fn retained_intrinsic_body_neutral_vectors_preserve_serde_and_one_unit_progress(){
 for row in corpus()["cases"].as_array().unwrap(){for units in [1,3,256]{
  let bytes=hex(row["hex"].as_str().unwrap());let mut cursor=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(&bytes),Default::default(),1<<20,effect)).0.unwrap();
  assert_eq!(turn(stock(),|effect|cursor.advance(0,false,effect)).0.unwrap().units,0);
  for _ in 0..100000{let step=turn(stock(),|effect|cursor.advance(units,false,effect)).0.unwrap();assert!(step.units<=units);if step.complete{break}}
  let value=cursor.take_output().expect("complete output");assert_eq!(Value::from(value),row["expected"],"{}",row["id"]);assert!(cursor.admitted_bytes()<=1<<20);close(&mut cursor);
 }}
}
#[test]
fn retained_intrinsic_body_original_corpus_and_partial_cancel_close(){
 let rows:Value=serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for row in rows["cases"].as_array().unwrap(){
  let value=if row["kind"]=="bytes"{DslValue::Bytes(row["expected"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect())}else{DslValue::from(&row["expected"])};
  let mut callback=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1<<24,&mut callback);let bytes=semio_framework_pack_record::intrinsic::encode_body(&value,&Default::default(),&mut control).unwrap();
  let mut cursor=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(&bytes),Default::default(),1<<24,effect)).0.unwrap();for _ in 0..100000{if turn(stock(),|effect|cursor.advance(1,false,effect)).0.unwrap().complete{break}}assert_eq!(cursor.take_output().unwrap(),value);close(&mut cursor);
  for cutoff in [0,1,3,bytes.len(),bytes.len()*2]{let mut cursor=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(&bytes),Default::default(),1<<24,effect)).0.unwrap();turn(stock(),|effect|cursor.advance(cutoff,false,effect)).0.unwrap();assert!(turn(stock(),|effect|cursor.advance(1,true,effect)).0.is_err());close(&mut cursor)}
 }
}
#[test]
fn retained_intrinsic_body_malformed_and_capacity_refusals_retain_close_ownership(){
 for text in corpus()["malformed"].as_array().unwrap(){let bytes=hex(text.as_str().unwrap());let mut cursor=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(&bytes),Default::default(),1<<20,effect)).0.unwrap();let mut refused=false;for _ in 0..10000{match turn(stock(),|effect|cursor.advance(1,false,effect)).0{Ok(step)=>assert!(!step.complete),Err(_)=>{refused=true;break}}}close(&mut cursor);assert!(refused,"{text}")}
 let bytes=hex("0107e99baaf09f98800101110600");let mut cursor=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(&bytes),Default::default(),1,effect)).0.unwrap();assert!(turn(stock(),|effect|cursor.advance(1,false,effect)).0.is_err());assert_eq!(cursor.admitted_bytes(),0);close(&mut cursor);
}

#[test]
fn retained_intrinsic_body_exact_requests_and_typed_physical_close_receipts(){
 let bytes=hex("0107e99baaf09f98800101110600");
 let (mut cursor,requests,releases)=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(&bytes),Default::default(),1<<20,effect).unwrap());assert_eq!((requests,releases),(0,0));
 for _ in 0..100000{let before=cursor.admitted_bytes();let(step,requests,releases)=turn(stock(),|effect|cursor.advance(1,false,effect).unwrap());assert_eq!(releases,0,"partial construction retains every born allocation");assert_eq!(cursor.admitted_bytes(),step.admitted_bytes);assert_eq!(requests,step.admitted_bytes-before);if step.complete{break}}
 let admitted=cursor.admitted_bytes();
 let(_,requests,releases)=turn(RetainedCloneGrant::default(),|effect|cursor.close_step(effect).unwrap());assert_eq!((requests,releases),(0,0));assert_eq!(cursor.admitted_bytes(),admitted);
 let mut actual_releases=0;
 for _ in 0..100000{
  if cursor.terminal_is_empty(){break}
  let d=cursor.original_close_demands(4096).unwrap();let grant=close_grant(d);assert_eq!(cursor.original_close_demands(grant.maximum_copy_bytes).unwrap(),d);
  let(step,requests,releases)=invoked(grant,|effect|semio_framework_trace_memory_testing::observe_backing(||cursor.close_original_step(effect).result.unwrap()));assert!(step.progress().fits(grant));
  let receipt=match step{RetainedCloneStep::Complete(receipt)|RetainedCloneStep::Progress(receipt)=>receipt};assert_eq!(requests,receipt.retained_capacity_bytes);assert_eq!(releases,receipt.released_bytes);actual_releases+=releases;
 }
 assert!(cursor.terminal_is_empty());assert!(actual_releases>=admitted);
}

#[test]
fn retained_intrinsic_body_owned_input_returns_on_refusal_and_closes_original_pointer(){
 let bytes=hex("0107e99baaf09f98800101110600");let pointer=bytes.as_ptr();let backing=bytes.capacity();
 let(refusal,requests,releases)=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::OwnedBytes(bytes),Default::default(),backing-1,effect));assert_eq!((requests,releases),(0,0));let(error,input)=match refusal{Err(result)=>result,Ok(mut cursor)=>{close(&mut cursor);panic!("one-short source admission accepted")}};assert!(matches!(error,PackRefusal::LimitExceeded{kind:semio_framework_value::ValueRefusalKind::OwnershipLimit,..}));let RetainedIntrinsicInput::OwnedBytes(bytes)=input else{panic!("owned source lost")};assert_eq!(bytes.as_ptr(),pointer);
 let(mut cursor,requests,releases)=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::OwnedBytes(bytes),Default::default(),1<<20,effect).unwrap());assert_eq!((requests,releases),(0,0));assert_eq!(cursor.input().unwrap().as_ptr(),pointer);assert_eq!(cursor.admitted_bytes(),backing);
 for cutoff in [1,3,7]{turn(stock(),|effect|cursor.advance(cutoff,false,effect)).0.unwrap();assert_eq!(cursor.input().unwrap().as_ptr(),pointer)}assert!(turn(stock(),|effect|cursor.advance(1,true,effect)).0.is_err());close(&mut cursor);assert!(cursor.terminal_is_empty());
}

#[test]
fn retained_intrinsic_body_logical_depth_matches_original_intrinsic_boundary(){
 for(text,depth,accepted)in[("0001011112",1,true),("0001011110010701780c0204121000",2,true),("0001011110010701780c0204121000",1,false)]{
  let bytes=hex(text);let mut limits=semio_framework_replication_codec::PackLimits::default();limits.max_depth=depth;let mut cursor=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(&bytes),limits,1<<20,effect)).0.unwrap();let mut complete=false;let mut refused=false;
  for _ in 0..100000{match turn(stock(),|effect|cursor.advance(1,false,effect)).0{Ok(step)=>if step.complete{complete=true;break},Err(_)=>{refused=true;break}}}close(&mut cursor);assert_eq!(complete,accepted,"{text} depth {depth}");assert_eq!(refused,!accepted);
 }
}

#[test]
fn retained_intrinsic_body_terminal_cancellation_withholds_output_until_typed_close(){
 let bytes=hex("0107e99baaf09f98800101110600");let mut cursor=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(&bytes),Default::default(),1<<20,effect)).0.unwrap();for _ in 0..100000{if turn(stock(),|effect|cursor.advance(1,false,effect)).0.unwrap().complete{break}}
 assert!(turn(stock(),|effect|cursor.advance(1,true,effect)).0.is_err());let withheld=cursor.take_output();let present=withheld.is_some();if let Some(value)=withheld{drop(value)}close(&mut cursor);assert!(!present,"a canceled operation cannot publish its terminal retained value");
}

fn close_document(cursor:&mut RetainedIntrinsicDocument<'_>){
 for _ in 0..1000000{if cursor.terminal_is_empty(){return}let d=cursor.original_close_demands(4096).unwrap();let grant=close_grant(d);assert_eq!(cursor.original_close_demands(grant.maximum_copy_bytes).unwrap(),d);let step=invoked(grant,|effect|cursor.close_original_step(effect)).result.unwrap();assert!(step.progress().fits(grant));}panic!("retained intrinsic Document close did not terminate");
}

#[test]
fn retained_intrinsic_document_original_corpus_framing_compression_and_chunk_custody(){
 let rows:Value=serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let plan=corpus();
 for row in rows["cases"].as_array().unwrap(){for codec in plan["document"]["codecs"].as_array().unwrap(){for frame in plan["document"]["frameBytes"].as_array().unwrap(){
  let value=if row["kind"]=="bytes"{DslValue::Bytes(row["expected"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect())}else{DslValue::from(&row["expected"])};let mut options=semio_framework_pack_record::EncodeOptions::default();options.codec=semio_framework_replication_codec::CodecId(codec.as_u64().unwrap()as u8);options.frame_size=frame.as_u64().unwrap();options.chunk_threshold=plan["document"]["chunkThreshold"].as_u64().unwrap();options.chunk_size=1;
  let mut allow=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1<<24,&mut allow);let bytes=semio_framework_pack_record::intrinsic::encode_document(&value,&options,&mut control).unwrap();let mut cursor=turn(stock(),|effect|RetainedIntrinsicDocument::new(RetainedIntrinsicInput::Borrowed(&bytes),Default::default(),1<<24,effect)).0.unwrap();assert_eq!(turn(stock(),|effect|cursor.advance(0,false,effect)).0.unwrap().units,0);
  for _ in 0..1000000{let step=turn(stock(),|effect|cursor.advance(1,false,effect)).0.unwrap();assert!(step.units<=1);if step.complete{break}}
  let output=cursor.take_output();close_document(&mut cursor);assert_eq!(output,Some(value),"{} codec {codec} frame {frame}",row["id"]);
 }}}
}

#[test]
fn retained_intrinsic_document_explicit_body_refusal_and_partial_cancel_close(){
 let body=hex("0001011112");let mut cursor=turn(stock(),|effect|RetainedIntrinsicDocument::new(RetainedIntrinsicInput::Borrowed(&body),Default::default(),1<<20,effect)).0.unwrap();let mut refused=false;for _ in 0..100000{match turn(stock(),|effect|cursor.advance(1,false,effect)).0{Ok(step)=>assert!(!step.complete),Err(_)=>{refused=true;break}}}close_document(&mut cursor);assert!(refused,"Document cannot fall back to Body");
 let mut allow=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1<<24,&mut allow);let bytes=semio_framework_pack_record::intrinsic::encode_document(&DslValue::String("雪😀".repeat(1024)),&Default::default(),&mut control).unwrap();for cutoff in [0,1,3,256,bytes.len(),bytes.len()*3]{let mut cursor=turn(stock(),|effect|RetainedIntrinsicDocument::new(RetainedIntrinsicInput::Borrowed(&bytes),Default::default(),1<<24,effect)).0.unwrap();turn(stock(),|effect|cursor.advance(cutoff,false,effect)).0.unwrap();assert!(turn(stock(),|effect|cursor.advance(1,true,effect)).0.is_err());assert!(cursor.take_output().is_none());close_document(&mut cursor)}
}

#[test]
fn retained_intrinsic_document_schema_graph_agrees_with_canonical_and_third_party_hash(){
 use semio_framework_dsl_record::{FieldSpec,RecordSpec,RecordLayout,Shape};
 let spec=RecordSpec::new(None,RecordLayout::Lines,vec![FieldSpec::new(1,"value",Shape::Value)]);let hash=semio_framework_pack_record_schema::schema_hash(&spec);assert_eq!(hash,*blake3::hash(super::retained::schema_graph()).as_bytes());
 let mut own=semio_framework_hash::Hasher::new();for byte in super::retained::schema_graph(){own.update(&[*byte]);}assert_eq!(hash,*own.finalize().as_bytes());
}

fn document_octets()->Vec<u8>{let mut allow=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1<<24,&mut allow);let mut options=semio_framework_pack_record::EncodeOptions::default();options.codec=semio_framework_replication_codec::CodecId(0);options.chunk_threshold=2;options.chunk_size=1;semio_framework_pack_record::intrinsic::encode_document(&DslValue::Bytes(vec![0,127,255]),&options,&mut control).unwrap()}
fn word(bytes:&[u8],offset:&mut usize)->usize{let mut result=0;let mut shift=0;loop{let byte=bytes[*offset];*offset+=1;result|=usize::from(byte&127)<<shift;if byte&128==0{return result}shift+=7;}}

#[test]
fn retained_intrinsic_document_referenced_chunk_catalog_integrity_is_mandatory(){
 for tamper in corpus()["document"]["catalogTamper"].as_array().unwrap(){
  let mut bytes=document_octets();let mut offset=semio_framework_pack_format::HEADER_SIZE;
  loop{let start=offset;let kind=bytes[offset];offset+=1;let flags=bytes[offset];offset+=1;assert_eq!(flags,0);let stored=word(&bytes,&mut offset);let payload=offset;let end=payload+stored;
   if kind==semio_framework_replication_codec::KIND_CHUNK_TABLE{assert_eq!(word(&bytes,&mut offset),3);for _ in 0..3{word(&bytes,&mut offset);}if tamper=="blake3"{offset+=4;}bytes[offset]^=1;let crc=semio_framework_replication_codec::crc32c(&bytes[start..end]);bytes[end..end+4].copy_from_slice(&crc.to_le_bytes());break}offset=end+4;assert!(offset<bytes.len()-semio_framework_pack_format::FOOTER_SIZE);
  }
  let mut cursor=turn(stock(),|effect|RetainedIntrinsicDocument::new(RetainedIntrinsicInput::Borrowed(&bytes),Default::default(),1<<24,effect)).0.unwrap();let mut refused=false;for _ in 0..1000000{match turn(stock(),|effect|cursor.advance(1,false,effect)).0{Ok(step)=>if step.complete{break},Err(_)=>{refused=true;break}}}let output=cursor.take_output();close_document(&mut cursor);assert!(refused,"{tamper} catalog witness accepted");assert!(output.is_none());
 }
}

#[test]
fn retained_intrinsic_document_allocator_birth_and_terminal_physical_grants_are_exact(){
 let mut allow=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1<<24,&mut allow);let mut options=semio_framework_pack_record::EncodeOptions::default();options.codec=semio_framework_replication_codec::CodecId(1);options.chunk_threshold=2;options.chunk_size=1;let bytes=semio_framework_pack_record::intrinsic::encode_document(&DslValue::Array(vec![DslValue::String("雪😀".into()),DslValue::Bytes(vec![0,127,255])]),&options,&mut control).unwrap();let pointer=bytes.as_ptr();let backing=bytes.capacity();
 let (mut cursor,requests,releases)=turn(stock(),|effect|RetainedIntrinsicDocument::new(RetainedIntrinsicInput::OwnedBytes(bytes),Default::default(),1<<24,effect).unwrap());assert_eq!((requests,releases),(0,0));assert_eq!(cursor.input().unwrap().as_ptr(),pointer);assert_eq!(cursor.admitted_bytes(),backing);
 for _ in 0..1000000{let before=cursor.admitted_bytes();let(result,requests,releases)=turn(stock(),|effect|cursor.advance(1,false,effect));if let Err(error)=result{close_document(&mut cursor);panic!("unexpected document refusal: {error:?}")}let step=result.unwrap();assert_eq!(requests,step.admitted_bytes-before);assert_eq!(releases,0);assert_eq!(cursor.input().unwrap().as_ptr(),pointer);if step.complete{break}}
 let admitted=cursor.admitted_bytes();assert!(turn(stock(),|effect|cursor.advance(1,true,effect)).0.is_err());assert!(cursor.take_output().is_none());let mut actual_releases=0;
 for _ in 0..1000000{if cursor.terminal_is_empty(){break}let d=cursor.original_close_demands(4096).unwrap();let grant=close_grant(d);assert_eq!(cursor.original_close_demands(grant.maximum_copy_bytes).unwrap(),d);let(result,requests,releases)=invoked(grant,|effect|semio_framework_trace_memory_testing::observe_backing(||cursor.close_original_step(effect).result));let receipt=match result.unwrap(){RetainedCloneStep::Complete(receipt)|RetainedCloneStep::Progress(receipt)=>receipt};assert!(receipt.fits(grant));assert_eq!(requests,receipt.retained_capacity_bytes);assert_eq!(releases,receipt.released_bytes);actual_releases+=releases;}
 assert!(cursor.terminal_is_empty());assert!(actual_releases>=admitted);
}

/// 🎟️ Actual payload births match funded frontier receipts and every denied source remains unchanged.
#[test]
fn original_intrinsic_paid_frontiers_preserve_bytes_and_match_json(){
 for row in corpus()["cases"].as_array().unwrap(){
  let bytes=hex(row["hex"].as_str().unwrap());let(mut cursor,born,released)=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(&bytes),Default::default(),1<<20,effect).unwrap());assert_eq!((born,released),(0,0));let source=cursor.input().unwrap().as_ptr();let mut total=0;
  for _ in 0..100000{
   let demand=cursor.original_step_demands().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096.max(demand.copy_bytes),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:0,maximum_depth:demand.depth};
   for denied in [RetainedCloneGrant::default(),RetainedCloneGrant{maximum_items:0,..grant},RetainedCloneGrant{maximum_depth:demand.depth.saturating_sub(1),..grant}]{
    let before=cursor.admitted_bytes();let(call,born,released)=turn(denied,|effect|cursor.advance_original_step(effect,false));assert_eq!((born,released),(0,0));assert_eq!(call.progress,Default::default());assert_eq!(call.result.unwrap().units,0);assert_eq!(cursor.admitted_bytes(),before);assert_eq!(cursor.input().unwrap().as_ptr(),source);
   }
   if demand.capacity_bytes>0{let(call,born,released)=turn(RetainedCloneGrant{maximum_capacity_bytes:demand.capacity_bytes-1,..grant},|effect|cursor.advance_original_step(effect,false));assert_eq!((born,released),(0,0));assert_eq!(call.progress,Default::default());assert_eq!(call.result.unwrap().units,0);}
   if demand.copy_bytes>0{let(call,born,released)=turn(RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant},|effect|cursor.advance_original_step(effect,false));assert_eq!((born,released),(0,0));assert_eq!(call.progress,Default::default());assert_eq!(call.result.unwrap().units,0);}
   let(call,born,released)=turn(grant,|effect|cursor.advance_original_step(effect,false));assert_eq!(released,0);assert_eq!(born,call.progress.retained_capacity_bytes);assert!(call.progress.fits(grant));total+=born;if call.result.unwrap().complete{break}
  }
  let output=cursor.take_output().expect("original funded grammar completes");assert_eq!(Value::from(&output),row["expected"]);assert_eq!(cursor.admitted_bytes(),total);close(&mut cursor);drop(output);
 }
}

/// 🧮️ One authored Puzzle-like node: 17 scalar fields plus two nested handles of 11 fields each.
fn material_node(index:usize)->Value{
 let handle=|tag:&str|{let mut map=serde_json::Map::new();for field in 0..11{map.insert(format!("{tag}Field{field}"),if field%3==0{Value::from(format!("{tag}-{index}-{field}"))}else{Value::from(index*7+field)});}Value::Object(map)};
 let mut map=serde_json::Map::new();map.insert("id".into(),Value::from(format!("node-{index}")));
 for field in 0..16{map.insert(format!("field{field}"),if field%2==0{Value::from(format!("value-{index}-{field}"))}else{Value::from(index as f64*0.25+field as f64)});}
 map.insert("inputs".into(),handle("in"));map.insert("outputs".into(),handle("out"));Value::Object(map)
}
fn material_command(nodes:usize)->DslValue{DslValue::from(&serde_json::json!({"address":{"actionId":"importSnapshot"},"args":{"payload":{"schema":"board.v1","nodes":(0..nodes).map(material_node).collect::<Vec<_>>()}}}))}
/// 📏️ Drives the original paid parser one item at a time under a finite item stock and returns (items, copied bytes, steps).
fn paid_parse(bytes:&[u8])->(usize,usize,usize,DslValue,RetainedIntrinsicBody<'_>){
 let mut cursor=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(bytes),Default::default(),1<<28,effect)).0.unwrap();let(mut items,mut copied,mut steps)=(0,0,0);
 for _ in 0..50_000_000{
  let demand=cursor.original_step_demands().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:0,maximum_depth:demand.depth.max(8)};
  let(call,_,_)=turn(grant,|effect|cursor.advance_original_step(effect,false));assert!(call.progress.fits(grant));items+=call.progress.copied_items;copied+=call.progress.copied_bytes;steps+=1;if call.result.unwrap().complete{break}
 }
 let output=cursor.take_output().expect("complete");(items,copied,steps,output,cursor)
}

#[test]
fn original_intrinsic_parse_of_a_512_node_import_costs_few_items_per_node(){
 let value=material_command(512);let mut callback=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1<<26,&mut callback);let bytes=semio_framework_pack_record::intrinsic::encode_body(&value,&Default::default(),&mut control).unwrap();
 let(items,copied,steps,output,mut cursor)=paid_parse(&bytes);
 eprintln!("MEASURE wire={} items={items} copiedBytes={copied} steps={steps} perNodeItems={}",bytes.len(),items/512);
 assert_eq!(output,value);close(&mut cursor);
 assert!(items<=512*PER_NODE_ITEM_BOUND,"{items} items for 512 nodes exceeds {PER_NODE_ITEM_BOUND} per node");
 assert!(copied<=bytes.len()*16,"{copied} copied bytes for {} wire bytes",bytes.len());
}
const PER_NODE_ITEM_BOUND:usize=4;

/// 📏️ Retires the parsed command under one item per paid step and returns the items it paid.
fn paid_retirement(value:DslValue)->usize{
 let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new(value).map_err(|(error,_)|error).unwrap();let mut items=0;
 for _ in 0..50_000_000{
  if owner.terminal_is_empty(){return items}
  let demand=owner.selected_demand(1<<20).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes.max(1<<20),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes.max(1<<24),maximum_depth:demand.depth.max(8)};
  if let RetainedWorkPoll::Complete(done)=invoked(grant,|effect|owner.step(1<<20,effect)){let step=done.result.unwrap_or_else(|_|panic!("retirement refused"));items+=match step{RetainedCloneStep::Complete(p)|RetainedCloneStep::Progress(p)=>p.copied_items};}
 }
 panic!("retirement did not terminate")
}
/// 🧾️ The authored file-picker and inline route: one import command whose argument is the whole JSON text of 512 nodes.
fn text_import_command()->(DslValue,usize){
 let nodes=(0..512).map(material_node).collect::<Vec<_>>();let mut text=serde_json::to_string(&serde_json::json!({"schema":"board.v1","nodes":nodes})).unwrap();while text.len()<207_631{text.push(' ')}
 let length=text.len();(DslValue::from(&serde_json::json!({"address":{"actionId":"importSnapshot"},"arguments":{"payload":text}})),length)
}
/// 🎯️ The finite constrained stock one Source tenure is granted (`operationSource.maximumItems` of the guest IO law).
const CONSTRAINED_ITEM_STOCK:usize=64_000;

#[test]
fn original_intrinsic_text_import_of_512_nodes_fits_a_small_fraction_of_the_constrained_stock(){
 let(value,text_bytes)=text_import_command();let mut callback=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1<<26,&mut callback);let bytes=semio_framework_pack_record::intrinsic::encode_body(&value,&Default::default(),&mut control).unwrap();
 let(items,copied,_,output,mut cursor)=paid_parse(&bytes);eprintln!("MEASURE text wire={} text={text_bytes} items={items} copiedBytes={copied}",bytes.len());
 assert_eq!(output,value);close(&mut cursor);let retired=paid_retirement(output);eprintln!("MEASURE text retirement items={retired}");
 assert!(items*16<=CONSTRAINED_ITEM_STOCK,"{items} parse items for a {text_bytes}-byte import");
 assert!(items<=bytes.len()/64,"{items} parse items for {} wire bytes: more than one item per 64 bytes",bytes.len());
 assert!(copied<=bytes.len()*8,"{copied} copied bytes for {} wire bytes",bytes.len());
 assert!(retired<=64,"{retired} retirement items for one text payload");
}

/// ⚖️ LAW (language-neutral fixture `🥞️releasable-limits`): the limits a parse is admitted under keep its whole value stack and every segment within the release ceiling of the grant that must later retire it, and a body parsed under them retires within a bounded number of steps under exactly that grant; the same body parsed under the unnarrowed default depth is quoted a stack release no step of the grant can fund and retires in no step at all.
#[test]
fn retained_intrinsic_limits_keep_every_backing_releasable_under_the_grant_that_retires_it(){
 let law:Value=serde_json::from_str(include_str!("🥞️releasable-limits/🔣️.json")).unwrap();
 let unit=|name:&str|law["grant"][name].as_u64().unwrap() as usize;
 let bytes=hex(law["body"].as_str().unwrap());
 for row in law["cases"].as_array().unwrap(){
  let id=row["id"].as_str().unwrap();let release=row["releaseBytes"].as_u64().unwrap() as usize;
  let mut limits=PackLimits::default();limits.max_depth=row["maxDepth"].as_u64().unwrap() as u16;limits.max_segment_len=row["maxSegmentLen"].as_u64().unwrap();
  let Some(expected)=row["expected"].as_object() else{assert!(limits_releasable_within(limits,release).is_err(),"{id}");continue};
  let narrowed=limits_releasable_within(limits,release).unwrap_or_else(|error|panic!("{id}: {error:?}"));
  assert_eq!((narrowed.max_depth as u64,narrowed.max_segment_len),(expected["maxDepth"].as_u64().unwrap(),expected["maxSegmentLen"].as_u64().unwrap()),"{id}");
  let stack=RetainedValueCursor::stack_bytes_for_depth(narrowed.max_depth);assert_eq!(stack as u64,expected["stackBytes"].as_u64().unwrap(),"{id}");assert!(stack<=release,"{id}");
  let grant=RetainedCloneGrant{maximum_items:unit("maximumItems"),maximum_copy_bytes:unit("maximumCopyBytes"),maximum_capacity_bytes:unit("maximumCapacityBytes"),maximum_release_bytes:release,maximum_depth:unit("maximumDepth")};
  let bound=64;let mut open=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(&bytes),narrowed,1<<24,effect)).0.unwrap();
  for _ in 0..100000{if turn(stock(),|effect|open.advance(1,false,effect)).0.unwrap().complete{break}}
  let mut steps=0;while !open.terminal_is_empty(){steps+=1;assert!(steps<=bound,"{id}: the body is still open after {steps} steps of the grant that bounds its limits");let step=invoked(grant,|effect|open.close_original_step(effect)).result.unwrap();assert!(step.progress().fits(grant),"{id}");assert!(step.progress()!=Default::default()||open.terminal_is_empty(),"{id}: a step of the grant moved nothing before the body was retired");}
 }
 let grant=RetainedCloneGrant{maximum_items:unit("maximumItems"),maximum_copy_bytes:unit("maximumCopyBytes"),maximum_capacity_bytes:unit("maximumCapacityBytes"),maximum_release_bytes:1<<20,maximum_depth:unit("maximumDepth")};
 let mut unbounded=PackLimits::default();unbounded.max_depth=4096;
 let mut open=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(&bytes),unbounded,1<<24,effect)).0.unwrap();
 for _ in 0..100000{if turn(stock(),|effect|open.advance(1,false,effect)).0.unwrap().complete{break}}
 let mut stalled=false;for _ in 0..4096{if open.terminal_is_empty(){break}let step=invoked(grant,|effect|open.close_original_step(effect)).result.unwrap();if step.progress()==Default::default()&&open.original_close_demands(grant.maximum_copy_bytes).unwrap().release_bytes>grant.maximum_release_bytes{stalled=true;break}}
 assert!(stalled,"the unnarrowed default depth must quote a release the grant cannot fund");
 let covering=RetainedCloneGrant{maximum_release_bytes:1<<30,..grant};for _ in 0..100000{if open.terminal_is_empty(){break}invoked(covering,|effect|open.close_original_step(effect)).result.unwrap();}assert!(open.terminal_is_empty());
}

#[test]
fn mounted_source_string_cannot_outgrow_its_original_release_share(){
 let law:Value=serde_json::from_str(include_str!("source-boundary.json")).unwrap();let share=law["releaseShare"].as_u64().unwrap() as usize;
 for (index,size) in law["inputSizes"].as_array().unwrap().iter().enumerate(){
  let value=DslValue::from(&serde_json::json!({"address":{"actionId":"replaceSnapshotSource"},"arguments":{"value":"x".repeat(size.as_u64().unwrap() as usize)}}));
  let mut callback=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1<<26,&mut callback);let bytes=semio_framework_pack_record::intrinsic::encode_body(&value,&Default::default(),&mut control).unwrap();
  let limits=limits_releasable_within(PackLimits::default(),share).unwrap();assert_eq!(limits.max_segment_len,share as u64);
  let mut cursor=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::Borrowed(&bytes),limits,1<<24,effect)).0.unwrap();let mut result=None;
  for _ in 0..100000{let call=turn(stock(),|effect|cursor.advance_original_step(effect,false)).0;match call.result{Ok(step)if step.complete=>{result=Some(Ok(()));break},Ok(_)=>{},Err(error)=>{result=Some(Err(error));break}}}
  match law["expected"][index].as_str().unwrap(){"accepted"=>{assert!(result.unwrap().is_ok());assert_eq!(cursor.take_output().unwrap(),value)},"workLimit"=>{let error=result.unwrap().unwrap_err();assert_eq!(error.kind(),semio_framework_value::ValueRefusalKind::WorkLimit)},_=>panic!("unexpected fixture verdict")}
  close(&mut cursor);
 }
}

#[test]
fn chunked_source_fields_do_not_split_the_original_command_backing(){
 let law:Value=serde_json::from_str(include_str!("source-boundary.json")).unwrap();let share=law["releaseShare"].as_u64().unwrap() as usize;
 let value=DslValue::from(&serde_json::json!({"arguments":{"chunks":["x".repeat(share/2+1),"y".repeat(share/2+1)]}}));
 let mut callback=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1<<26,&mut callback);let bytes=semio_framework_pack_record::intrinsic::encode_body(&value,&Default::default(),&mut control).unwrap();let backing=bytes.capacity();assert!(backing>share);
 let limits=limits_releasable_within(PackLimits::default(),share).unwrap();let mut cursor=turn(stock(),|effect|RetainedIntrinsicBody::new(RetainedIntrinsicInput::OwnedBytes(bytes),limits,1<<24,effect)).0.unwrap();
 let mut quoted=false;for _ in 0..10000{let demand=cursor.original_close_demands(4096).unwrap();if demand.release_bytes>share{assert_eq!(demand.release_bytes,backing);quoted=true;break}let call=invoked(stock(),|effect|cursor.close_original_step(effect));call.result.unwrap();}assert!(quoted,"the original command allocation must remain a single release");close(&mut cursor);
}
