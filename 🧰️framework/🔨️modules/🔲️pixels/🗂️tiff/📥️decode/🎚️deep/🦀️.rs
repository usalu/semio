//! 🎚️ Rows of 16-bit samples: horizontal differencing and alpha are undone at full depth, then each sample is rounded to the
//! nearest byte (`round(value / 257)`).
use super::{TiffDecodeJob,CHUNK};

const fn reduce(value:u16)->u8{((value as u32+128)/257) as u8}

impl TiffDecodeJob{
 /// ⏭️ Leaves the finished row for the next one, the next segment or the end.
 pub(super) fn end_row(&mut self){
  let y0=self.origin().1;
  self.x=0;self.row.clear();self.segment_row+=1;self.phase="fill";
  if self.segment_row==self.segment_height.min(self.height-y0){self.segment+=1;self.phase=if self.segment==self.segments{"complete"}else{"segment"};}
 }
 pub(super) fn emit_deep(&mut self){
  let(x0,y0)=self.origin();let out_width=self.segment_width.min(self.width-x0);let y=y0+self.segment_row;
  if self.x==0{self.previous_deep=[0;4];}
  let count=CHUNK.min(out_width-self.x);
  let colors=if self.photometric==2{3}else{1};
  for x in self.x..self.x+count{
   let mut sample=[0u16;4];
   for channel in 0..self.samples{
    let at=(x*self.samples+channel)*2;let bytes=[self.row[at],self.row[at+1]];
    let mut value=if self.little{u16::from_le_bytes(bytes)}else{u16::from_be_bytes(bytes)};
    if self.predictor{value=value.wrapping_add(self.previous_deep[channel]);self.previous_deep[channel]=value;}
    sample[channel]=value;
   }
   let mut colour=match self.photometric{0=>[u16::MAX-sample[0];3],1=>[sample[0];3],_=>[sample[0],sample[1],sample[2]]};
   let alpha=if self.samples>colors{sample[colors]}else{u16::MAX};
   if self.associated{for value in &mut colour{*value=if alpha==0{0}else{((u64::from(*value)*65535+u64::from(alpha)/2)/u64::from(alpha)).min(65535) as u16};}}
   self.image.pixels[(y*self.width+x0+x)*4..][..4].copy_from_slice(&[reduce(colour[0]),reduce(colour[1]),reduce(colour[2]),reduce(alpha)]);
  }
  self.x+=count;self.done+=count;
  if self.x==out_width{self.end_row();}
 }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
