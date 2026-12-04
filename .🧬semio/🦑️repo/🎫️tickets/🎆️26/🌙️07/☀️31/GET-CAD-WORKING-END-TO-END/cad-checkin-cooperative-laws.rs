//! 🧪️ Schema-vector tests of Check In cooperative encoding.
#[path = "../../../../../../../🌎️hub/🏗️bootstrap/📌️check-in/📥️ordinary/🦀️.rs"] mod ordinary;
use std::{cell::Cell,future::{Future,poll_fn},pin::pin,sync::Arc,task::{Context,Poll,Wake,Waker}};
struct Noop;impl Wake for Noop {fn wake(self:Arc<Self>) {}}
fn block<F:Future>(f:F)->(F::Output,usize){let w=Waker::from(Arc::new(Noop));let mut cx=Context::from_waker(&w);let mut f=pin!(f);let mut pending=0;loop{match f.as_mut().poll(&mut cx){Poll::Ready(v)=>return(v,pending),Poll::Pending=>pending+=1}}}
fn check_case(rows:usize,cancel_at:Option<usize>,expected_yields:usize,cancelled:bool){
 let yields=Cell::new(0);let stop=Cell::new(false);
 let result=ordinary::encode_flattened(vec![vec![42u8;rows]],rows,|out,n|out.extend_from_slice(&(n as u64).to_le_bytes()),|value,out|out.push(*value),||if stop.get(){Err(())}else{Ok(())},||{let stop=&stop;let yields=&yields;let mut once=false;poll_fn(move |cx|{if !once{once=true;yields.set(yields.get()+1);if cancel_at==Some(yields.get()){stop.set(true)}cx.waker().wake_by_ref();Poll::Pending}else{Poll::Ready(())}})});
 let (bytes,pending)=block(result);assert_eq!(yields.get(),expected_yields);assert_eq!(pending,expected_yields);assert_eq!(bytes.is_err(),cancelled);if let Ok(bytes)=bytes{assert_eq!(bytes.len(),8+rows);assert_eq!(&bytes[8..],vec![42;rows]);}
}
#[test] fn vector_0(){check_case(0,None,0,false);}
#[test] fn vector_1(){check_case(63,None,0,false);}
#[test] fn vector_2(){check_case(64,None,1,false);}
#[test] fn vector_3(){check_case(65,None,1,false);}
#[test] fn vector_4(){check_case(128,None,2,false);}
#[test] fn vector_5(){check_case(128,Some(1),1,true);}
