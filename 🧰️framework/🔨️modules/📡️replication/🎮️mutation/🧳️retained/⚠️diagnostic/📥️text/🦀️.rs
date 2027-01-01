//! 📥️ Incremental, allocation-free diagnostic text copying.
use std::{mem::size_of,task::Poll};
use semio_framework_value::{RetirementDemand,ValueError};
use semio_framework_value_paged_text::paged_text::{TextReadCursor,TextReadView};

/// 🪟️ Retains only source identity, a cursor and an incomplete UTF-8 scalar.
#[derive(Default)]
pub(super) struct DiagnosticTextReader{identity:Option<semio_framework_value_paged_text::paged_text::TextReadIdentity>,offset:usize,cursor:TextReadCursor,tail:[u8;4],tail_len:usize}
impl DiagnosticTextReader{
 /// 🔄️ Starts a new independent text segment.
 pub(super) fn reset(&mut self){*self=Self::default()}
 /// 🪪️ Rebinds a moved inline source after its semantic identity was checked by its owner.
 pub(super) fn rebind_contiguous(&mut self,view:TextReadView<'_>)->Result<(),ValueError>{let next=view.identity();if next.0!=0{return Err(ValueError::invariant("diagnostic inline source is not contiguous"))}if let Some(previous)=self.identity{if previous.0!=0||previous.2!=next.2{return Err(ValueError::invariant("diagnostic inline source extent changed"))}self.identity=Some(next)}Ok(())}
 fn count(&self,view:TextReadView<'_>,body:usize,max_work:u64)->Result<usize,ValueError>{
  if self.identity.is_some_and(|id|id!=view.identity()){return Err(ValueError::invariant("diagnostic text source changed"))}
  let remaining=view.len().checked_sub(self.offset).ok_or_else(||ValueError::invariant("diagnostic text extent changed"))?;
  Ok(remaining.min(body).min(512).min(usize::try_from(max_work.saturating_sub(1)/8).unwrap_or(usize::MAX)))
 }
 /// 📐️ Quotes bounded input, output and fixed cursor state without allocation.
 pub(super) fn quote(&self,view:TextReadView<'_>,body:usize,max_work:u64)->Result<(RetirementDemand,u64),ValueError>{
  let count=self.count(view,body,max_work)?;
  if max_work==0||count==0&&self.offset<view.len(){return Ok((RetirementDemand::default(),0))}
  Ok((RetirementDemand{copy_bytes:size_of::<Self>()+2*count+4,depth:1,..Default::default()},1+8*count as u64))
 }
 /// 📋️ Copies at most one source window into already reserved destination capacity.
 pub(super) fn append(&mut self,view:TextReadView<'_>,body:usize,max_work:u64,out:&mut String)->Result<(u64,bool),ValueError>{
  let count=self.count(view,body,max_work)?;
  if max_work==0||count==0&&self.offset<view.len(){return Ok((0,false))}
  if self.offset==view.len(){if self.tail_len!=0{return Err(ValueError::invariant("diagnostic text ends within a UTF-8 scalar"))}self.identity=Some(view.identity());return Ok((1,true))}
  let mut input=[0u8;512];
  let n=match self.cursor.copy_step(view,self.offset,&mut input[..count])?{Poll::Pending=>{self.identity=Some(view.identity());return Ok((1,false))},Poll::Ready(n)=>n};
  let mut output=[0u8;516];let mut used=0;let mut tail=self.tail;let mut tail_len=self.tail_len;
  for byte in &input[..n]{
   if tail_len==0&&*byte<128{output[used]=*byte;used+=1;continue}
   if tail_len==4{return Err(ValueError::invariant("diagnostic text has invalid UTF-8"))}
   tail[tail_len]=*byte;tail_len+=1;
   match std::str::from_utf8(&tail[..tail_len]){Ok(_)=>{output[used..used+tail_len].copy_from_slice(&tail[..tail_len]);used+=tail_len;tail_len=0},Err(error) if error.error_len().is_none()=>{},Err(_)=>return Err(ValueError::invariant("diagnostic text has invalid UTF-8"))}
  }
  if self.offset+n==view.len()&&tail_len!=0{return Err(ValueError::invariant("diagnostic text ends within a UTF-8 scalar"))}
  if out.capacity().saturating_sub(out.len())<used{return Err(ValueError::invariant("diagnostic text output capacity missing"))}
  let text=std::str::from_utf8(&output[..used]).map_err(|_|ValueError::invariant("diagnostic text output invalid"))?;out.push_str(text);
  self.offset+=n;self.identity=Some(view.identity());self.tail=tail;self.tail_len=tail_len;
  Ok((1+8*n as u64,self.offset==view.len()))
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn split_scalars_match_the_standard_string(){
  for source in ["","ascii","é🧱雪","x🧱y"]{for body in [1,2,3,512]{let mut reader=DiagnosticTextReader::default();let mut output=String::with_capacity(source.len());let view=TextReadView::from_str(source);let mut turns=0;loop{let(_,quote)=reader.quote(view,body,4096).unwrap();let(work,done)=reader.append(view,body,4096,&mut output).unwrap();assert!(work<=quote);turns+=1;assert!(turns<=source.len()+2);if done{break}}assert_eq!(output,source);}}
 }
 #[test]
 fn suspended_reader_refuses_a_different_source(){let a=String::from("é");let b=String::from("é");let mut reader=DiagnosticTextReader::default();let mut output=String::with_capacity(2);let(_,done)=reader.append(TextReadView::from_str(&a),1,4096,&mut output).unwrap();assert!(!done);assert!(reader.quote(TextReadView::from_str(&b),1,4096).is_err());}
}
