//! 🔡️ Bounded canonical Part 21 string escaping.
use semio_framework_value::{RetireOwned,ValueError,ValueRefusalKind};
use std::fmt::{self,Write};
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Part 21 text source changed or cursor is invalid")}
/// 🧾️ One fixed-size canonical escape fragment.
pub struct Part21TextFragment{bytes:[u8;12],len:usize}
impl Part21TextFragment{
 fn new()->Self{Self{bytes:[0;12],len:0}}
 fn literal(text:&str)->Result<Self,ValueError>{let mut out=Self::new();out.write_str(text).map_err(|_|invalid())?;Ok(out)}
 /// 📖️ Borrows its exact ASCII bytes.
 pub fn bytes(&self)->&[u8]{&self.bytes[..self.len]}
}
impl Write for Part21TextFragment{
 fn write_str(&mut self,text:&str)->fmt::Result{let end=self.len.checked_add(text.len()).filter(|n|*n<=self.bytes.len()).ok_or(fmt::Error)?;self.bytes[self.len..end].copy_from_slice(text.as_bytes());self.len=end;Ok(())}
}
/// 🧭️ One physical string-escape step.
pub enum Part21TextStep{Pending,Fragment(Part21TextFragment),Complete}
#[derive(Clone,Copy,RetireOwned)] enum Phase{Text,Scan,Open,Digits,Close,Done}
/// 🧵️ Bounded cursor over one caller-retained immutable text source.
#[derive(Clone,Copy,RetireOwned)]
pub struct Part21EscapedTextCursor{source:usize,len:usize,phase:Phase,at:usize,scan:usize,end:usize,wide:bool}
impl Part21EscapedTextCursor{
 /// 🌱️ Binds the exact immutable string, which the caller must retain through every step.
 pub fn new(source:&str)->Self{Self{source:source.as_ptr() as usize,len:source.len(),phase:Phase::Text,at:0,scan:0,end:0,wide:false}}
 /// 👣️ Advances one Unicode scalar or bounded escape transition.
 pub fn step(&mut self,source:&str)->Result<Part21TextStep,ValueError>{
  if self.source!=source.as_ptr() as usize||self.len!=source.len(){return Err(invalid())}
  match self.phase{
   Phase::Text=>{
    let Some(c)=source.get(self.at..).ok_or_else(invalid)?.chars().next() else{self.phase=Phase::Done;return Ok(Part21TextStep::Complete)};
    if c=='\''{self.at+=1;return Ok(Part21TextStep::Fragment(Part21TextFragment::literal("''")?))}
    if c=='\\'{self.at+=1;return Ok(Part21TextStep::Fragment(Part21TextFragment::literal("\\X2\\005C\\X0\\")?))}
    if (' '..='~').contains(&c){self.at+=1;let mut part=Part21TextFragment::new();part.write_char(c).map_err(|_|invalid())?;return Ok(Part21TextStep::Fragment(part))}
    self.scan=self.at;self.wide=false;self.phase=Phase::Scan;Ok(Part21TextStep::Pending)
   },
   Phase::Scan=>{
    let next=source.get(self.scan..).ok_or_else(invalid)?.chars().next();
    if next.is_none_or(|c|c=='\''||c=='\\'||(' '..='~').contains(&c)){self.end=self.scan;self.phase=Phase::Open;return Ok(Part21TextStep::Pending)}
    let c=next.ok_or_else(invalid)?;self.wide|=(c as u32)>0xFFFF;self.scan+=c.len_utf8();Ok(Part21TextStep::Pending)
   },
   Phase::Open=>{self.phase=Phase::Digits;Ok(Part21TextStep::Fragment(Part21TextFragment::literal(if self.wide{"\\X4\\"}else{"\\X2\\"})?))},
   Phase::Digits=>{
    if self.at==self.end{self.phase=Phase::Close;return Ok(Part21TextStep::Pending)}
    if self.at>self.end{return Err(invalid())}let c=source.get(self.at..self.end).ok_or_else(invalid)?.chars().next().ok_or_else(invalid)?;let mut part=Part21TextFragment::new();
    (if self.wide{write!(&mut part,"{:08X}",c as u32)}else{write!(&mut part,"{:04X}",c as u32)}).map_err(|_|invalid())?;self.at+=c.len_utf8();Ok(Part21TextStep::Fragment(part))
   },
   Phase::Close=>{self.phase=Phase::Text;Ok(Part21TextStep::Fragment(Part21TextFragment::literal("\\X0\\")?))},
   Phase::Done=>Ok(Part21TextStep::Complete)
  }
 }
}

#[cfg(test)]
#[path = "retained-text-tests.rs"]
mod tests;
