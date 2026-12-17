//! 📜️ Bounded validation of a native binary envelope on borrowed byte storage.
use semio_framework_value::{ByteReadSource,ValueError,ValueRefusalKind};

/// 🪪️ A resumable envelope cursor advances only over caller-funded bytes.
pub struct OpcNativeEnvelope<'a>{source:&'a dyn ByteReadSource,expected:&'a [u8],position:usize}
impl<'a> OpcNativeEnvelope<'a>{
    pub fn new(source:&'a dyn ByteReadSource,expected:&'a [u8])->Self{Self{source,expected,position:0}}
    pub fn position(&self)->usize{self.position}
    pub fn is_complete(&self)->bool{self.position==self.expected.len()}
    pub fn advance(&mut self,maximum_bytes:usize)->Result<usize,ValueError>{
        let count=self.expected.len().saturating_sub(self.position).min(maximum_bytes);
        for _ in 0..count{
            if self.position>=self.source.byte_len()||self.source.byte_at(self.position)!=Some(self.expected[self.position]){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"OPC native envelope differs or is truncated"));}
            self.position+=1;
        }
        Ok(count)
    }
}
