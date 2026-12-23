//! 📸️ Banded baseline JPEG encoding (JFIF, 4:4:4): 8x8 units are read straight from a band of RGBA rows, flattened over an opaque background and appended a few at a time, so no image or stream is ever held whole.
//! <https://www.w3.org/Graphics/JPEG/itu-t81.pdf> <https://www.w3.org/Graphics/JPEG/jfif3.pdf>

/// 🧱️ 8x8 units one [`JpegRowEncoder::encode`] call covers at most.
const UNITS_PER_CALL:usize=16;
const LUMA_QUANT:[u16;64]=[16,11,10,16,24,40,51,61,12,12,14,19,26,58,60,55,14,13,16,24,40,57,69,56,14,17,22,29,51,87,80,62,18,22,37,56,68,109,103,77,24,35,55,64,81,104,113,92,49,64,78,87,103,121,120,101,72,92,95,98,112,100,103,99];
const CHROMA_QUANT:[u16;64]=[17,18,24,47,99,99,99,99,18,21,26,66,99,99,99,99,24,26,56,99,99,99,99,99,47,66,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99];
const ZIGZAG:[usize;64]=[0,1,8,16,9,2,3,10,17,24,32,25,18,11,4,5,12,19,26,33,40,48,41,34,27,20,13,6,7,14,21,28,35,42,49,56,57,50,43,36,29,22,15,23,30,37,44,51,58,59,52,45,38,31,39,46,53,60,61,54,47,55,62,63];
const DC_BITS:[[u8;16];2]=[[0,1,5,1,1,1,1,1,1,0,0,0,0,0,0,0],[0,3,1,1,1,1,1,1,1,1,1,0,0,0,0,0]];
const DC_VALUES:[u8;12]=[0,1,2,3,4,5,6,7,8,9,10,11];
const AC_BITS:[[u8;16];2]=[[0,2,1,3,3,2,4,3,5,5,4,4,0,0,1,0x7d],[0,2,1,2,4,4,3,4,7,5,4,4,0,1,2,0x77]];
const LUMA_AC_VALUES:[u8;162]=[
0x01,0x02,0x03,0x00,0x04,0x11,0x05,0x12,0x21,0x31,0x41,0x06,0x13,0x51,0x61,0x07,0x22,0x71,0x14,0x32,0x81,0x91,0xa1,0x08,0x23,0x42,0xb1,0xc1,0x15,0x52,0xd1,0xf0,0x24,0x33,0x62,0x72,0x82,0x09,0x0a,0x16,
0x17,0x18,0x19,0x1a,0x25,0x26,0x27,0x28,0x29,0x2a,0x34,0x35,0x36,0x37,0x38,0x39,0x3a,0x43,0x44,0x45,0x46,0x47,0x48,0x49,0x4a,0x53,0x54,0x55,0x56,0x57,0x58,0x59,0x5a,0x63,0x64,0x65,0x66,0x67,0x68,0x69,
0x6a,0x73,0x74,0x75,0x76,0x77,0x78,0x79,0x7a,0x83,0x84,0x85,0x86,0x87,0x88,0x89,0x8a,0x92,0x93,0x94,0x95,0x96,0x97,0x98,0x99,0x9a,0xa2,0xa3,0xa4,0xa5,0xa6,0xa7,0xa8,0xa9,0xaa,0xb2,0xb3,0xb4,0xb5,0xb6,
0xb7,0xb8,0xb9,0xba,0xc2,0xc3,0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xd2,0xd3,0xd4,0xd5,0xd6,0xd7,0xd8,0xd9,0xda,0xe1,0xe2,0xe3,0xe4,0xe5,0xe6,0xe7,0xe8,0xe9,0xea,0xf1,0xf2,0xf3,0xf4,0xf5,0xf6,0xf7,0xf8,
0xf9,0xfa];
const CHROMA_AC_VALUES:[u8;162]=[
0x00,0x01,0x02,0x03,0x11,0x04,0x05,0x21,0x31,0x06,0x12,0x41,0x51,0x07,0x61,0x71,0x13,0x22,0x32,0x81,0x08,0x14,0x42,0x91,0xa1,0xb1,0xc1,0x09,0x23,0x33,0x52,0xf0,0x15,0x62,0x72,0xd1,0x0a,0x16,0x24,0x34,
0xe1,0x25,0xf1,0x17,0x18,0x19,0x1a,0x26,0x27,0x28,0x29,0x2a,0x35,0x36,0x37,0x38,0x39,0x3a,0x43,0x44,0x45,0x46,0x47,0x48,0x49,0x4a,0x53,0x54,0x55,0x56,0x57,0x58,0x59,0x5a,0x63,0x64,0x65,0x66,0x67,0x68,
0x69,0x6a,0x73,0x74,0x75,0x76,0x77,0x78,0x79,0x7a,0x82,0x83,0x84,0x85,0x86,0x87,0x88,0x89,0x8a,0x92,0x93,0x94,0x95,0x96,0x97,0x98,0x99,0x9a,0xa2,0xa3,0xa4,0xa5,0xa6,0xa7,0xa8,0xa9,0xaa,0xb2,0xb3,0xb4,
0xb5,0xb6,0xb7,0xb8,0xb9,0xba,0xc2,0xc3,0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xd2,0xd3,0xd4,0xd5,0xd6,0xd7,0xd8,0xd9,0xda,0xe2,0xe3,0xe4,0xe5,0xe6,0xe7,0xe8,0xe9,0xea,0xf2,0xf3,0xf4,0xf5,0xf6,0xf7,0xf8,
0xf9,0xfa];

/// 🌳️ Canonical Huffman code and length of every symbol.
type Codes=[(u16,u8);256];

fn codes(bits:&[u8;16],values:&[u8])->Codes{
    let mut table=[(0,0);256];let mut code=0_u16;let mut next=values.iter();
    for(length,&count)in (1..).zip(bits){for value in next.by_ref().take(usize::from(count)){table[usize::from(*value)]=(code,length);code=code.wrapping_add(1);}code=code.wrapping_shl(1);}
    table
}

/// 📤️ Incremental JPEG writer of one `width` x `height` RGBA8 image; the caller drains the bytes it appends.
pub struct JpegRowEncoder{width:usize,height:usize,background:[u8;3],unit:usize,started:bool,predictors:[i32;3],accumulator:u32,pending:u8,quant:[[u8;64];2],dc:[Codes;2],ac:[Codes;2],basis:[[f32;8];8]}

impl JpegRowEncoder{
    /// 📏️ Most bytes one [`JpegRowEncoder::encode`] call appends.
    pub const MAXIMUM_APPEND_BYTES:usize=24_576;
    /// 🔲️ Widest and tallest image this writer takes.
    pub const MAXIMUM_SIDE:u32=16_384;

    /// 🎚️ `quality` is the libjpeg scale 1..=100; transparent pixels are composited over the opaque `background`.
    pub fn new(width:u32,height:u32,quality:u8,background:[u8;3])->Result<Self,&'static str>{
        if width==0||height==0||width>Self::MAXIMUM_SIDE||height>Self::MAXIMUM_SIDE{return Err("jpeg-extent");}
        if !(1..=100).contains(&quality){return Err("jpeg-quality");}
        let scale=if quality<50{5000/u32::from(quality)}else{200-2*u32::from(quality)};
        let quant=[&LUMA_QUANT,&CHROMA_QUANT].map(|base|base.map(|value|((u32::from(value)*scale+50)/100).clamp(1,255) as u8));
        let basis=core::array::from_fn(|u|core::array::from_fn(|x|{let norm=if u==0{core::f32::consts::FRAC_1_SQRT_2}else{1.0};norm*0.5*(((2*x+1)*u) as f32*core::f32::consts::PI/16.0).cos()}));
        Ok(Self{width:width as usize,height:height as usize,background,unit:0,started:false,predictors:[0;3],accumulator:0,pending:0,quant,dc:DC_BITS.map(|bits|codes(&bits,&DC_VALUES)),ac:[codes(&AC_BITS[0],&LUMA_AC_VALUES),codes(&AC_BITS[1],&CHROMA_AC_VALUES)],basis})
    }

    fn units(&self)->usize{self.width.div_ceil(8)*self.height.div_ceil(8)}

    pub fn done(&self)->bool{self.unit==self.units()}

    /// 🔢️ Units encoded and units of the whole image.
    pub fn progress(&self)->(u64,u64){(self.unit as u64,self.units() as u64)}

    /// 🧱️ Appends the header and at most sixteen units (plus the end marker after the last one) from `band`, the packed RGBA rows starting at `first_row`, and returns the RGBA bytes those units span; zero means the next unit lies outside the band. A band starts on a multiple of eight and holds whole unit rows unless it ends the image. `output` must have [`JpegRowEncoder::MAXIMUM_APPEND_BYTES`] of spare capacity and is never reallocated.
    pub fn encode(&mut self,band:&[u8],first_row:u32,output:&mut Vec<u8>)->Result<usize,&'static str>{
        if output.capacity()-output.len()<Self::MAXIMUM_APPEND_BYTES{return Err("jpeg-page-not-drained");}
        let stride=self.width*4;let first=first_row as usize;let end=first+band.len()/stride;
        if first%8!=0||end<self.height&&end%8!=0{return Err("jpeg-band-alignment");}
        let columns=self.width.div_ceil(8);let mut count=0;
        while count<UNITS_PER_CALL&&!self.done(){
            let(x,y)=(self.unit%columns*8,self.unit/columns*8);
            if y<first||y>=end{break;}
            if !self.started{self.header(output);self.started=true;}
            let mut planes=[[0.0_f32;64];3];
            for row in 0..8{
                let line=&band[((y+row).min(self.height-1)-first)*stride..][..stride];
                for column in 0..8{
                    let pixel=&line[(x+column).min(self.width-1)*4..][..4];
                    let alpha=u32::from(pixel[3]);
                    let[r,g,b]=core::array::from_fn(|channel|((u32::from(pixel[channel])*alpha+u32::from(self.background[channel])*(255-alpha)+127)/255) as f32);
                    let at=row*8+column;
                    planes[0][at]=0.299*r+0.587*g+0.114*b-128.0;
                    planes[1][at]=-0.168736*r-0.331264*g+0.5*b;
                    planes[2][at]=0.5*r-0.418688*g-0.081312*b;
                }
            }
            for(component,plane)in planes.iter().enumerate(){self.block(component,plane,output);}
            self.unit+=1;count+=1;
        }
        if count!=0&&self.done(){
            if self.pending!=0{let fill=8-self.pending;self.bits((1<<fill)-1,fill,output);}
            output.extend_from_slice(&[0xff,0xd9]);
        }
        Ok(count*256)
    }

    fn header(&self,output:&mut Vec<u8>){
        output.extend_from_slice(&[0xff,0xd8,0xff,0xe0,0,16,b'J',b'F',b'I',b'F',0,1,1,0,0,1,0,1,0,0]);
        for(id,table)in self.quant.iter().enumerate(){output.extend_from_slice(&[0xff,0xdb,0,67,id as u8]);output.extend(ZIGZAG.iter().map(|&at|table[at]));}
        output.extend_from_slice(&[0xff,0xc0,0,17,8]);output.extend_from_slice(&(self.height as u16).to_be_bytes());output.extend_from_slice(&(self.width as u16).to_be_bytes());output.extend_from_slice(&[3,1,0x11,0,2,0x11,1,3,0x11,1]);
        for(class,bits,values)in[(0x00,&DC_BITS[0],&DC_VALUES[..]),(0x10,&AC_BITS[0],&LUMA_AC_VALUES[..]),(0x01,&DC_BITS[1],&DC_VALUES[..]),(0x11,&AC_BITS[1],&CHROMA_AC_VALUES[..])]{
            output.extend_from_slice(&[0xff,0xc4]);output.extend_from_slice(&(19+values.len() as u16).to_be_bytes());output.push(class);output.extend_from_slice(bits);output.extend_from_slice(values);
        }
        output.extend_from_slice(&[0xff,0xda,0,12,3,1,0x00,2,0x11,3,0x11,0,63,0]);
    }

    fn bits(&mut self,value:u32,length:u8,output:&mut Vec<u8>){
        self.accumulator=self.accumulator<<length|value;self.pending+=length;
        while self.pending>=8{self.pending-=8;let byte=(self.accumulator>>self.pending) as u8;output.push(byte);if byte==0xff{output.push(0);}}
        self.accumulator&=(1<<self.pending)-1;
    }

    fn value(&mut self,code:(u16,u8),value:i32,size:u8,output:&mut Vec<u8>){
        self.bits(u32::from(code.0),code.1,output);
        if size!=0{self.bits((if value<0{value-1}else{value}) as u32&((1<<size)-1),size,output);}
    }

    fn block(&mut self,component:usize,samples:&[f32;64],output:&mut Vec<u8>){
        let table=usize::from(component!=0);
        let mut rows=[0.0_f32;64];
        for y in 0..8{for u in 0..8{rows[y*8+u]=(0..8).map(|x|samples[y*8+x]*self.basis[u][x]).sum();}}
        let mut coefficients=[0_i32;64];
        for v in 0..8{for u in 0..8{let at=v*8+u;let sum:f32=(0..8).map(|y|rows[y*8+u]*self.basis[v][y]).sum();coefficients[at]=(sum/f32::from(self.quant[table][at])).round() as i32;}}
        let size=|value:i32|(32-value.unsigned_abs().leading_zeros()) as u8;
        let difference=coefficients[0]-self.predictors[component];self.predictors[component]=coefficients[0];
        self.value(self.dc[table][usize::from(size(difference))],difference,size(difference),output);
        let mut run=0;
        for&at in &ZIGZAG[1..]{
            let value=coefficients[at].clamp(-1023,1023);
            if value==0{run+=1;continue;}
            while run>15{self.value(self.ac[table][0xf0],0,0,output);run-=16;}
            self.value(self.ac[table][run<<4|usize::from(size(value))],value,size(value),output);run=0;
        }
        if run!=0{self.value(self.ac[table][0],0,0,output);}
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
