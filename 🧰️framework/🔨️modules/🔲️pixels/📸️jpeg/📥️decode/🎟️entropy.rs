//! 🎟️ Resumable JPEG coefficient decoding under bounded original work.
use super::*;

#[derive(Clone,Copy,semio_framework_value::RetireOwned)]
pub(super) enum EntropyPhase { SequentialDc, SequentialAc, ProgressiveDc, FirstAc, RefineSymbol, RefineRun, RefineEob }
#[derive(Clone,Copy,semio_framework_value::RetireOwned)]
pub(super) struct EntropyCursor { phase:EntropyPhase,index:usize,block:usize,blocks:usize,k:usize,run:usize,value:i32 }

impl JpegDecodeJob {
 fn begin_entropy_cursor(&mut self)->Result<(),JpegDecodeError>{
  if self.unit==self.units{if self.eob_run!=0{return Err(invalid("JPEG EOB run exceeds scan"));}self.bits=0;self.bit_count=0;self.phase="markers";return Ok(());}
  if self.scan_component==0&&self.sub_block==0&&self.restart_interval>0&&self.restart_units==self.restart_interval{self.bits=0;self.bit_count=0;if self.byte()?!=255||self.byte()?!=208+self.restart_index{return Err(invalid("Invalid JPEG restart marker sequence"));}self.restart_index=(self.restart_index+1)%8;self.restart_units=0;self.eob_run=0;for c in &mut self.components[..self.component_count]{c.predictor=0;}return Ok(());}
  let index=self.scan[self.scan_component];let c=&self.components[index];let(row,column)=if self.scan_count==1{(self.unit/c.actual_cols,self.unit%c.actual_cols)}else{(self.unit/self.mcus_x*c.v+self.sub_block/c.h,self.unit%self.mcus_x*c.h+self.sub_block%c.h)};let block=row%c.window*c.cols+column;let blocks=if self.scan_count==1{1}else{c.h*c.v};
  let phase=if !self.progressive{EntropyPhase::SequentialDc}else if self.spectral_start==0{EntropyPhase::ProgressiveDc}else if self.successive_high==0{EntropyPhase::FirstAc}else if self.eob_run>0{EntropyPhase::RefineEob}else{EntropyPhase::RefineSymbol};
  self.entropy_cursor=Some(EntropyCursor{phase,index,block,blocks,k:if self.progressive{self.spectral_start}else{1},run:0,value:0});Ok(())
 }
 fn finish_entropy_cursor(&mut self,c:EntropyCursor){self.blocks+=1;self.sub_block+=1;if self.sub_block==c.blocks{self.sub_block=0;self.scan_component+=1;if self.scan_component==self.scan_count{self.scan_component=0;self.unit+=1;self.restart_units+=1;}}
  if self.streaming&&self.sub_block==0&&self.scan_component==0&&(self.unit%self.band_units()==0||self.unit==self.units){self.phase="transform";self.transform_component=0;self.transform_block=0;self.transform_stage=0;self.transform_at=0;}
 }
 pub(super) fn entropy_cursor_step(&mut self)->Result<(),JpegDecodeError>{
  let Some(mut c)=self.entropy_cursor.take()else{return self.begin_entropy_cursor()};let low=self.successive_low;let mut done=false;
  match c.phase{
   EntropyPhase::SequentialDc=>{let size=self.symbol(self.dc[c.index])?;if size>11{return Err(invalid("Invalid JPEG DC category"));}let difference=self.receive(size)?;self.components[c.index].predictor+=difference;self.components[c.index].coefficients[c.block][0]=self.components[c.index].predictor;c.phase=EntropyPhase::SequentialAc;}
   EntropyPhase::SequentialAc=>{if c.k>63{done=true}else{let symbol=self.symbol(4+self.ac[c.index])?;let run=usize::from(symbol>>4);let size=symbol&15;if size==0{if run==15{c.k+=16;if c.k>64{return Err(invalid("JPEG zero run exceeds block"));}}else if run==0{done=true}else{return Err(invalid("Invalid sequential JPEG EOB"));}}else{if size>10{return Err(invalid("Invalid JPEG AC category"));}c.k+=run;if c.k>63{return Err(invalid("JPEG AC run exceeds block"));}let value=self.receive(size)?;self.components[c.index].coefficients[c.block][ZIGZAG[c.k]]=value;c.k+=1;}}}
   EntropyPhase::ProgressiveDc=>{if self.successive_high==0{let size=self.symbol(self.dc[c.index])?;if size>11{return Err(invalid("Invalid JPEG DC category"));}let difference=self.receive(size)?;self.components[c.index].predictor+=difference;self.components[c.index].coefficients[c.block][0]=self.components[c.index].predictor*(1<<low);}else{let bit=self.read_bit()?;self.components[c.index].coefficients[c.block][0]|=bit<<low;}done=true;}
   EntropyPhase::FirstAc=>{if self.eob_run>0{self.eob_run-=1;done=true}else if c.k>self.spectral_end{done=true}else{let symbol=self.symbol(4+self.ac[c.index])?;let run=symbol>>4;let size=symbol&15;if size==0{if run==15{c.k+=16;if c.k>self.spectral_end+1{return Err(invalid("JPEG zero run exceeds spectral band"));}}else{self.eob_run=(1usize<<run)+self.read_bits(run)? as usize-1;done=true;}}else{if size>10{return Err(invalid("Invalid JPEG AC category"));}c.k+=usize::from(run);if c.k>self.spectral_end{return Err(invalid("JPEG AC run exceeds spectral band"));}let value=self.receive(size)?*(1<<low);self.components[c.index].coefficients[c.block][ZIGZAG[c.k]]=value;c.k+=1;}}}
   EntropyPhase::RefineSymbol=>{if c.k>self.spectral_end{done=true}else{let symbol=self.symbol(4+self.ac[c.index])?;let size=symbol&15;c.run=usize::from(symbol>>4);c.value=0;if size==0&&c.run<15{self.eob_run=(1usize<<c.run)+self.read_bits(c.run as u8)? as usize;c.phase=EntropyPhase::RefineEob;}else{if size==0{c.run=16}else{if size!=1{return Err(invalid("Invalid JPEG AC refinement size"));}c.value=if self.read_bit()?!=0{1<<low}else{-(1<<low)};}c.phase=EntropyPhase::RefineRun;}}}
   EntropyPhase::RefineRun=>{if c.k>self.spectral_end{if c.value!=0{return Err(invalid("JPEG refined coefficient exceeds band"));}if c.run>0{return Err(invalid("JPEG refinement zero run exceeds band"));}c.phase=EntropyPhase::RefineSymbol;}else if self.components[c.index].coefficients[c.block][ZIGZAG[c.k]]!=0{self.refine(c.index,c.block,c.k)?;c.k+=1;}else if c.run>0{c.run-=1;c.k+=1;}else{if c.value!=0{self.components[c.index].coefficients[c.block][ZIGZAG[c.k]]=c.value;c.k+=1;}c.phase=EntropyPhase::RefineSymbol;}}
   EntropyPhase::RefineEob=>{if c.k>self.spectral_end{self.eob_run-=1;done=true}else{if self.components[c.index].coefficients[c.block][ZIGZAG[c.k]]!=0{self.refine(c.index,c.block,c.k)?;}c.k+=1;}}
  }
  if done{self.finish_entropy_cursor(c)}else{self.entropy_cursor=Some(c)}Ok(())
 }
}
