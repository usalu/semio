//! 🧪️ Schema-vector tests of the production Check In ownership seam.
#[path = "../../../../../../../🌎️hub/🏗️bootstrap/📌️check-in/📥️ordinary/🦀️.rs"] mod ordinary;
use std::{future::Future,pin::pin,sync::Arc,task::{Context,Poll,Wake,Waker}};
struct Noop;impl Wake for Noop {fn wake(self:Arc<Self>) {}}
fn block<F:Future>(f:F)->F::Output{let w=Waker::from(Arc::new(Noop));let mut cx=Context::from_waker(&w);let mut f=pin!(f);loop{if let Poll::Ready(v)=f.as_mut().poll(&mut cx){return v}}}
fn run(groups:Vec<Vec<u8>>, cancel:Option<usize>)->Result<Vec<u8>,()> {
 let count=groups.iter().map(Vec::len).sum();let mut seen=0;
 block(ordinary::encode_flattened(groups,count,|out,n|out.push(n as u8),|value,out|out.push(*value),||{if cancel==Some(seen){return Err(())} seen+=1;Ok(())},||async{}))
}
#[test] fn vector_0() { assert_eq!(run(vec![],None),Ok(vec![0])); }
#[test] fn vector_1() { assert_eq!(run(vec![vec![1,2],vec![],vec![255]],None),Ok(vec![3,1,2,255])); }
#[test] fn vector_2() { assert_eq!(run(vec![vec![1,2],vec![3]],Some(2)),Err(())); }
