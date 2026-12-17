use owned_byte_list::{PagedList,list::owned_byte::PagedByteOwnedCursor};
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet,RetainedCloneGrant,RetainedCloneProgress,RetainedAllocationEffect,RetainedWorkOutcome,ValueError};
const N:usize=256;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
fn run<T>(bank:&mut EffectBank,work:u64,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<(T,RetainedCloneProgress),ValueError>)->T{
 let turn=bank.run_outcome(grant(),work,|effect|{let result=f(effect);RetainedWorkOutcome{result,work:effect.performed_work()}});
 let result=turn.result.unwrap();assert!(result.1.fits(grant()));if turn.work>0{assert_eq!(bank.take_admitted(),Some(true));}else{assert_eq!(bank.take_admitted(),None);}result.0
}
fn main(){
 let expected:Vec<u8>=(0..60).map(|i|(i*17)as u8).collect();
 let mut turns=0;
 for cut in 0..400 {
  let mut list=PagedList::<u8,N>::with_payload_page_bytes(2).unwrap();for &v in &expected{list.try_push(v).unwrap()}
  let identity=list.get(0).unwrap() as *const u8;let mut source=Some(list);
  let mut bank=EffectBank::new(Wallet::new(RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128},100000));
  let denied=run(&mut bank,0,|effect|PagedByteOwnedCursor::begin(&mut source,effect));assert!(denied.is_none()&&source.is_some());
  let mut cursor=run(&mut bank,1,|effect|PagedByteOwnedCursor::begin(&mut source,effect)).unwrap();let mut bytes=Vec::new();let mut reached=false;
  for _ in 0..cut {if cursor.ready(){reached=true;break}let b=run(&mut bank,0,|effect|{let (p,b)=cursor.step(effect)?;Ok((b,p))});assert!(b.is_none());let b=run(&mut bank,1,|effect|{let (p,b)=cursor.step(effect)?;Ok((b,p))});if let Some(b)=b{bytes.push(b)}turns+=1;}
  if !reached{cursor.cancel()}
  while !cursor.ready(){let denied=run(&mut bank,0,|effect|{let (p,b)=cursor.step(effect)?;assert_eq!(p,RetainedCloneProgress::default());Ok((b,p))});assert!(denied.is_none());let b=run(&mut bank,1,|effect|{let(p,b)=cursor.step(effect)?;Ok((b,p))});assert!(b.is_none());}
  let denied=run(&mut bank,0,|effect|cursor.take(effect));assert!(denied.is_none());let list=run(&mut bank,1,|effect|cursor.take(effect)).unwrap();
  assert_eq!(list.get(0).unwrap() as *const u8,identity);assert_eq!(list.iter().copied().collect::<Vec<_>>(),expected);assert_eq!(bytes,expected[..bytes.len()]);
  if reached{assert_eq!(bytes,expected);println!("completed and cancelled at {cut} transition cuts; {turns} paid traversal turns; source allocation identity and bytes restored");return}
 }
 panic!("completion not reached")
}
