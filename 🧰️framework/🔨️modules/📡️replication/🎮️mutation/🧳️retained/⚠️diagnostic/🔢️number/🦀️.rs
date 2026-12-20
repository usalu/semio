//! 🔢️ Bounded, allocation-free decimal rendering for diagnostic numbers.
use std::fmt::{self,Write};

/// 📏️ The longest finite f64 decimal display fits this stack buffer.
pub const RETAINED_DIAGNOSTIC_NUMBER_BYTES:usize=328;

/// 🔢️ A completed standard-library decimal display held without heap allocation.
pub struct DiagnosticNumber{bytes:[u8;RETAINED_DIAGNOSTIC_NUMBER_BYTES],len:usize}
impl DiagnosticNumber{
 pub fn render(value:f64)->Result<Self,fmt::Error>{let mut result=Self{bytes:[0;RETAINED_DIAGNOSTIC_NUMBER_BYTES],len:0};write!(&mut result,"{value}")?;Ok(result)}
 pub fn as_str(&self)->&str{std::str::from_utf8(&self.bytes[..self.len]).expect("decimal formatting is UTF-8")}
}
impl Write for DiagnosticNumber{
 fn write_str(&mut self,text:&str)->fmt::Result{let end=self.len.checked_add(text.len()).ok_or(fmt::Error)?;let target=self.bytes.get_mut(self.len..end).ok_or(fmt::Error)?;target.copy_from_slice(text.as_bytes());self.len=end;Ok(())}
}
