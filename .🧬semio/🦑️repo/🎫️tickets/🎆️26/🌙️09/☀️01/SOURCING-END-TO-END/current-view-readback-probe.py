from pathlib import Path
p=Path(__file__).with_name("current-view-readback-batch.py")
s=p.read_text().split("source=r\'\'\'",1)[1].split("\'\'\'",1)[0]
start=s.index("    #[test]\n    fn fixture_matches_the_stored_descriptor()")
end=s.index("    #[test]\n    fn descriptor_comparison_requires_every_field()", start)
s=s[:start]+s[end:]
shim='''extern crate self as semio_s_artifact_sourcing_curation_catalog;
pub mod object { #[derive(Clone)] pub struct Media { pub uri:String, pub media_type:String, pub byte_length:Option<u64>, pub sha256:Option<String> } }
#[derive(Default)] pub struct CurationSnapshot { pub stock_extra:Vec<Row> }
pub struct Row { pub id:String, pub images:Vec<Image> }
pub struct Image { pub id:String, pub media:object::Media, pub width:Option<u32>, pub height:Option<u32> }
mod candidate {
'''
extra=r'''
#[cfg(test)] mod probe {
 use super::*;
 use crate::{Row,Image};
 #[test] fn exact_actor_snapshot_and_ambiguous_refusal() {
  let hash="ab".repeat(32); let media=semio_s_artifact_sourcing_curation_catalog::object::Media {uri:format!("blob:{hash}"),media_type:"image/png".into(),byte_length:Some(12),sha256:Some(hash.clone())};
  let mut snapshot=CurationSnapshot::default(); snapshot.stock_extra.push(Row{id:"é".into(),images:vec![Image{id:"p".into(),media:media.clone(),width:Some(2),height:Some(3)}]});
  let mut request=b"2:\xc3\xa91:p".to_vec(); request.extend_from_slice(hash.as_bytes());request.extend_from_slice(b"000000000000000c0000000200000003");
  let mut out=[0u8;16];assert_eq!(query(&snapshot,42,&request,&mut out,&mut |_| true),Some(16));assert_eq!(&out,b"000000000000002a");
  assert_eq!(query(&snapshot,42,&request,&mut out,&mut |_| false),None);
  snapshot.stock_extra[0].images.push(Image{id:"p".into(),media,width:Some(2),height:Some(3)});assert_eq!(query(&snapshot,42,&request,&mut out,&mut |_| true),None);
 }
}
}
'''
print("PROBE_START")
print(shim+s+extra)
print("PROBE_END")
