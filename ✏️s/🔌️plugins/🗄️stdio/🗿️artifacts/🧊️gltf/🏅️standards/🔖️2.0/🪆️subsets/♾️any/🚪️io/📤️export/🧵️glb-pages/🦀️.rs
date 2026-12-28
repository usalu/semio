//! 🧵️ Bounded GLB framing over immutable original JSON and BIN slices.
use super::{CHUNK_TYPE_BIN, CHUNK_TYPE_JSON, GLB_MAGIC, GLB_VERSION};

/// 🚫️ Refusal before exposing another output byte.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GlbPageError {
    TooLarge,
    SourceChanged,
    JsonLength,
}

fn layout(json:usize,bin:Option<usize>)->Result<(usize,usize,usize),GlbPageError>{
    let aligned=|n:usize|n.checked_add(3).map(|v|v&!3).ok_or(GlbPageError::TooLarge);
    let json_padded=aligned(json)?;
    let bin_padded=aligned(bin.unwrap_or(0))?;
    let mut total=20usize.checked_add(json_padded).ok_or(GlbPageError::TooLarge)?;
    if bin.is_some() {
        total=total.checked_add(8).and_then(|v|v.checked_add(bin_padded)).ok_or(GlbPageError::TooLarge)?;
    }
    u32::try_from(total).map_err(|_|GlbPageError::TooLarge)?;
    Ok((json_padded,bin_padded,total))
}

/// 📊️ Bytes accepted from JSON, emitted to the page, and charged as work.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GlbStreamStep {
    pub json_consumed:usize,
    pub written:usize,
    pub work:usize,
}

/// 🫗️ Frames a measured JSON stream without retaining a whole JSON owner.
///
/// The caller must bind both passes to the same immutable snapshot, preserve the original BIN
/// allocation, and retain every unconsumed JSON page. A completed length alone is not source proof.
pub struct GlbStream {
    json_len:usize,
    json_padded:usize,
    bin_address:Option<usize>,
    bin_len:usize,
    bin_padded:usize,
    total:usize,
    position:usize,
    json_confirmed:bool,
}
impl GlbStream {
    /// 📏️ Admits exact measured JSON and BIN extents before emitting any header.
    pub fn new(json_len:usize,bin:Option<&[u8]>)->Result<Self,GlbPageError>{
        let (json_padded,bin_padded,total)=layout(json_len,bin.map(<[u8]>::len))?;
        Ok(Self {
            json_len, json_padded, bin_address:bin.map(|bytes|bytes.as_ptr() as usize),
            bin_len:bin.map_or(0,<[u8]>::len), bin_padded, total, position:0, json_confirmed:false,
        })
    }
    pub fn total(&self)->usize{self.total}
    pub fn position(&self)->usize{self.position}
    pub fn finished(&self)->bool{self.position==self.total&&self.json_confirmed}
    /// ⏱️ Moves at most one caller budget; EOF must confirm the complete measured JSON extent.
    pub fn advance(&mut self,json:&[u8],json_eof:bool,bin:Option<&[u8]>,output:&mut[u8],budget:usize)->Result<GlbStreamStep,GlbPageError>{
        if bin.map(|bytes|bytes.as_ptr() as usize)!=self.bin_address || bin.map_or(0,<[u8]>::len)!=self.bin_len {
            return Err(GlbPageError::SourceChanged);
        }
        let already=self.position.saturating_sub(20).min(self.json_len);
        let remaining=self.json_len-already;
        if json.len()>remaining || json_eof&&json.len()!=remaining {return Err(GlbPageError::JsonLength)}
        if budget==0 {return Ok(GlbStreamStep{json_consumed:0,written:0,work:0})}
        let json_end=20+self.json_len;
        if self.position>=json_end&&!self.json_confirmed {
            if !json_eof {return Ok(GlbStreamStep{json_consumed:0,written:0,work:0})}
            self.json_confirmed=true;
            return Ok(GlbStreamStep{json_consumed:0,written:0,work:1});
        }
        let limit=output.len().min(budget).min(self.total-self.position);
        let mut header=[0u8;20];
        header[..4].copy_from_slice(GLB_MAGIC);
        header[4..8].copy_from_slice(&GLB_VERSION.to_le_bytes());
        header[8..12].copy_from_slice(&(self.total as u32).to_le_bytes());
        header[12..16].copy_from_slice(&(self.json_padded as u32).to_le_bytes());
        header[16..].copy_from_slice(CHUNK_TYPE_JSON);
        let mut bin_header=[0u8;8];
        bin_header[..4].copy_from_slice(&(self.bin_padded as u32).to_le_bytes());
        bin_header[4..].copy_from_slice(CHUNK_TYPE_BIN);
        let bin_header_start=20+self.json_padded;
        let bin_start=if bin.is_some(){bin_header_start+8}else{bin_header_start};
        let (mut written,mut json_consumed)=(0,0);
        while written<limit {
            let at=self.position+written;
            if at>=json_end&&!self.json_confirmed {break}
            if at>=20&&at<json_end {
                let available=json.len()-json_consumed;
                if available==0 {break}
                let count=(json_end-at).min(available).min(limit-written);
                output[written..written+count].copy_from_slice(&json[json_consumed..json_consumed+count]);
                json_consumed+=count;
                written+=count;
                continue;
            }
            let (end,source,fill)=if at<20 {(20,Some((&header[..],0)),0)}
                else if at<bin_header_start {(bin_header_start,None,b' ')}
                else if at<bin_start {(bin_start,Some((&bin_header[..],bin_header_start)),0)}
                else if at<bin_start+self.bin_len {(bin_start+self.bin_len,Some((bin.expect("original BIN"),bin_start)),0)}
                else {(self.total,None,0)};
            let count=(end-at).min(limit-written);
            let target=&mut output[written..written+count];
            if let Some((bytes,start))=source {target.copy_from_slice(&bytes[at-start..at-start+count]);} else {target.fill(fill);}
            written+=count;
        }
        self.position+=written;
        Ok(GlbStreamStep{json_consumed,written,work:written})
    }
}

/// 📦️ Frames a contiguous original JSON slice through the same stream cursor.
///
/// The caller must keep both original allocations alive and immutable until the cursor is finished
/// or abandoned. Address and length checks detect changed slices but cannot establish that custody.
pub struct GlbPages {
    json_address:usize,
    json_len:usize,
    stream:GlbStream,
}
impl GlbPages {
    /// 📏️ Checks the source lengths and GLB container limit.
    pub fn new(json:&[u8],bin:Option<&[u8]>)->Result<Self,GlbPageError>{
        Ok(Self{json_address:json.as_ptr() as usize,json_len:json.len(),stream:GlbStream::new(json.len(),bin)?})
    }
    pub fn total(&self)->usize{self.stream.total()}
    pub fn position(&self)->usize{self.stream.position()}
    pub fn finished(&self)->bool{self.stream.finished()}
    /// ⏱️ Writes a bounded page; the caller must fund each invocation, including an EOF transition.
    pub fn advance(&mut self,json:&[u8],bin:Option<&[u8]>,output:&mut[u8],budget:usize)->Result<usize,GlbPageError>{
        if json.as_ptr() as usize!=self.json_address || json.len()!=self.json_len {return Err(GlbPageError::SourceChanged)}
        let consumed=self.stream.position().saturating_sub(20).min(self.json_len);
        Ok(self.stream.advance(&json[consumed..],true,bin,output,budget)?.written)
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
