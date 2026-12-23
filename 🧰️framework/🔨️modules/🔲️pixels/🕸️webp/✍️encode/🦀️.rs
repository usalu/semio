//! 🕸️ Banded lossless WebP (VP8L) without transforms, colour cache or back references: green, red, blue and alpha are literals of one fixed 8-bit prefix code, so the pixels are stored exactly and the file size is known from the extent alone, as the RIFF header needs it up front.
//! <https://developers.google.com/speed/webp/docs/webp_lossless_bitstream_specification>
use crate::PixelCursor;

/// 🧾️ VP8L bytes besides the four per pixel: the signature and the 1255 header bits, rounded up.
const OVERHEAD_BYTES:u64=158;

/// 📤️ Incremental WebP writer of one `width` x `height` RGBA8 image.
pub struct WebpRowEncoder{cursor:PixelCursor,accumulator:u32,pending:u8}
impl WebpRowEncoder{
    /// 📏️ Exact file size.
    pub fn file_bytes(width:u32,height:u32)->u64{20+OVERHEAD_BYTES+u64::from(width)*u64::from(height)*4}
    pub fn new(width:u32,height:u32)->Result<Self,&'static str>{Ok(Self{cursor:PixelCursor::new(width,height)?,accumulator:0,pending:0})}
    pub fn done(&self)->bool{self.cursor.done()}
    /// 🧱️ See [`crate::ImageRowEncoder::encode`].
    pub fn encode(&mut self,band:&[u8],first_row:u32,output:&mut Vec<u8>)->Result<usize,&'static str>{
        let(at,rgba)=self.cursor.take(band,first_row,output)?;
        if rgba.is_empty(){return Ok(0);}
        if at==0{self.header(output);}
        for pixel in rgba.chunks_exact(4){for value in[pixel[1],pixel[0],pixel[2],pixel[3]]{self.bits(u32::from(value.reverse_bits()),8,output);}}
        if self.done()&&self.pending!=0{output.push(self.accumulator as u8);self.accumulator=0;self.pending=0;}
        Ok(rgba.len())
    }
    fn header(&mut self,output:&mut Vec<u8>){
        let(width,height)=(self.cursor.width as u32,self.cursor.height as u32);
        let payload=(Self::file_bytes(width,height)-20) as u32;
        output.extend_from_slice(b"RIFF");output.extend_from_slice(&(payload+12).to_le_bytes());
        output.extend_from_slice(b"WEBPVP8L");output.extend_from_slice(&payload.to_le_bytes());output.push(0x2f);
        self.bits(width-1,14,output);self.bits(height-1,14,output);self.bits(1,1,output);self.bits(0,3,output);
        self.bits(0,3,output);
        self.literal_code(24,output);
        for _ in 0..3{self.literal_code(0,output);}
        self.bits(1,4,output);
    }
    /// 🌳️ One normal prefix code giving 256 symbols the length 8 and `unused` further symbols none.
    fn literal_code(&mut self,unused:usize,output:&mut Vec<u8>){
        self.bits(0,1,output);self.bits(8,4,output);
        for index in 0..12{self.bits(u32::from(index==2||index==11),3,output);}
        self.bits(0,1,output);
        for symbol in 0..256+unused{self.bits(u32::from(symbol<256),1,output);}
    }
    fn bits(&mut self,value:u32,count:u8,output:&mut Vec<u8>){
        self.accumulator|=value<<self.pending;self.pending+=count;
        while self.pending>=8{output.push(self.accumulator as u8);self.accumulator>>=8;self.pending-=8;}
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
