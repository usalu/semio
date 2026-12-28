//! 📦️ A funded original chunk view is quoted before it lends bytes.
use super::*;
use std::cell::Cell;

struct ChunkSource { bytes: Vec<u8>, shape: String, calls: Cell<usize>, quote: u64, spent: u64 }
impl FieldProjectionSource for ChunkSource {
 fn projection_requires_funding(&self)->bool{true}
 fn projection_view(&self,_:&[usize])->Result<V<'_>,ValueError>{Err(invalid("unfunded chunk view"))}
 fn projection_work_demand(&self,path:&[usize])->Result<u64,ValueError>{assert_eq!(path,&[2,3]);Ok(self.quote)}
 fn projection_view_funded<'a>(&'a self,path:&[usize],effect:&mut RetainedAllocationEffect<'_>)->Result<Option<V<'a>>,ValueError>{
  assert_eq!(path,&[2,3]);if !effect.performed(self.spent)?{return Ok(None)}self.calls.set(self.calls.get()+1);
  Ok(Some(match self.shape.as_str(){"bytes"=>V::Bytes(&self.bytes),"intrinsic"=>V::IntrinsicBytes(&self.bytes),"source"=>V::BytesSource(&self.bytes),"intrinsic-source"=>V::IntrinsicBytesSource(&self.bytes),_=>unreachable!()}))
 }
}

#[test]
fn funded_chunk_replay_quotes_original_path_and_preserves_output_on_denial(){
 let law:serde_json::Value=serde_json::from_str(include_str!("funded-chunk.json")).unwrap();
 let bytes:Vec<u8>=law["bytes"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u8).collect();
 let expected:Vec<u8>=law["expected"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u8).collect();
 let mut cursor=BorrowedProjectedPackCursor::default();
 while !cursor.chunks.has_reserved_slot(){let capacity=cursor.chunks.next_allocation_bytes().unwrap();turn(grant(capacity,0),|effect|reserve_list(&mut cursor.chunks,effect).unwrap());}
 let mut path=[0usize;64];path[0]=2;path[1]=3;
 cursor.chunks.push_reserved(ChunkLocator{path,depth:2,offset:law["chunkOffset"].as_u64().unwrap() as usize,length:law["chunkLength"].as_u64().unwrap() as usize}).unwrap();
 let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:256};
 for shape in law["shapes"].as_array().unwrap(){
  let source=ChunkSource{bytes:bytes.clone(),shape:shape.as_str().unwrap().into(),calls:Cell::new(0),quote:law["projectionQuote"].as_u64().unwrap(),spent:law["projectionSpent"].as_u64().unwrap()};
  let quote=cursor.chunk_work_demand(&source,0).unwrap();assert_eq!(quote,source.quote+law["actionWork"].as_u64().unwrap());
  let mut bank=EffectBank::new(Wallet::new(stock,1000));let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:64};let mut output=[0xa5;3];
  for work in [quote-1,quote]{
   let(poll,_)=bank.run(grant,work,|effect|{let before=effect.performed_work();let result=cursor.chunk_bytes(&source,0,law["readOffset"].as_u64().unwrap() as usize,&mut output,effect);let spent=effect.performed_work()-before;RetainedWorkPoll::Complete(RetainedWorkOutcome::<_,()>{result:Ok((result,spent)),work:spent})});
   let RetainedWorkPoll::Complete(done)=poll else{panic!("chunk action did not return")};let(result,spent)=done.result.unwrap();
   assert_eq!(bank.take_admitted(),if work<quote{None}else{Some(true)});
   if work<quote{assert_eq!(result.unwrap(),None);assert_eq!(spent,0);assert_eq!(source.calls.get(),0);assert_eq!(output,[0xa5;3]);}
   else{assert_eq!(result.unwrap(),Some(expected.len()));assert_eq!(spent,u128::from(source.spent+1));assert_eq!(source.calls.get(),1);assert_eq!(output.as_slice(),expected);}
  }
 }
 close(&mut cursor);
}
