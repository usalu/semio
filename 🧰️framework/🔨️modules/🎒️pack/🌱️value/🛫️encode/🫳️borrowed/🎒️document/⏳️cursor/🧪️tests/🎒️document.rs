//! 🎒️ Exercises publicly funded document frames and Deflate restart custody.
use semio_framework_pack_record_encode_cursor::{BorrowedPackDocumentCursor, BorrowedProjectedPackCursor};
use semio_framework_replication_codec::PackEncodeOptions as EncodeOptions;
use semio_framework_dsl_record::{DslField, FieldValue};
use semio_framework_value::{RetainedCloneGrant, ValueRefusalKind};
use semio_framework_value_testing_allocator as _;
#[path = "../../../⏳️cursor/🧪️tests/🎚️rig.rs"]
mod rig;
use rig::turn;
#[path = "🎟️fixture.rs"]
mod fixture;
use fixture::{close, encode_document, exact, spec, Original};

#[test]
fn borrowed_pack_document_multiple_original_frames_match_canonical_oracle(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let frame=fixture["frameSplitBytes"].as_u64().unwrap()as usize;
 let source=Original{name:fixture["frameText"].as_str().unwrap().repeat(fixture["frameRepeat"].as_u64().unwrap()as usize),enabled:true};let semio_framework_dsl_record::Shape::Record(make)=Original::shape()else{panic!("Record")};let FieldValue::Record(record)=source.to_value()else{panic!("Record")};let mut options=EncodeOptions::default();options.frame_size=frame as u64;let expected=encode_document(&(make.ordinary)(),&record,&options).unwrap();
 let mut cursor=BorrowedPackDocumentCursor::with_options(&options).unwrap();let mut output=[0;3];let mut actual=Vec::new();
 for _ in 0..3000000{let step=turn(exact(&cursor),|effect|cursor.advance(&source,spec(),&mut output,effect)).0.unwrap();actual.extend_from_slice(&output[..step.written_bytes]);if step.complete{break;}}
 assert!(cursor.is_complete());assert_eq!(actual,expected);close(&mut cursor);
}

/// 📦️ One owner action batches many funded codec events, writes the same canonical bytes as one action per event, and charges one item per action with exact byte receipts.
#[test]
fn borrowed_pack_document_batched_actions_match_the_canonical_oracle_in_fewer_actions(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let frame=fixture["frameSplitBytes"].as_u64().unwrap()as usize;
 let source=Original{name:fixture["frameText"].as_str().unwrap().repeat(fixture["frameRepeat"].as_u64().unwrap()as usize),enabled:true};let semio_framework_dsl_record::Shape::Record(make)=Original::shape()else{panic!("Record")};let FieldValue::Record(record)=source.to_value()else{panic!("Record")};let mut options=EncodeOptions::default();options.frame_size=frame as u64;let expected=encode_document(&(make.ordinary)(),&record,&options).unwrap();
 let mut single=BorrowedPackDocumentCursor::with_options(&options).unwrap();let mut byte=[0;3];let mut single_actions=0usize;
 for _ in 0..3000000{let step=turn(exact(&single),|effect|single.advance(&source,spec(),&mut byte,effect)).0.unwrap();single_actions+=1;if step.complete{break;}}
 close(&mut single);
 let mut cursor=BorrowedPackDocumentCursor::with_options(&options).unwrap();let mut output=[0;256];let mut actual=Vec::new();let mut actions=0usize;let mut saw_yield=false;
 for _ in 0..3000000{let first=exact(&cursor);let grant=RetainedCloneGrant{maximum_copy_bytes:first.maximum_copy_bytes+4096,..first};
  let mut polls=0;let(result,birth,free)=turn(grant,|effect|cursor.advance_batch(&source,spec(),&mut output,effect,1024,||{polls+=1;polls>=8}));assert!(cursor.last_turn_work()<=8);saw_yield|=polls==8;let step=result.unwrap();assert_eq!((birth,free),(step.progress.retained_capacity_bytes,0));assert!(step.progress.fits(grant));assert!(step.progress.copied_items<=1);assert!(cursor.last_turn_work()<=1024);actions+=1;actual.extend_from_slice(&output[..step.written_bytes]);if step.complete{break;}}
 assert!(cursor.is_complete());assert_eq!(actual,expected);close(&mut cursor);
 assert!(saw_yield);assert!(actions*2<single_actions,"{actions} batched actions against {single_actions} single-event actions");
}

#[test]
fn borrowed_pack_document_raw_body_limit_retains_refusal_receipt_and_output_custody(){
 let source=Original{name:"compressible".repeat(100),enabled:true};let mut cursor=BorrowedPackDocumentCursor::default().with_maximum_body_len(7);let mut output=[0xa5;1];let mut failed=false;
 for _ in 0..1000000{let grant=exact(&cursor);let(result,birth,free)=turn(grant,|effect|cursor.advance(&source,spec(),&mut output,effect));match result{Ok(step)=>{assert_eq!((birth,free),(step.progress.retained_capacity_bytes,0));assert_eq!(step.written_bytes,0);},Err(failure)=>{assert_eq!(failure.reason.kind,ValueRefusalKind::OwnershipLimit);assert!(failure.reason.retained_progress().fits(grant));assert_eq!((birth,free),(failure.reason.retained_progress().retained_capacity_bytes,0));assert_eq!(failure.written_bytes,0);assert_eq!(output,[0xa5]);failed=true;break;}}}
 close(&mut cursor);assert!(failed);
}
#[test]
fn borrowed_pack_document_source_depth_refuses_explicitly_without_grant_stall(){
 let source=Original{name:"one real child".into(),enabled:true};let mut cursor=BorrowedPackDocumentCursor::default().with_maximum_source_depth(0);let mut output=[0xa5;1];let mut failed=false;
 for _ in 0..200000{let grant=exact(&cursor);match turn(grant,|effect|cursor.advance(&source,spec(),&mut output,effect)).0{Ok(step)=>assert_eq!(step.written_bytes,0),Err(failure)=>{assert_eq!(failure.reason.kind,ValueRefusalKind::DepthLimit);assert!(failure.reason.retained_progress().fits(grant));assert_eq!(failure.written_bytes,0);failed=true;break;}}}close(&mut cursor);assert!(failed);assert_eq!(output,[0xa5]);
}

/// 🧪️ Every frame split and body length ends each segment with complete output custody before the compressor restarts, one action per event and batched, and the bytes stay the canonical ones.
#[test]
fn borrowed_pack_document_every_frame_split_and_body_length_restarts_with_complete_custody(){
 let semio_framework_dsl_record::Shape::Record(make)=Original::shape()else{panic!("Record")};let mut bad=Vec::new();
 for frame in [16usize,63,64,65,200]{for length in [0usize,1,2,5,63,64,65,130,400]{for batched in [false,true]{
  let source=Original{name:"αβ x".repeat(length/4+1)[..].chars().take(length).collect(),enabled:length%2==0};let FieldValue::Record(record)=source.to_value()else{panic!("Record")};
  let mut options=EncodeOptions::default();options.frame_size=frame as u64;let expected=encode_document(&(make.ordinary)(),&record,&options).unwrap();
  let mut cursor=BorrowedPackDocumentCursor::with_options(&options).unwrap();let mut output=[0;7];let mut one=[0;1];let mut actual=Vec::new();let mut failure=None;
  for _ in 0..3000000{let first=exact(&cursor);let grant=RetainedCloneGrant{maximum_copy_bytes:first.maximum_copy_bytes+if batched{4096}else{0},..first};
   let measuring=cursor.output_len().is_none();match turn(grant,|effect|if batched{cursor.advance_batch(&source,spec(),&mut output,effect,1024,||false)}else if measuring{cursor.advance(&source,spec(),&mut [],effect)}else{cursor.advance(&source,spec(),&mut one,effect)}).0{Ok(step)=>{if batched{actual.extend_from_slice(&output[..step.written_bytes]);}else{actual.extend_from_slice(&one[..step.written_bytes]);}if step.complete{break;}}Err(error)=>{failure=Some(format!("{:?}",error.reason));break}}}
  if let Some(reason)=failure{bad.push(format!("frame {frame} length {length} batched {batched}: {reason}"));std::mem::forget(cursor);continue;}
  if actual!=expected{bad.push(format!("frame {frame} length {length} batched {batched}: bytes differ"));close(&mut cursor);continue;}
  close(&mut cursor);
 }}}
 assert!(bad.is_empty(),"{} failing combinations:\n{}",bad.len(),bad.join("\n"));
}
