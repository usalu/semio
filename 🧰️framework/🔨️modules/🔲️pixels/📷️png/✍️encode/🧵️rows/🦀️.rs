//! 🧵️ Streaming RGBA8 PNG encoding: rows arrive in bands, every 4096 filtered bytes leave as one compressed IDAT chunk (Sub filter, fixed Huffman), so no encoded or filtered image is ever held whole.
use crate::{PixelEditError,deflate::{ZlibEncodeCursor,ZLIB_ENCODE_BLOCK}};

/// 📤️ Incremental PNG writer of one `width` x `height` RGBA8 image; the caller drains the bytes it appends.
pub struct PngRowEncoder{width:u32,height:u32,row:u32,column:usize,started:bool,zlib:ZlibEncodeCursor}
impl PngRowEncoder{
    /// 📏️ Most bytes one [`PngRowEncoder::encode`] call appends.
    pub const MAXIMUM_APPEND_BYTES:usize=ZLIB_ENCODE_BLOCK*9/8+128;
    pub fn new(width:u32,height:u32)->Result<Self,PixelEditError>{
        if width==0||height==0||width>crate::MAXIMUM_ROW_ENCODE_SIDE||height>crate::MAXIMUM_ROW_ENCODE_SIDE{return Err(PixelEditError::Invalid("Image extent exceeds the pixel budget"));}
        Ok(Self{width,height,row:0,column:0,started:false,zlib:ZlibEncodeCursor::new()})
    }
    pub fn done(&self)->bool{self.row==self.height}
    /// 🔢️ Filtered bytes encoded and filtered bytes of the whole image.
    pub fn progress(&self)->(u64,u64){let stride=u64::from(self.width)*4+1;(u64::from(self.row)*stride+self.column as u64,u64::from(self.height)*stride)}
    /// 🧱️ Appends the header and at most one IDAT chunk (plus IEND after the last row) from `band`, the packed rows starting at `first_row`, and returns the filtered bytes consumed; zero means the next row lies outside the band. `output` must have [`PngRowEncoder::MAXIMUM_APPEND_BYTES`] of spare capacity and is never reallocated.
    pub fn encode(&mut self,band:&[u8],first_row:u32,output:&mut Vec<u8>)->Result<usize,PixelEditError>{
        if output.capacity()-output.len()<Self::MAXIMUM_APPEND_BYTES{return Err(PixelEditError::Invalid("PNG output page is not drained"));}
        let stride=self.width as usize*4;let rows=band.len()/stride;
        let mut block=[0_u8;ZLIB_ENCODE_BLOCK];let mut filled=0;
        while filled<ZLIB_ENCODE_BLOCK&&self.row<self.height&&self.row>=first_row&&((self.row-first_row) as usize)<rows{
            let source=&band[(self.row-first_row) as usize*stride..][..stride];
            if self.column==0{block[filled]=1;filled+=1;self.column=1;}
            let at=self.column-1;let count=(stride-at).min(ZLIB_ENCODE_BLOCK-filled);
            for(index,target) in (at..).zip(&mut block[filled..filled+count]){*target=source[index].wrapping_sub(if index<4{0}else{source[index-4]});}
            filled+=count;self.column+=count;
            if self.column==stride+1{self.column=0;self.row+=1;}
        }
        if filled==0{return Ok(0);}
        if !self.started{
            output.extend_from_slice(&[137,80,78,71,13,10,26,10]);
            let at=chunk_start(output,b"IHDR");output.extend_from_slice(&self.width.to_be_bytes());output.extend_from_slice(&self.height.to_be_bytes());output.extend_from_slice(&[8,6,0,0,0]);chunk_end(output,at);
            self.started=true;
        }
        let at=chunk_start(output,b"IDAT");let done=self.done();self.zlib.push_compact(&block[..filled],done,output);chunk_end(output,at);
        if self.done(){let at=chunk_start(output,b"IEND");chunk_end(output,at);}
        Ok(filled)
    }
}
fn chunk_start(output:&mut Vec<u8>,kind:&[u8;4])->usize{let at=output.len();output.extend_from_slice(&[0;4]);output.extend_from_slice(kind);at}
fn chunk_end(output:&mut Vec<u8>,at:usize){
    let length=(output.len()-at-8) as u32;output[at..at+4].copy_from_slice(&length.to_be_bytes());
    let checksum=crate::crc32(&output[at+4..]);output.extend_from_slice(&checksum.to_be_bytes());
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
