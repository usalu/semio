//! 🧪️ Original octet sources retain canonical bytes across bounded output and grants.
use super::*;
use std::sync::atomic::{AtomicUsize,Ordering};
use semio_framework_pack_json::ArtifactCanonicalOctetSource;
use semio_framework_value::{ByteReadSource,ValueError};

struct Pages{pages:Vec<Vec<u8>>,length:usize,width:usize,reads:AtomicUsize}
impl ByteReadSource for Pages{
 fn byte_len(&self)->usize{self.length}
 fn byte_at(&self,index:usize)->Option<u8>{self.pages.get(index/self.width).and_then(|page|page.get(index%self.width)).copied()}
 fn read_bytes(&self,offset:usize,out:&mut[u8])->usize{self.reads.fetch_add(1,Ordering::Relaxed);let mut n=0;while n<out.len(){let Some(byte)=self.byte_at(offset+n)else{break};out[n]=byte;n+=1;}n}
}
impl ArtifactCanonicalJson for Pages{
 fn canonical_json_node(&self,path:&[usize])->Result<ArtifactCanonicalJsonNode<'_>,ValueError>{match path{[]=>Ok(ArtifactCanonicalJsonNode::Object(1)),[0]=>Ok(ArtifactCanonicalJsonNode::Text(ArtifactCanonicalJsonText::Octets(ArtifactCanonicalOctetSource::Source(self)))),_=>Err(super::super::invalid_path())}}
 fn canonical_json_key(&self,path:&[usize],index:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{if path.is_empty()&&index==0{Ok(ArtifactCanonicalJsonText::Contiguous("payload"))}else{Err(super::super::invalid_path())}}
}
fn pages(length:usize,width:usize)->Pages{let bytes:Vec<u8>=(0..length).map(|i|((i*73+19)%256)as u8).collect();Pages{pages:bytes.chunks(width).map(<[u8]>::to_vec).collect(),length,width,reads:AtomicUsize::new(0)}}
fn encode(source:&Pages,window:usize,copy:usize)->Vec<u8>{
 let mut cursor=ArtifactCanonicalJsonCursor::default();let mut result=Vec::new();let blocked=RetainedCloneGrant{maximum_items:0,maximum_copy_bytes:copy,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:64};let mut out=[0u8;64];let denied=cursor.encode_chunk_admitted(source,&mut out[..window],blocked).unwrap();assert_eq!(denied.written_bytes,0);assert_eq!(denied.ownership.progress(),Default::default());
 for _ in 0..100_000{if cursor.is_complete(){return result}let demand=cursor.next_encode_demand();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy.max(demand.copy_bytes),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:64};let step=cursor.encode_chunk_admitted(source,&mut out[..window],grant).unwrap();assert!(step.ownership.progress().fits(grant));assert!(step.written_bytes<=window);result.extend_from_slice(&out[..step.written_bytes]);}
 panic!("octet cursor failed to complete")
}
#[test]
fn canonical_octets_match_neutral_json_under_paged_tiny_and_denied_grants(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️octet-bulk.json")).unwrap();for row in law["rows"].as_array().unwrap(){let n=row["length"].as_u64().unwrap()as usize;let expected=row["json"].as_str().unwrap().as_bytes();for width in law["pageWidths"].as_array().unwrap(){let source=pages(n,width.as_u64().unwrap()as usize);for window in law["outputWindows"].as_array().unwrap(){for copy in law["copyGrants"].as_array().unwrap(){assert_eq!(encode(&source,window.as_u64().unwrap()as usize,copy.as_u64().unwrap()as usize),expected);}}}}
}
#[test]
fn canonical_octet_bulk_reads_each_group_once_when_the_window_contains_it(){
 let source=pages(4096,7);let actual=encode(&source,64,256);let law:serde_json::Value=serde_json::from_str(include_str!("🧫️octet-bulk.json")).unwrap();let row=law["rows"].as_array().unwrap().iter().find(|r|r["length"]==4096).unwrap();assert_eq!(actual,row["json"].as_str().unwrap().as_bytes());assert!(source.reads.load(Ordering::Relaxed)<=4096usize.div_ceil(3)+2);
}

#[test]
fn canonical_snapshot_octets_match_independent_record_digest_and_batch_bound(){
 let source=pages(4096,7);let law:serde_json::Value=serde_json::from_str(include_str!("🧫️octet-bulk.json")).unwrap();let row=law["rows"].as_array().unwrap().iter().find(|r|r["length"]==4096).unwrap();let mut digest=ArtifactCanonicalRecordDigest::default();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:64};let mut turns=0;
 while digest.digest().is_none(){let result=digest.advance(&source,b"edit-forward",&[0;32],grant);assert!(result.work<=1);assert!(result.result.unwrap().progress().fits(grant));turns+=1;assert!(turns<=300,"canonical octet digest exceeded its batch bound");}
 let expected:Vec<u8>=row["digest"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect();assert_eq!(digest.digest().unwrap().as_slice(),expected);
}
