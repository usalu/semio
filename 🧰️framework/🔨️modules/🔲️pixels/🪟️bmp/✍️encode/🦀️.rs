//! 🪟️ Banded 32-bit BMP with alpha: a BITMAPV4HEADER with channel masks and top-down rows, so the file size is known from the extent alone and rows leave in the order they arrive.
//! <https://learn.microsoft.com/windows/win32/api/wingdi/ns-wingdi-bitmapv4header>
use crate::PixelCursor;

const HEADER_BYTES:u64=122;

/// 📤️ Incremental BMP writer of one `width` x `height` RGBA8 image.
pub struct BmpRowEncoder{cursor:PixelCursor}
impl BmpRowEncoder{
    /// 📏️ Exact file size.
    pub fn file_bytes(width:u32,height:u32)->u64{HEADER_BYTES+u64::from(width)*u64::from(height)*4}
    pub fn new(width:u32,height:u32)->Result<Self,&'static str>{Ok(Self{cursor:PixelCursor::new(width,height)?})}
    pub fn done(&self)->bool{self.cursor.done()}
    /// 🧱️ See [`crate::ImageRowEncoder::encode`].
    pub fn encode(&mut self,band:&[u8],first_row:u32,output:&mut Vec<u8>)->Result<usize,&'static str>{
        let(at,rgba)=self.cursor.take(band,first_row,output)?;
        if rgba.is_empty(){return Ok(0);}
        if at==0{self.header(output);}
        for pixel in rgba.chunks_exact(4){output.extend_from_slice(&[pixel[2],pixel[1],pixel[0],pixel[3]]);}
        Ok(rgba.len())
    }
    fn header(&self,output:&mut Vec<u8>){
        let(width,height)=(self.cursor.width as u32,self.cursor.height as u32);
        let file=Self::file_bytes(width,height) as u32;
        output.extend_from_slice(b"BM");
        for value in[file,0,HEADER_BYTES as u32,108,width,height.wrapping_neg()]{output.extend_from_slice(&value.to_le_bytes());}
        output.extend_from_slice(&[1,0,32,0]);
        for value in[3,file-HEADER_BYTES as u32,2835,2835,0,0,0x00ff_0000,0x0000_ff00,0x0000_00ff,0xff00_0000_u32,0x7352_4742]{output.extend_from_slice(&value.to_le_bytes());}
        output.extend_from_slice(&[0;48]);
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
