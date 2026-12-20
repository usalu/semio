//! 🔤️ Incrementally validates original UTF-8 bytes under the enclosing turn budget.

/// 🔤️ Holds at most one incomplete Unicode scalar without retaining source storage.
#[derive(Default)]
pub struct Utf8Check{bytes:[u8;4],used:u8,need:u8,invalid:bool}
impl Utf8Check{
 /// ▶️ Checks one admitted byte and retains a partial scalar for the next turn.
 pub fn push(&mut self,byte:u8)->bool{
  if self.invalid{return false}
  if self.used==0{if byte<0x80{return true}self.need=match byte{0xc2..=0xdf=>2,0xe0..=0xef=>3,0xf0..=0xf4=>4,_=>{self.invalid=true;return false}};self.bytes[0]=byte;self.used=1;return true}
  if byte&0xc0!=0x80{self.invalid=true;return false}
  self.bytes[usize::from(self.used)]=byte;self.used+=1;
  if self.used==self.need{if std::str::from_utf8(&self.bytes[..usize::from(self.need)]).is_err(){self.invalid=true;return false}self.used=0;self.need=0}
  true
 }
 /// ✅️ Confirms that the complete original byte sequence ends on a scalar boundary.
 pub fn complete(&self)->bool{!self.invalid&&self.used==0}
}
