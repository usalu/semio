//! 🧾️ Bounded canonical JSON for the framework archive root plan.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError,ValueRefusalKind};
use std::fmt::{self,Write};
/// 📄️ One bounded request, held without heap allocation until its funded transfer.
#[derive(semio_framework_value::RetireOwned)]
pub struct PlanBytes{bytes:[u8;256],len:usize}
impl Write for PlanBytes{fn write_str(&mut self,s:&str)->fmt::Result{let end=self.len.checked_add(s.len()).ok_or(fmt::Error)?;if end>self.bytes.len(){return Err(fmt::Error)}self.bytes[self.len..end].copy_from_slice(s.as_bytes());self.len=end;Ok(())}}
impl PlanBytes{
    fn empty()->Self{Self{bytes:[0;256],len:0}}
    pub fn as_bytes(&self)->&[u8]{&self.bytes[..self.len]}
    /// 🔌️ Names the framework extension without allocating a temporary String.
    pub fn extension()->Self{let mut out=Self::empty();out.write_str("semio.framework").expect("fixed extension fits");out}
    /// 🗺️ Names the document archive blob-plan capability without allocation.
    pub fn capability()->Self{let mut out=Self::empty();out.write_str("document-archive.blob-plan").expect("fixed capability fits");out}
    pub fn snapshot_capability()->Self{let mut out=Self::empty();out.write_str("snapshot-raster.blob-plan").expect("fixed capability fits");out}
    /// 📦️ Encodes one typed root in first-seen order.
    pub fn root(operation:u64,ordinal:u64,digest:[u8;32],size:u64,pages:u32)->Result<Self,ValueError>{
        if operation==0||operation>9007199254740991||ordinal>=1024||size>268435456||u64::from(pages)!=((size+65479)/65480).max(1){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"invalid archive plan root"))}
        let mut out=Self::empty();write!(&mut out,"{{\"kind\":\"root\",\"operation\":{operation},\"ordinal\":{ordinal},\"root\":\"").map_err(|_|ValueError::invariant("archive plan overflow"))?;
        const HEX:&[u8;16]=b"0123456789abcdef";for byte in digest{let pair=[HEX[(byte>>4)as usize],HEX[(byte&15)as usize]];out.write_str(std::str::from_utf8(&pair).map_err(|_|ValueError::invariant("archive digest encoding"))?).map_err(|_|ValueError::invariant("archive plan overflow"))?}
        write!(&mut out,"\",\"size\":{size},\"pages\":{pages}}}").map_err(|_|ValueError::invariant("archive plan overflow"))?;Ok(out)
    }
    /// ✅️ Declares the exact number of roots once typed enumeration is complete.
    pub fn complete(operation:u64,roots:u64)->Result<Self,ValueError>{if operation==0||operation>9007199254740991||roots>1024{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"invalid archive plan completion"))}let mut out=Self::empty();write!(&mut out,"{{\"kind\":\"complete\",\"operation\":{operation},\"roots\":{roots}}}").map_err(|_|ValueError::invariant("archive plan overflow"))?;Ok(out)}
    /// ⛽️ Pays the fixed upper bound before building one root plan packet.
    pub fn close(operation:u64)->Result<Self,ValueError>{if operation==0||operation>9007199254740991{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"invalid snapshot plan close"))}let mut out=Self::empty();write!(&mut out,"{{\"kind\":\"close\",\"operation\":{operation}}}").map_err(|_|ValueError::invariant("snapshot plan overflow"))?;Ok(out)}
    pub fn close_funded(operation:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{let bytes=std::mem::size_of::<Self>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||!effect.performed(256)?{return Ok(None)}Ok(Some((Self::close(operation)?,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))}
    pub fn root_funded(operation:u64,ordinal:u64,digest:[u8;32],size:u64,pages:u32,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{let bytes=std::mem::size_of::<Self>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||!effect.performed(256)?{return Ok(None)}Ok(Some((Self::root(operation,ordinal,digest,size,pages)?,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))}
    /// ⛽️ Pays the fixed upper bound before building the plan completion packet.
    pub fn complete_funded(operation:u64,roots:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{let bytes=std::mem::size_of::<Self>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes||!effect.performed(256)?{return Ok(None)}Ok(Some((Self::complete(operation,roots)?,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))}
    /// 🎟️ Copies into one exact caller-owned String only when its allocation is funded.
    pub fn to_owned_funded(&self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(String,RetainedCloneProgress)>,ValueError>{let grant=effect.grant();if effect.actual().is_some()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<self.len||grant.maximum_capacity_bytes<self.len||!effect.performed(self.len as u64)?{return Ok(None)}*effect.actual()=Some(0);let text=String::from_utf8(self.as_bytes().to_vec()).map_err(|_|ValueError::invariant("archive plan is not UTF-8"))?;*effect.actual()=Some(text.capacity());Ok(Some((text,RetainedCloneProgress{copied_items:1,copied_bytes:self.len,retained_capacity_bytes:self.len,..Default::default()})))}
}
