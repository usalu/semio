//! 🎞️ Banded GIF89a in one pass and constant memory: a fixed 6 x 7 x 6 colour cube (red, green, blue) with 4 x 4 ordered dithering, so no histogram of the image is needed; alpha below 128 becomes the transparent index. Each call is one LZW run that starts with a clear code, so its dictionary lives only for that call.
//! <https://www.w3.org/Graphics/GIF/spec-gif89a.txt>
use crate::{PixelCursor,PIXELS_PER_CALL};

const TRANSPARENT:u8=255;
const CLEAR:u32=256;
const END:u32=257;
const SLOTS:usize=4096;
const BAYER:[u32;16]=[0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5];
/// 🧺️ Code bytes of one run: at most 1026 codes of 12 bits.
const RUN_BYTES:usize=PIXELS_PER_CALL*12/8+16;

/// 🔢️ Bytes of one run before they are cut into sub-blocks.
struct Run{bytes:[u8;RUN_BYTES],length:usize}

/// 🎨️ Palette index of one pixel at `x`, `y`.
fn index(pixel:&[u8],x:usize,y:usize)->u8{
    if pixel[3]<128{return TRANSPARENT;}
    let threshold=(2*BAYER[(y&3)*4+(x&3)]+1)*255;
    let level=|value:u8,levels:u32|(u32::from(value)*(levels-1)*32+threshold)/(255*32);
    ((level(pixel[0],6)*7+level(pixel[1],7))*6+level(pixel[2],6)) as u8
}

/// 📤️ Incremental GIF writer of one `width` x `height` RGBA8 image.
pub struct GifRowEncoder{cursor:PixelCursor,accumulator:u32,pending:u8,width_bits:u8}
impl GifRowEncoder{
    pub fn new(width:u32,height:u32)->Result<Self,&'static str>{Ok(Self{cursor:PixelCursor::new(width,height)?,accumulator:0,pending:0,width_bits:9})}
    pub fn done(&self)->bool{self.cursor.done()}
    /// 🧱️ See [`crate::ImageRowEncoder::encode`].
    pub fn encode(&mut self,band:&[u8],first_row:u32,output:&mut Vec<u8>)->Result<usize,&'static str>{
        let(at,rgba)=self.cursor.take(band,first_row,output)?;
        if rgba.is_empty(){return Ok(0);}
        if at==0{self.header(output);}
        let width=self.cursor.width;
        let mut run=Run{bytes:[0;RUN_BYTES],length:0};
        self.code(CLEAR,&mut run);self.width_bits=9;
        let mut keys=[0_u32;SLOTS];let mut codes=[0_u16;SLOTS];let mut next=END+1;
        let mut prefix=None;
        for(position,pixel)in (at..).zip(rgba.chunks_exact(4)){
            let symbol=u32::from(index(pixel,position%width,position/width));
            let Some(head)=prefix else{prefix=Some(symbol);continue;};
            let key=(head<<8|symbol)+1;
            let mut slot=(key.wrapping_mul(0x9e37_79b1)>>20) as usize;
            while keys[slot]!=0&&keys[slot]!=key{slot=(slot+1)%SLOTS;}
            if keys[slot]==key{prefix=Some(u32::from(codes[slot]));continue;}
            self.code(head,&mut run);self.widen(next);
            keys[slot]=key;codes[slot]=next as u16;next+=1;
            prefix=Some(symbol);
        }
        if let Some(head)=prefix{self.code(head,&mut run);self.widen(next);}
        if self.done(){
            self.code(END,&mut run);
            if self.pending!=0{run.bytes[run.length]=self.accumulator as u8;run.length+=1;self.accumulator=0;self.pending=0;}
        }
        for block in run.bytes[..run.length].chunks(255){output.push(block.len() as u8);output.extend_from_slice(block);}
        if self.done(){output.extend_from_slice(&[0,0x3b]);}
        Ok(rgba.len())
    }
    fn widen(&mut self,next:u32){if next>=1<<self.width_bits&&self.width_bits<12{self.width_bits+=1;}}
    fn code(&mut self,code:u32,run:&mut Run){
        self.accumulator|=code<<self.pending;self.pending+=self.width_bits;
        while self.pending>=8{run.bytes[run.length]=self.accumulator as u8;run.length+=1;self.accumulator>>=8;self.pending-=8;}
    }
    fn header(&self,output:&mut Vec<u8>){
        let[a,b]=(self.cursor.width as u16).to_le_bytes();let[c,d]=(self.cursor.height as u16).to_le_bytes();let extent=[a,b,c,d];
        output.extend_from_slice(b"GIF89a");output.extend_from_slice(&extent);output.extend_from_slice(&[0xf7,0,0]);
        for entry in 0..256_u32{
            let colour=if entry<252{[entry/42*51,(entry/6%7*255+3)/6,entry%6*51]}else{[0;3]};
            output.extend(colour.map(|value|value as u8));
        }
        output.extend_from_slice(&[0x21,0xf9,4,1,0,0,TRANSPARENT,0,0x2c,0,0,0,0]);output.extend_from_slice(&extent);output.extend_from_slice(&[0,8]);
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
