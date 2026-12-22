//! 🧪️ Paged entropy follows independently decoded neutral lossless pixels.
use super::*;
use semio_framework_value::{PagedList,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueError,paged::PagedBytes};
#[path="../../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"] mod effect;
struct Tree{alphabet:usize,one:Option<u16>,zero:u16,one_bit:u16}
impl PrefixTable for Tree{
 fn ready(&self)->bool{true} fn alphabet_size(&self)->usize{self.alphabet} fn active_symbols(&self)->usize{if self.one.is_some(){1}else{2}} fn single_symbol(&self)->Option<u16>{self.one}
 fn prefix_demand(&self,_:u32,_:usize)->Result<(RetirementDemand,u64,usize),ValueError>{Ok((RetirementDemand{copy_bytes:2,depth:1,..Default::default()},1,1))}
 fn prefix_paid(&self,code:u32,depth:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Option<u16>,RetainedCloneProgress)>,ValueError>{let g=effect.grant();if g.maximum_items==0||g.maximum_copy_bytes<2||g.maximum_depth==0||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}Ok(Some((if depth==1{Some(if code==0{self.zero}else{self.one_bit})}else{None},RetainedCloneProgress{copied_items:1,copied_bytes:2,..Default::default()})))}
}
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:8,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64}}
#[test]
fn paid_literal_matches_independent_neutral_pixels(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🔣️literal.json")).unwrap();
 for row in law["valid"].as_array().unwrap(){
  let hex=row["payload_hex"].as_str().unwrap();let bytes:Vec<u8>=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
  let mut list=PagedList::<u8,8192>::with_page_items(1);for b in bytes{list.try_push(b).unwrap()}let mut pages=PagedBytes::from_retained_bytes(list);
  let green:Vec<u16>=serde_json::from_value(row["green_symbols"].clone()).unwrap();let tree=|alphabet,values:&[u16]|Tree{alphabet,one:if values.len()==1{Some(values[0])}else{None},zero:values[0],one_bit:*values.last().unwrap()};
  let g=tree(280,&green);let r=tree(256,&[row["red_symbol"].as_u64().unwrap() as u16]);let b=tree(256,&[row["blue_symbol"].as_u64().unwrap() as u16]);let a=tree(256,&[row["alpha_symbol"].as_u64().unwrap() as u16]);let dist=tree(40,&[0]);let trees:[&dyn PrefixTable;5]=[&g,&r,&b,&a,&dist];
  {
   let(mut cursor,_)=effect::with_effect(grant(),64,&mut None,|e|PaidPagedLiteral::admit(&pages,row["start_bit"].as_u64().unwrap() as usize,row["end_bit"].as_u64().unwrap() as usize,trees,1,1,1,false,e)).unwrap().unwrap().unwrap();assert_eq!(cursor.width,1);let mut pixel=None;
   for _ in 0..64{if cursor.complete(){break}let (d,w,items)=cursor.next_demand().unwrap();assert!(w<=64);let mut denied=grant();denied.maximum_items=0;let before=cursor.frontier();assert!(effect::with_effect(denied,64,&mut None,|e|cursor.advance(false,e)).unwrap().unwrap().is_none());assert_eq!(cursor.frontier(),before);if w>1{assert!(effect::with_effect(grant(),w-1,&mut None,|e|cursor.advance(false,e)).unwrap().unwrap().is_none());assert_eq!(cursor.frontier(),before)}assert!(items<=grant().maximum_items&&d.depth<=grant().maximum_depth);let turn=effect::with_effect(grant(),64,&mut None,|e|cursor.advance(false,e)).unwrap().unwrap().unwrap();if turn.pixel.is_some(){pixel=turn.pixel}}
   assert!(cursor.complete());let expected:Vec<u8>=serde_json::from_value(row["rgba"].clone()).unwrap();assert_eq!(pixel.unwrap().as_slice(),expected.as_slice());
  }
  while !pages.cold_retire_page(usize::MAX).unwrap().terminal{}
 }
}
