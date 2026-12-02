//! 📍 Constructs the actual typed cell address from pre-admitted output owners.
use super::cell_address::XlsxCellAddress;

/// 💾 Empty output owners supplied and paid for by the caller.
pub(super) struct CellAddressBuffers {pub part:String,pub namespace:String,pub local:String,pub revision:String,pub path:Vec<usize>}

/// 🚦 The required copy grant is explicit even for one-unit CPU turns.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum AddressOutputStatus {Progress,NeedCopyBytes(usize),Ready,Taken}

/// 🧭 Retains only paid buffers and the already validated fixed physical path.
pub(super) struct CellAddressOutput {buffers:CellAddressBuffers,path:[usize;3],part_len:usize,namespace_len:usize,phase:u8}

impl CellAddressOutput {
    /// 🌱 Takes pre-admitted buffers or returns all of them intact on refusal.
    pub fn new(buffers:CellAddressBuffers,path:[usize;3],part_len:usize,namespace_len:usize)->Result<Self,(CellAddressBuffers,&'static str)> {
        if !buffers.part.is_empty() || !buffers.namespace.is_empty() || !buffers.local.is_empty() || !buffers.revision.is_empty() || !buffers.path.is_empty() || buffers.part.capacity()<part_len || buffers.namespace.capacity()<namespace_len || buffers.local.capacity()<1 || buffers.revision.capacity()<16 || buffers.path.capacity()<3 {return Err((buffers,"cell address buffers are not admitted"));}
        Ok(Self{buffers,path,part_len,namespace_len,phase:0})
    }
    /// ⏭ Copies at most one Unicode scalar, path slot or phase transition per CPU unit.
    pub fn advance(&mut self,part:&str,namespace:&str,revision:&str,fuel:usize,copy_bytes:usize)->Result<(usize,usize,AddressOutputStatus),&'static str> {
        use AddressOutputStatus as S;
        if self.phase==6 {return Ok((0,0,S::Ready));}if self.phase==7 {return Ok((0,0,S::Taken));}
        if fuel==0 {return Ok((0,0,S::Progress));}
        if part.len()!=self.part_len || namespace.len()!=self.namespace_len || revision.len()!=16 {return Err("cell address source changed");}
        let source=match self.phase {0=>Some((part,&mut self.buffers.part)),1=>Some((namespace,&mut self.buffers.namespace)),2=>Some((revision,&mut self.buffers.revision)),_=>None};
        if let Some((source,output))=source {
            if output.len()<source.len() {
                let ch=source.get(output.len()..).and_then(|tail|tail.chars().next()).ok_or("cell address source changed")?;
                if self.phase==2 && !(ch.is_ascii_digit() || ('a'..='f').contains(&ch)) {return Err("cell revision is invalid");}
                let bytes=ch.len_utf8();if copy_bytes<bytes{return Ok((0,0,S::NeedCopyBytes(bytes)));}output.push(ch);return Ok((1,bytes,S::Progress));
            }
            self.phase+=1;return Ok((1,0,S::Progress));
        }
        if self.phase==3 {if copy_bytes<1{return Ok((0,0,S::NeedCopyBytes(1)));}self.buffers.local.push('c');self.phase=4;return Ok((1,1,S::Progress));}
        if self.phase==4 {
            if self.buffers.path.len()<3 {let bytes=std::mem::size_of::<usize>();if copy_bytes<bytes{return Ok((0,0,S::NeedCopyBytes(bytes)));}self.buffers.path.push(self.path[self.buffers.path.len()]);return Ok((1,bytes,S::Progress));}
            self.phase=5;return Ok((1,0,S::Progress));
        }
        if self.phase==5 {self.phase=6;return Ok((1,0,S::Ready));}
        Err("invalid cell address output phase")
    }
    /// 📤 Transfers the genuine address without allocating after all fields complete.
    pub fn take_ready(&mut self)->Option<XlsxCellAddress> {
        if self.phase!=6{return None;}self.phase=7;
        Some(XlsxCellAddress{part_path:std::mem::take(&mut self.buffers.part),node_path:std::mem::take(&mut self.buffers.path),namespace_uri:std::mem::take(&mut self.buffers.namespace),local_name:std::mem::take(&mut self.buffers.local),revision:std::mem::take(&mut self.buffers.revision)})
    }
    /// ♻️ Returns all untransferred owners for caller-funded retirement.
    pub fn into_parts(self)->CellAddressBuffers {self.buffers}
}
