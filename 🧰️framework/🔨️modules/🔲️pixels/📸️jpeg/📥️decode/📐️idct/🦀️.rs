//! 📐️ Dequantization, the separable inverse DCT of one block at 8, 4, 2 or 1 points per side, and
//! the conversion of component samples to RGBA. See [`super`].

use super::*;

/// 🌀️ `cos((2x+1)uπ/2n)` per block size `n = 1, 2, 4, 8`, indexed by position `x` and frequency `u`.
static COSINES:std::sync::LazyLock<[[[f64;8];8];4]>=std::sync::LazyLock::new(||std::array::from_fn(|size|std::array::from_fn(|x|std::array::from_fn(|u|((2*x+1)as f64*u as f64*std::f64::consts::PI/(2<<size)as f64).cos()))));

/// ➕️ One 1D inverse transform output; a line with only its mean has one term.
#[inline(always)]
fn inverse(line:[f64;8],cosines:&[f64;8],points:usize,flat:bool)->f64{
 let mut value=0.;
 for u in 0..if flat{1}else{points}{value+=if u==0{std::f64::consts::FRAC_1_SQRT_2}else{1.}*line[u]*cosines[u];}
 value/2.
}

impl JpegDecodeJob{
 /// 🔁️ Performs up to `maximum` elements of the current transform stage of the current block and
 /// returns how many; a stage holds 64 dequantizations or `points²` transform outputs.
 pub(super) fn transform_span(&mut self,maximum:usize)->usize{
  let points=self.points;let cosines=&COSINES[points.trailing_zeros()as usize];
  let c=&mut self.components[self.transform_component];let from=self.transform_at;
  let total=if self.transform_stage==0{64}else{points*points};let to=total.min(from.saturating_add(maximum));
  match self.transform_stage{
   0=>{let coefficients=&c.coefficients[self.transform_block];let quant=&self.quant[c.quant];for i in from..to{let at=ZIGZAG[i];self.natural[at]=f64::from(coefficients[at])*f64::from(quant[i]);}}
   1=>{let mut i=from;while i<to{let y=i/points;let line:[f64;8]=self.natural[y*8..y*8+8].try_into().expect("a row has eight values");let flat=line[1..points].iter().all(|value|*value==0.);let end=to.min((y+1)*points);while i<end{let x=i%points;self.temporary[y*8+x]=inverse(line,&cosines[x],points,flat);i+=1;}}}
   _=>{let stride=c.cols*points;let bx=self.transform_block%c.cols*points;let by=self.transform_block/c.cols*points;for i in from..to{let y=i/points;let x=i%points;let line:[f64;8]=std::array::from_fn(|u|self.temporary[u*8+x]);let flat=line[1..points].iter().all(|value|*value==0.);c.samples[(by+y)*stride+bx+x]=(inverse(line,&cosines[y],points,flat)+128.).round().clamp(0.,255.)as u8;}}
  }
  if self.streaming&&self.transform_stage==0&&to==total{c.coefficients[self.transform_block]=[0;64];}
  self.transform_at=to;
  if to==total{self.transform_at=0;self.transform_stage=(self.transform_stage+1)%3;if self.transform_stage==0{self.transform_block+=1;if self.transform_block==c.held{self.transform_block=0;self.transform_component+=1;}}}
  to-from
 }
 /// 🎨️ Converts the pixels starting at `start`, all of one row, into `output`.
 pub(super) fn convert_span(&self,start:usize,output:&mut[u8]){
  let width=self.output_width();let(x,y)=(start%width,start/width);
  let planes:[(&[u8],usize);3]=std::array::from_fn(|index|self.components[..self.component_count].get(index).map_or((&[][..],1),|c|(&c.samples[(y*c.v/self.vmax-c.base)*c.cols*self.points..],self.hmax/c.h)));
  let color=self.component_count>1&&(self.adobe==1||self.adobe!=0&&(self.jfif||self.components[0].id!=b'R'||self.components[1].id!=b'G'||self.components[2].id!=b'B'));
  let gray=self.component_count==1;
  let sample=|plane:(&[u8],usize),x:usize|f64::from(plane.0[match plane.1{1=>x,2=>x/2,ratio=>x/ratio}]);
  for(offset,pixel)in output.chunks_exact_mut(4).enumerate(){
   let x=x+offset;let mut r=sample(planes[0],x);let(mut g,mut b)=if gray{(r,r)}else{(sample(planes[1],x),sample(planes[2],x))};
   if color{let cb=g-128.;let cr=b-128.;g=r-0.344136*cb-0.714136*cr;b=r+1.772*cb;r+=1.402*cr;}
   pixel.copy_from_slice(&[r.round().clamp(0.,255.)as u8,g.round().clamp(0.,255.)as u8,b.round().clamp(0.,255.)as u8,255]);
  }
 }
}
