use super::*;
use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;
use semio_framework_value::ErasedSnapshotRetirement;
use crate::test_retirement::{native_turn,NativeWorkWallet};
fn base_grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:usize::MAX,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:64}}
fn effected<T>(control:&mut NativeDecodeControl<'_>,wallet:&mut NativeWorkWallet,grant:RetainedCloneGrant,quote:usize,run:impl FnOnce(&mut NativeDecodeControl<'_>,&mut semio_framework_value::RetainedAllocationEffect<'_>)->T)->T{let demand=semio_framework_value::RetirementDemand{copy_bytes:grant.maximum_copy_bytes,capacity_bytes:quote,release_bytes:grant.maximum_release_bytes,depth:grant.maximum_depth};native_turn::<_,semio_framework_value::ValueError>(control,wallet,|native|if quote==0{native.with_effect(base_grant(),64,|native,effect|run(native,&mut effect.nested(grant)))}else{native.with_allocated_effect(demand,64,|native,effect|run(native,&mut effect.nested(grant)))}).unwrap().expect("Deflate test work quote was not admitted")}
fn observe<T>(f:impl FnOnce()->T)->(T,usize,usize){semio_os_history_testing_retirement::observe_backing(f)}
fn receipt(owner:&mut RetainedHistoryDeflateDecode,g:RetainedCloneGrant,b:usize,r:usize)->usize{let(issued,p)=owner.take_receipt().unwrap();assert_eq!(issued,g);assert!(p.fits(g));assert_eq!((p.retained_capacity_bytes,p.released_bytes),(b,r));p.copied_bytes}
#[derive(Clone,Copy)]
struct OriginalPages<'a>{pages:&'a[&'a[u8]],page_bytes:usize,identity:OriginalWireSourceIdentity}
impl RetainedWireByteSource for OriginalPages<'_>{fn original_source_identity(&self)->OriginalWireSourceIdentity{self.identity}fn byte_at(&self,index:usize)->Option<u8>{if index>=self.identity.extent{return None}self.pages.get(index/self.page_bytes)?.get(index%self.page_bytes).copied()}}
fn hex(s:&str)->Vec<u8>{s.as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect()}
#[test]
fn original_history_deflate_receives_paid_pages_preserves_root_and_closes_original_window(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let reference:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/📡️replication/📐️format/🔎️verification/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let frame=reference["compressed"].as_array().unwrap().iter().find(|frame|frame["id"]==law["fixture"]).unwrap();let mut wire=vec![0xaa];wire.extend_from_slice(&hex(frame["storedHex"].as_str().unwrap()));let end=wire.len();wire.push(0xbb);let expected=hex(frame["rawHex"].as_str().unwrap());let axes=&law["grant"];let n=|s:&str|axes[s].as_u64().unwrap()as usize;let g=RetainedCloneGrant{maximum_items:n("maximumItems"),maximum_copy_bytes:n("maximumCopyBytes"),maximum_capacity_bytes:n("maximumCapacityBytes"),maximum_release_bytes:n("maximumReleaseBytes"),maximum_depth:n("maximumDepth")};let limit=law["maximumAllocationBytes"].as_u64().unwrap()as usize;let maximum=law["maximumTurns"].as_u64().unwrap()as usize;
 for paged in[false,true]{let page_bytes=if paged{2}else{wire.len()};let pages=wire.chunks(page_bytes).collect::<Vec<_>>();let original=OriginalPages{pages:&pages,page_bytes,identity:OriginalWireSourceIdentity{range_start:0,address:wire.as_ptr()as usize,extent:wire.len(),authority:Some((43,7))}};let source=super::original_range::OriginalDeflateRange::new(&original,(1,end)).unwrap();assert_eq!(source.byte_at(0),None);assert_eq!(source.byte_at(end),None);assert_eq!(source.original_source_identity(),original.original_source_identity());for cut in law["cuts"].as_array().unwrap(){let cut=cut.as_u64().unwrap()as usize;let mut callback=|_|true;let mut recipient=NativeDecodeRetirementRecipient::new();let mut wallet=NativeWorkWallet::new(1_000_000,4096);let mut control=NativeDecodeControl::new(limit,&mut callback);control.install_retirement_recipient(&mut recipient).unwrap();let (owner,b,r)=observe(||RetainedHistoryDeflateDecode::admit(&source,(1,end),expected.len(),law["maximumFrameBytes"].as_u64().unwrap()as usize,&control,g).unwrap());assert_eq!((b,r),(0,0));let mut owner=owner.unwrap();receipt(&mut owner,g,b,r);let(mut birth,mut release,mut copied)=(b,r,0);for _ in 0..maximum{if owner.produced_bytes()>=cut&&cut<expected.len()||owner.is_ready(){break}let d=owner.demands(&source,&control).unwrap();for(axis,denied)in[RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_depth:d.depth.saturating_sub(1),..g},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes.saturating_sub(1),..g},RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes.saturating_sub(1),..g},RetainedCloneGrant{maximum_release_bytes:d.release_bytes.saturating_sub(1),..g}].into_iter().enumerate(){if axis==2&&d.copy_bytes==0||axis==3&&d.capacity_bytes==0||axis==4&&d.release_bytes==0{continue}let(step,b,r)=observe(||effected(&mut control,&mut wallet,denied,d.capacity_bytes,|c,e|owner.step(&source,c,e)).unwrap());assert_eq!(step,RetainedHistoryDeflateStep::Blocked);assert_eq!((b,r),(0,0));assert!(owner.receipt().is_none())}let(step,b,r)=observe(||effected(&mut control,&mut wallet,g,d.capacity_bytes,|c,e|owner.step(&source,c,e)).unwrap());assert_ne!(step,RetainedHistoryDeflateStep::Blocked,"demand{d:?} grant{g:?} cut{cut} produced{}",owner.produced_bytes());copied+=receipt(&mut owner,RetainedCloneGrant{maximum_capacity_bytes:if d.capacity_bytes==0{g.maximum_capacity_bytes}else{d.capacity_bytes},..g},b,r);birth+=b;release+=r;}
  let mut payload=None;if cut==expected.len(){assert!(owner.is_ready());assert_eq!(owner.consumed_end(),end);assert!(owner.take_ready_into(&mut payload,g).unwrap())}else{assert_eq!(owner.produced_bytes(),cut);owner.cancel();assert!(owner.take_partial_into(&mut payload,g).unwrap())}receipt(&mut owner,g,0,0);let payload=payload.as_mut().unwrap();if cut==expected.len(){let provenance:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/semantic-source.json")).unwrap();let proof=super::semantic_sources::HistorySemanticSources::new(&original,payload,(1,end),expected.len()).unwrap();let(dictionary,semantic)=proof.sources().unwrap();assert_eq!(dictionary.byte_at(0),Some(provenance["prefixByte"].as_u64().unwrap() as u8));assert_eq!(semantic.byte_at(0),expected.first().copied());assert!(super::semantic_sources::HistorySemanticSources::new(&original,payload,(provenance["wrongRangeStart"].as_u64().unwrap() as usize,end),expected.len()).is_none());assert!(super::semantic_sources::HistorySemanticSources::new(&original,payload,(1,end),expected.len()+provenance["wrongLengthDelta"].as_u64().unwrap() as usize).is_none());let foreign=OriginalPages{pages:&pages,page_bytes,identity:OriginalWireSourceIdentity{authority:Some((provenance["foreignAuthority"][0].as_u64().unwrap(),provenance["foreignAuthority"][1].as_u64().unwrap())),..original.identity}};assert!(super::semantic_sources::HistorySemanticSources::new(&foreign,payload,(1,end),expected.len()).is_none());}else{assert!(super::semantic_sources::HistorySemanticSources::new(&original,payload,(1,end),expected.len()).is_none());}assert_eq!(payload.compressed_source_identity(),source.original_source_identity());assert_eq!(payload.original_range(),(1,end));let identity=RetainedWireByteSource::original_source_identity(payload);assert_eq!(identity.extent,cut);assert!(copied>=owner.consumed_end()-1+2*cut,"payload copies {copied} cover every consumed and produced byte; structural headers add the rest");for index in 0..cut{assert_eq!(payload.byte_at(index),Some(expected[index]))}for _ in 0..maximum{if owner.terminal_is_empty(){break}assert_eq!(owner.demands(&source,&control).unwrap().copy_bytes,0);let(step,b,r)=observe(||owner.close_step(&source,&control,g).unwrap());assert_ne!(step,RetainedHistoryDeflateStep::Blocked);copied+=receipt(&mut owner,g,b,r);birth+=b;release+=r;}assert!(owner.terminal_is_empty());assert_eq!(RetainedWireByteSource::original_source_identity(payload),identity);for _ in 0..maximum{if payload.terminal_is_empty(){break}let(p,b,r)=observe(||effected(&mut control,&mut wallet,g,payload.close_demands().unwrap().capacity_bytes,|_,e|payload.close_step(e)).unwrap());assert!(p.fits(g));assert_eq!((p.retained_capacity_bytes,p.released_bytes),(b,r));birth+=b;release+=r;}assert!(payload.terminal_is_empty());assert_eq!(birth,release);let(_,b,r)=observe(||drop(owner));assert_eq!((b,r),(0,0));drop(control);assert!(recipient.terminal_is_empty());
 }}
}

/// 🔗️ The original source range refuses overflow and an altered authority without copying.
#[test]
fn original_deflate_range_preserves_and_checks_original_authority() {
 struct Mutable<'a> { bytes:&'a [u8], identity:std::cell::Cell<OriginalWireSourceIdentity> }
 impl RetainedWireByteSource for Mutable<'_> {
  fn original_source_identity(&self)->OriginalWireSourceIdentity { self.identity.get() }
  fn byte_at(&self,index:usize)->Option<u8> { self.bytes.get(index).copied() }
  fn contiguous(&self,start:usize,length:usize)->Option<&[u8]> { self.bytes.get(start..start.checked_add(length)?) }
 }
 let bytes=[1,2,3,4]; let identity=OriginalWireSourceIdentity { address:bytes.as_ptr() as usize,extent:4,range_start:0,authority:Some((43,7)) };
 let original=Mutable { bytes:&bytes,identity:std::cell::Cell::new(identity) };
 assert!(super::original_range::OriginalDeflateRange::new(&original,(1,5)).is_none());
 let range=super::original_range::OriginalDeflateRange::new(&original,(1,3)).unwrap();
 assert_eq!(range.original_source_identity(),identity); assert_eq!(range.byte_at(1),Some(2)); assert_eq!(range.byte_at(0),None);
 assert_eq!(range.contiguous(1,2),Some(&bytes[1..3])); assert!(range.contiguous(2,2).is_none());
 original.identity.set(OriginalWireSourceIdentity { authority:Some((43,8)),..identity });
 assert_eq!(range.byte_at(1),None); assert_ne!(range.original_source_identity(),identity);
}

/// 🔒️ A partial payload cannot become authenticated merely by matching the expected length.
#[test]
fn semantic_sources_reject_unverified_equal_length_payload() {
 let bytes=[0xaa,0x01,0xbb]; let original=bytes.as_slice();
 let payload=RetainedHistoryDeflatePayload { original:original.original_source_identity(),range:(1,2),verified_complete:false,pages:ManuallyDrop::new(PagedList::empty()) };
 assert!(super::semantic_sources::HistorySemanticSources::new(original,&payload,(1,2),0).is_none());
}


#[test]
fn semantic_identity_plan_uses_verified_distinct_sources_and_paid_turns() {
 use super::semantic_id::{SemanticIdCursor,SemanticIdPlan};
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/semantic-id.json")).unwrap();
 for case in law["cases"].as_array().unwrap() {
  let wire=hex(case["storedHex"].as_str().unwrap()); let raw=hex(case["rawHex"].as_str().unwrap());
  let pages=[wire.as_slice()]; let original=OriginalPages{pages:&pages,page_bytes:wire.len(),identity:OriginalWireSourceIdentity{address:wire.as_ptr() as usize,extent:wire.len(),range_start:0,authority:Some((43,7))}};
  let g=base_grant(); let mut callback=|_|true; let mut recipient=NativeDecodeRetirementRecipient::new(); let mut wallet=NativeWorkWallet::new(1_000_000,4096); let mut control=NativeDecodeControl::new(1_000_000,&mut callback); control.install_retirement_recipient(&mut recipient).unwrap();
  let mut owner=RetainedHistoryDeflateDecode::admit(&original,(0,wire.len()),raw.len(),1024,&control,g).unwrap().unwrap(); owner.take_receipt().unwrap();
  for _ in 0..10000 { if owner.is_ready(){break} let d=owner.demands(&original,&control).unwrap(); assert_ne!(effected(&mut control,&mut wallet,g,d.capacity_bytes,|c,e|owner.step(&original,c,e)).unwrap(),RetainedHistoryDeflateStep::Blocked); owner.take_receipt().unwrap(); }
  assert!(owner.is_ready()); let mut output=None; assert!(owner.take_ready_into(&mut output,g).unwrap()); owner.take_receipt().unwrap(); let payload=output.as_mut().unwrap();
  { let sources=super::semantic_sources::HistorySemanticSources::new(&original,payload,(0,wire.len()),raw.len()).unwrap(); let mut cursor=SemanticIdCursor::new(&sources,(0,raw.len())).unwrap();
   let denied=RetainedCloneGrant{maximum_copy_bytes:0,..g}; assert!(effected(&mut control,&mut wallet,denied,0,|_,e|cursor.step(&sources,e)).unwrap().is_none());
   let mut result=None; for _ in 0..12 { let (plan,progress)=effected(&mut control,&mut wallet,g,0,|_,e|cursor.step(&sources,e)).unwrap().unwrap(); assert_eq!((progress.copied_items,progress.copied_bytes),(1,1)); if plan.is_some(){result=plan;break} }
   let expected=match case["kind"].as_str().unwrap(){"inline"=>SemanticIdPlan::Inline((2,4)),"dictionary"=>SemanticIdPlan::Dictionary(5),"dictionary-uuid"=>SemanticIdPlan::DictionaryUuid(5,(2,18)),"prior"=>SemanticIdPlan::Prior(5),_=>panic!("unknown fixture")}; assert_eq!(result,Some(expected));
   let foreign=OriginalPages{identity:OriginalWireSourceIdentity{authority:Some((43,8)),..original.identity},..original}; assert!(super::semantic_sources::HistorySemanticSources::new(&foreign,payload,(0,wire.len()),raw.len()).is_none());
  }
  for _ in 0..10000 {if owner.terminal_is_empty(){break} owner.close_step(&original,&control,g).unwrap(); owner.take_receipt().unwrap();} assert!(owner.terminal_is_empty());
  for _ in 0..10000 {if payload.terminal_is_empty(){break} let d=payload.close_demands().unwrap(); effected(&mut control,&mut wallet,g,d.capacity_bytes,|_,e|payload.close_step(e)).unwrap();} assert!(payload.terminal_is_empty()); drop(control); assert!(recipient.terminal_is_empty());
 }
}
