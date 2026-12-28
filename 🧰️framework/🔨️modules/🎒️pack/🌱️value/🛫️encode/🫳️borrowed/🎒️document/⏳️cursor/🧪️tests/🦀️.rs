use super::*;
use crate::tests::{stock,turn};
use semio_framework_replication_codec::PackEncodeOptions as EncodeOptions;
fn encode_document(spec:&semio_framework_dsl_record::RecordSpec,record:&semio_framework_dsl_record::RecordValue,options:&EncodeOptions)->Result<Vec<u8>,semio_framework_pack_error::PackRefusal>{
 semio_framework_pack_record_encode::encode_document_controlled(spec,record,options,&mut semio_framework_value::native_encoding::NativeEncodeControl::new(1<<30,&mut |_|true))
}
/// 🏦️ Reference oracle for expression fields: printing a formula is paid original Work, so the controlled document encoder runs under a real Source turn and its finite stock.
fn encode_document_with_loan(spec:&semio_framework_dsl_record::RecordSpec,record:&semio_framework_dsl_record::RecordValue)->Vec<u8>{let big=1usize<<30;let stock=crate::tests::staged_rig::Stock{grant:RetainedCloneGrant{maximum_items:big,maximum_copy_bytes:big,maximum_capacity_bytes:big,maximum_release_bytes:big,maximum_depth:64},work:1<<40,submitted:Default::default(),partials:0,posts:0};let mut bank=crate::tests::staged_rig::EncodeBank::new(stock,false);let mut encoded=None;bank.run(big,64,|_,control|{encoded=Some(semio_framework_pack_record_encode::encode_document_controlled(spec,record,&Default::default(),control));Ok(())}).unwrap();bank.finish();encoded.unwrap().unwrap()}
use semio_framework_dsl_record::{BorrowedFieldSpec as F,BorrowedShape as B,RecordLayout,DslField,FieldValue};
use semio_framework_dsl_record_derive::DslRecord;
#[derive(Debug,PartialEq,DslRecord)]
struct Original{name:String,enabled:bool}

#[derive(Debug,PartialEq,DslRecord)]
struct ExpressionOriginal{formula:semio_framework_dsl_record::ExprValue,text:String}
#[test]
fn borrowed_pack_document_derived_expression_joins_original_symbol_and_default_codec(){
 use semio_framework_dsl_record::{ExprValue as E,ExprOp,BorrowedDslRecord};let source=ExpressionOriginal{formula:E::Binary(ExprOp::Add,Box::new(E::Num(1.0)),Box::new(E::Binary(ExprOp::Add,Box::new(E::Num(2.0)),Box::new(E::Num(3.0))))),text:"1 + (2 + 3)".into()};let semio_framework_dsl_record::Shape::Record(make)=ExpressionOriginal::shape()else{panic!("derived Record")};let FieldValue::Record(record)=source.to_value()else{panic!("derived Record")};let expected=encode_document_with_loan(&(make.ordinary)(),&record);let mut cursor=BorrowedPackDocumentCursor::default();let mut actual=Vec::new();let mut output=[0;1];for _ in 0..2000000{let grant=exact(&cursor);let(step,birth,free)=turn(grant,|effect|cursor.advance(&source,ExpressionOriginal::RECORD,&mut output,effect).unwrap());assert_eq!((birth,free),(step.progress.retained_capacity_bytes,0));assert!(step.progress.fits(grant));actual.extend_from_slice(&output[..step.written_bytes]);if step.complete{break;}}let complete=cursor.is_complete();close(&mut cursor);assert!(complete);assert_eq!(actual,expected);let mut accepted=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(65536,&mut accepted);assert_eq!(source.to_value_controlled(&mut control).unwrap(),FieldValue::Record(record));
}
static FIELDS:[F;2]=[F::new(0,"name",B::Text),F::new(1,"enabled",B::Bool)];
fn spec()->BorrowedRecordSpec{BorrowedRecordSpec{keyword:None,layout:RecordLayout::Inline,fields:&FIELDS}}
fn exact(cursor:&BorrowedPackDocumentCursor)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:cursor.next_copy_byte_demand().unwrap(),maximum_capacity_bytes:cursor.next_capacity_byte_demand().unwrap(),maximum_release_bytes:0,maximum_depth:cursor.next_depth_demand().unwrap()}}
fn close(cursor:&mut BorrowedPackDocumentCursor){for _ in 0..300000{let demand=cursor.retirement_demands().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let(step,birth,free)=turn(grant,|effect|cursor.close(effect).unwrap());assert_eq!(birth,0);assert_eq!(free,step.progress.released_bytes);assert!(step.progress.fits(grant));if step.complete{assert!(cursor.terminal_is_empty());return;}}panic!("document owners did not close");}
#[test]
fn borrowed_pack_document_default_codec_exact_original_output_and_cancellation(){
 assert!(std::mem::size_of::<BorrowedPackDocumentCursor>()<=4096);
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 for row in fixture["records"].as_array().unwrap(){
  let source=Original{name:row["name"].as_str().unwrap().into(),enabled:row["enabled"].as_bool().unwrap()};let Bowned=Original::shape();let semio_framework_dsl_record::Shape::Record(make)=Bowned else{panic!("original Record")};let FieldValue::Record(record)=source.to_value()else{panic!("original Record")};let expected=encode_document(&(make.ordinary)(),&record,&Default::default()).unwrap();
  let mut cursor=BorrowedPackDocumentCursor::default();let mut output=[0;1];let mut actual=Vec::new();let mut requested=false;
  for _ in 0..2000000{let grant=exact(&cursor);let source_request=cursor.measure&&cursor.phase==Phase::Segment&&cursor.staged_hashed==cursor.staged_end&&cursor.compressed.is_none()&&!cursor.deflate.is_complete()&&!cursor.need_raw&&cursor.deflate.phase().as_str()=="input"&&cursor.staged_start==cursor.staged_end&&!cursor.raw_done;if source_request{assert!(grant.maximum_copy_bytes>=fixture["controlBookkeeping"]["minimumGrantCopyBytes"].as_u64().unwrap()as usize);}
if grant.maximum_copy_bytes!=0{let(zero,birth,free)=turn(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-1,..grant},|effect|cursor.advance(&source,spec(),&mut output,effect).unwrap());assert_eq!(zero.progress,Default::default());assert_eq!((birth,free),(0,0));}
   let(step,birth,free)=turn(grant,|effect|cursor.advance(&source,spec(),&mut output,effect).unwrap());assert_eq!(birth,step.progress.retained_capacity_bytes);assert_eq!(free,0);assert!(step.progress.fits(grant));if source_request{assert!(cursor.need_raw);assert_eq!(step.progress.copied_items,1);assert_eq!(step.progress.copied_bytes,fixture["controlBookkeeping"]["copyBytes"].as_u64().unwrap()as usize);requested=true;}actual.extend_from_slice(&output[..step.written_bytes]);if step.complete{break;}}
  assert!(requested);assert!(cursor.is_complete());assert_eq!(cursor.output_len(),Some(expected.len()));assert_eq!(actual,expected);close(&mut cursor);
  let code="const z=require('node:zlib');const a=Buffer.from(process.argv[1],'hex');let p=32;const v=()=>{let n=0,s=0,b;do{b=a[p++];n+=(b&127)*2**s;s+=7;}while(b&128);return n;};let count=0;while(p<a.length-84){const k=a[p++],f=a[p++],n=v(),raw=f&1?v():n;const body=a.subarray(p,p+n);if(f&1){if(f!==3)throw Error('codec');if(z.inflateRawSync(body).length!==raw)throw Error('raw');count++;}p+=n+4;}if(count!==3)throw Error('segments');";
  let hex: String=actual.iter().map(|byte|format!("{byte:02x}")).collect();let oracle=std::process::Command::new("bun").args(["-e",code,&hex]).output().unwrap();assert!(oracle.status.success(),"{}",String::from_utf8_lossy(&oracle.stderr));
  for stop in fixture["cancelStops"].as_array().unwrap(){let mut cursor=BorrowedPackDocumentCursor::default();let mut prefix=Vec::new();for _ in 0..stop.as_u64().unwrap(){let step=turn(exact(&cursor),|effect|cursor.advance(&source,spec(),&mut output,effect)).0.unwrap();prefix.extend_from_slice(&output[..step.written_bytes]);if step.complete{break;}}assert!(expected.starts_with(&prefix));close(&mut cursor);}
 }
}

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

/// 🏃️ Under a grant that funds whole runs, one segment event stages a run of raw bytes and drives every compressor step it feeds, and the symbol discovery hashes the text in sixty-four byte events, and the emitting pass lends the measured pass's kept compressed bytes a block per event without projecting or deflating again: the document is the canonical one byte for byte, and its events stay proportional to runs of raw bytes of one pass.
#[test]
fn borrowed_pack_document_segment_runs_match_the_canonical_oracle_in_events_per_run(){
 let source=Original{name:"run-based segment text ".repeat(800),enabled:true};let semio_framework_dsl_record::Shape::Record(make)=Original::shape()else{panic!("Record")};let FieldValue::Record(record)=source.to_value()else{panic!("Record")};let expected=encode_document(&(make.ordinary)(),&record,&Default::default()).unwrap();
 let mut cursor=BorrowedPackDocumentCursor::default();let mut output=[0;4096];let mut actual=Vec::new();let mut events=0usize;
 for _ in 0..3000000{let first=exact(&cursor);let grant=RetainedCloneGrant{maximum_copy_bytes:first.maximum_copy_bytes+65536,..first};
  let(result,birth,free)=turn(grant,|effect|cursor.advance(&source,spec(),&mut output,effect));let step=result.unwrap();assert_eq!((birth,free),(step.progress.retained_capacity_bytes,0));assert!(step.progress.fits(grant));assert!(step.progress.copied_items<=1);events+=1;actual.extend_from_slice(&output[..step.written_bytes]);if step.complete{break;}}
 assert!(cursor.is_complete());assert_eq!(actual,expected);close(&mut cursor);
 let raw=source.name.len();let fixed=64+(64*size_of::<crate::Frame>()).div_ceil(4096)+crate::BUCKET_ROWS+(crate::BUCKET_ROWS*size_of::<crate::Bucket>()).div_ceil(4096)+8;assert!(events<raw.div_ceil(8)+raw.div_ceil(64)+fixed,"{events} events for {raw} raw body bytes: an eighth of the raw bytes for the measuring pass and the kept compressed bytes, a sixty-fourth for the hashing pass over the text, and the fixed frame and bucket births");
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

#[derive(Debug,PartialEq,DslRecord)]
struct ChunkOriginal{#[dsl(base64)]data:Vec<u8>}
static CHUNK_FIELDS:[F;1]=[F::new(0,"data",B::Bytes64)];
struct PagedChunkOriginal{data:semio_framework_value::paged::PagedBytes<{isize::MAX as usize}>}
impl semio_framework_dsl_record::native_encoding::FieldProjectionSource for PagedChunkOriginal{
 fn projection_view(&self,path:&[usize])->Result<semio_framework_dsl_record::native_encoding::FieldProjectionView<'_>,semio_framework_value::ValueError>{use semio_framework_dsl_record::native_encoding::FieldProjectionView as V;match path{[]=>Ok(V::Record(&[0])),[0]=>Ok(V::BytesSource(&self.data)),_=>Err(semio_framework_dsl_record::native_encoding::projection_path_error())}}
}

#[test]
fn borrowed_pack_document_standard_chunks_preserve_original_and_independent_hash(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🧱️chunks/🔣️.json")).unwrap();let pattern:Vec<u8>=fixture["pattern"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as u8).collect();let source=ChunkOriginal{data:pattern.repeat(fixture["repeat"].as_u64().unwrap()as usize)};let original=source.data.as_ptr();
 let semio_framework_dsl_record::Shape::Record(make)=ChunkOriginal::shape()else{panic!("Record")};let FieldValue::Record(record)=source.to_value()else{panic!("Record")};let expected=encode_document(&(make.ordinary)(),&record,&Default::default()).unwrap();let spec=BorrowedRecordSpec{keyword:None,layout:RecordLayout::Inline,fields:&CHUNK_FIELDS};let native=PagedChunkOriginal{data:semio_framework_value::paged::PagedBytes::try_from_slice(&source.data).unwrap()};let native_pointer=native.data.retained_bytes().backing_ptr(0);for source_view in [&source as &dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,&native]{let mut cursor=BorrowedPackDocumentCursor::default();let mut actual=Vec::new();let mut output=[0;64];
 for _ in 0..10000000{let grant=exact(&cursor);let(step,birth,free)=turn(grant,|effect|cursor.advance(source_view,spec,&mut output,effect).unwrap());assert_eq!((birth,free),(step.progress.retained_capacity_bytes,0));assert!(step.progress.fits(grant));assert!(birth<=4096);actual.extend_from_slice(&output[..step.written_bytes]);if step.complete{break;}}
 let complete=cursor.is_complete();let entries=cursor.chunk_entries.len();if complete{assert_eq!(entries,fixture["chunks"].as_u64().unwrap()as usize);assert_eq!(cursor.chunk_entries[0].hash,*blake3::hash(&source.data).as_bytes());}close(&mut cursor);assert!(complete);assert_eq!(actual.len(),expected.len());assert!(actual==expected,"first chunk document mismatch at {:?}",actual.iter().zip(&expected).position(|(actual,expected)|actual!=expected));assert_eq!(source.data.as_ptr(),original);assert_eq!(native.data.retained_bytes().backing_ptr(0),native_pointer);}
}

#[test]
fn borrowed_pack_document_chunk_frontiers_cancel_with_exact_original_retirement(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🧱️chunks/🔣️.json")).unwrap();let pattern:Vec<u8>=fixture["pattern"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as u8).collect();let source=ChunkOriginal{data:pattern.repeat(fixture["repeat"].as_u64().unwrap()as usize)};let original=source.data.as_ptr();let spec=BorrowedRecordSpec{keyword:None,layout:RecordLayout::Inline,fields:&CHUNK_FIELDS};
 let native=PagedChunkOriginal{data:semio_framework_value::paged::PagedBytes::try_from_slice(&source.data).unwrap()};let native_pointer=native.data.retained_bytes().backing_ptr(0);for source_view in [&source as &dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,&native]{
 for target in fixture["cancelFrontiers"].as_array().unwrap(){let target=target.as_str().unwrap();let frontier=match target{"ChunkBirth"=>Phase::ChunkBirth,"ChunkRead"=>Phase::ChunkRead,"ChunkCatalog"=>Phase::ChunkCatalog,"ChunkPrefix"=>Phase::ChunkPrefix,"ChunkEmit"=>Phase::ChunkEmit,"ChunkChecksum"=>Phase::ChunkChecksum,"TablePrefix"=>Phase::TablePrefix,"TableBody"=>Phase::TableBody,"TableChecksum"=>Phase::TableChecksum,_=>panic!("unknown cancellation frontier")};let mut cursor=BorrowedPackDocumentCursor::default();let mut output=[0;1];let mut reached=false;
  for _ in 0..10000000{if cursor.phase==frontier{reached=true;break;}let grant=exact(&cursor);let(step,birth,free)=turn(grant,|effect|cursor.advance(source_view,spec,&mut output,effect).unwrap());assert_eq!((birth,free),(step.progress.retained_capacity_bytes,0));assert!(step.progress.fits(grant));if step.complete{break;}}
  let demand=cursor.retirement_demands().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let mut denied=vec![RetainedCloneGrant{maximum_items:0,..grant}];if demand.copy_bytes!=0{denied.push(RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant});}if demand.release_bytes!=0{denied.push(RetainedCloneGrant{maximum_release_bytes:demand.release_bytes-1,..grant});}if demand.depth!=0{denied.push(RetainedCloneGrant{maximum_depth:demand.depth-1,..grant});}
  for denied in denied{let(step,birth,free)=turn(denied,|effect|cursor.close(effect).unwrap());assert_eq!(step.progress,Default::default());assert_eq!((birth,free),(0,0));}close(&mut cursor);assert!(reached,"missing original frontier{target}");assert_eq!(source.data.as_ptr(),original);
 }
 assert_eq!(native.data.retained_bytes().backing_ptr(0),native_pointer);}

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

/// 🪙️ A direct document turn cannot bind an original or mutate output below its quoted Work.
#[test]
fn direct_document_short_first_work_is_transactional(){
 use semio_framework_value::{RetainedWorkOutcome,RetainedWorkPoll};
 use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
 let law:serde_json::Value=serde_json::from_str(include_str!("funded-document.json")).unwrap();
 let first=Original{name:law["firstSource"].as_str().unwrap().into(),enabled:true};
 let second=Original{name:law["nextSource"].as_str().unwrap().into(),enabled:true};
 let mut cursor=BorrowedPackDocumentCursor::default();let quote=cursor.next_work_demand_with_source(&first).unwrap();assert!(quote>=law["shortBy"].as_u64().unwrap());
 let demand=exact(&cursor);let mut output=[law["outputSentinel"].as_u64().unwrap() as u8;8];
 let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:256};
 let mut bank=EffectBank::new(Wallet::new(stock,1000));
 let short=quote-law["shortBy"].as_u64().unwrap();
 let(poll,_)=bank.run(demand,short,|effect|{let before=effect.performed_work();let result=cursor.advance(&first,spec(),&mut output,effect);let spent=effect.performed_work()-before;RetainedWorkPoll::Complete(RetainedWorkOutcome::<_,()>{result:Ok((result,spent)),work:spent})});
 let RetainedWorkPoll::Complete(done)=poll else{panic!("direct document action did not return")};let(result,spent)=done.result.unwrap();let step=result.unwrap();
 assert_eq!(bank.take_admitted(),None);
 assert_eq!(step.progress,RetainedCloneProgress::default());assert_eq!(step.written_bytes,0);assert_eq!(spent,0);assert_eq!(cursor.last_turn_work(),0);
 assert_eq!(cursor.identity,None);assert!(cursor.spec.is_none());assert_eq!(output,[law["outputSentinel"].as_u64().unwrap() as u8;8]);assert_eq!(cursor.next_work_demand_with_source(&second).unwrap(),quote);
 let(poll,_)=bank.run(demand,quote,|effect|{let before=effect.performed_work();let result=cursor.advance(&second,spec(),&mut output,effect);let spent=effect.performed_work()-before;RetainedWorkPoll::Complete(RetainedWorkOutcome::<_,()>{result:Ok((result,spent)),work:spent})});
 let RetainedWorkPoll::Complete(done)=poll else{panic!("exact document action did not return")};let(result,spent)=done.result.unwrap();let step=result.unwrap();
 assert_eq!(bank.take_admitted(),Some(true));
 assert!(step.progress.copied_items>0||step.progress.retained_capacity_bytes>0);assert!(spent>0&&spent<=u128::from(quote));assert_eq!(cursor.identity,Some(FieldProjectionSource::projection_identity(&second)));
 close(&mut cursor);
}
