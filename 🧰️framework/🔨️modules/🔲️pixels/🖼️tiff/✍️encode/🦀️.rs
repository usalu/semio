//! 🖼️ Banded baseline TIFF: little-endian, RGB with unassociated alpha, one uncompressed strip. Every offset follows from the extent, so the directory leads the file and rows leave in the order they arrive; a compressed strip would need its length before the first pixel.
//! <https://www.itu.int/itudoc/itu-t/com16/tiff-fx/docs/tiff6.pdf>
use crate::PixelCursor;

const HEADER_BYTES:u64=154;
const BITS_AT:u32=146;
const SHORT:u16=3;
const LONG:u16=4;

/// 📤️ Incremental TIFF writer of one `width` x `height` RGBA8 image.
pub struct TiffRowEncoder{cursor:PixelCursor}
impl TiffRowEncoder{
    /// 📏️ Exact file size.
    pub fn file_bytes(width:u32,height:u32)->u64{HEADER_BYTES+u64::from(width)*u64::from(height)*4}
    pub fn new(width:u32,height:u32)->Result<Self,&'static str>{Ok(Self{cursor:PixelCursor::new(width,height)?})}
    pub fn done(&self)->bool{self.cursor.done()}
    /// 🧱️ See [`crate::ImageRowEncoder::encode`].
    pub fn encode(&mut self,band:&[u8],first_row:u32,output:&mut Vec<u8>)->Result<usize,&'static str>{
        let(at,rgba)=self.cursor.take(band,first_row,output)?;
        if rgba.is_empty(){return Ok(0);}
        if at==0{self.header(output);}
        output.extend_from_slice(rgba);
        Ok(rgba.len())
    }
    fn header(&self,output:&mut Vec<u8>){
        let(width,height)=(self.cursor.width as u32,self.cursor.height as u32);
        output.extend_from_slice(&[b'I',b'I',42,0,8,0,0,0,11,0]);
        for(tag,kind,count,value)in[(256,LONG,1,width),(257,LONG,1,height),(258,SHORT,4,BITS_AT),(259,SHORT,1,1),(262,SHORT,1,2),(273,LONG,1,HEADER_BYTES as u32),(277,SHORT,1,4),(278,LONG,1,height),(279,LONG,1,width*height*4),(284,SHORT,1,1),(338,SHORT,1,2_u32)]{
            output.extend_from_slice(&u16::to_le_bytes(tag));output.extend_from_slice(&kind.to_le_bytes());output.extend_from_slice(&u32::to_le_bytes(count));output.extend_from_slice(&value.to_le_bytes());
        }
        output.extend_from_slice(&[0,0,0,0,8,0,8,0,8,0,8,0]);
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
