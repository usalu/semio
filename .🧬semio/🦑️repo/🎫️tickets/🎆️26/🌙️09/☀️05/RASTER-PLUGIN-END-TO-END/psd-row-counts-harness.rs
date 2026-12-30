//! 🧪️ Uses the live codec's own schema and typed errors to exercise the isolated row-count cursor.
#![allow(dead_code)]
extern crate self as semio_s_artifact_stdio_psd;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs"] mod schema;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/⚠️errors/🦀️.rs"] mod errors;
pub use errors::PsdError;
pub use schema::PsdVersion;
#[path = "psd-row-counts-draft.rs"] mod draft;
use draft::PsdRowCounts;

fn label(error: &PsdError) -> &'static str { match error { PsdError::Truncated("the row lengths") => "truncated-table", PsdError::Malformed("the row lengths") => "malformed-table", PsdError::Malformed("a PackBits row") => "short-row", PsdError::Truncated("channel data") => "truncated-data", _ => "unexpected" } }
fn main() {
 let args:Vec<_>=std::env::args().skip(1).collect(); let number=|i:usize|args[i].parse::<usize>().unwrap();
 let version=if number(0)==1{PsdVersion::Psd}else{PsdVersion::Psb};let rows=number(1);let row_bytes=number(2);let available=number(3);let budget=number(4);
 let hex=args[5].as_bytes();assert_eq!(hex.len()%2,0);let table:Vec<u8>=hex.chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect();
 let mut cursor=match PsdRowCounts::new(version,&table,rows,row_bytes,available){Ok(cursor)=>cursor,Err(error)=>{println!("{},-,0",label(&error));return}};
 let zero=cursor.step(0);assert_eq!(zero.progress.work,0);assert!(zero.result.is_ok());if rows>0{assert!(cursor.total().is_none())}
 let mut max_work=0;let mut previous=0;
 loop {
  let turn=cursor.step(budget.max(1));assert!(turn.progress.work<=budget.max(1));assert!(turn.progress.validated_rows>=previous);previous=turn.progress.validated_rows;max_work=max_work.max(turn.progress.work);
  if let Err(error)=turn.result {assert!(cursor.total().is_none());let later=cursor.step(4096);assert_eq!(later.progress.work,0);assert_eq!(later.result.unwrap_err(),error);println!("{},-,{}",label(&error),max_work);break}
  if turn.progress.done{assert_eq!(turn.progress.validated_rows,rows);let total=cursor.total().unwrap();assert_eq!(cursor.step(0).progress.work,0);println!("ok,{},{}",total,max_work);break}
  assert!(turn.progress.work>0);
 }
}
