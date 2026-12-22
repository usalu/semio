//! 🌱️ Incremental initialization of the JPEG decoder fixed working state.
use super::*;
impl JpegDecodeJob {
 pub(super) fn birth_copy_demand(&self)->usize{match self.birth_at{0|2|4|6|8|10=>size_of::<Vec<u8>>(),1=>size_of::<Component>(),3=>size_of::<[u16;64]>(),5=>size_of::<Huffman>(),7=>32,9|11=>32*size_of::<f64>(),_=>1}}
 pub(super) fn birth_capacity_demand(&self)->usize{match self.birth_at{0=>4*size_of::<Component>(),2=>4*size_of::<[u16;64]>(),4=>8*size_of::<Huffman>(),6 if self.birth_index<8=>256,8|10=>64*size_of::<f64>(),_=>0}}
 pub(super) fn birth_work_demand(&self)->u64{match self.birth_at{1|3|5=>64,7|9|11=>32,_=>1}}
 pub(super) fn birth_step(&mut self)->Result<u64,JpegDecodeError>{let work=self.birth_work_demand();match self.birth_at{
  0=>{self.components.try_reserve_exact(4).map_err(|_|invalid("JPEG component state allocation refused"))?;self.birth_at=1;}
  1=>{self.components.push(Component::default());if self.components.len()==4{self.birth_at=2;}}
  2=>{self.quant.try_reserve_exact(4).map_err(|_|invalid("JPEG quantization state allocation refused"))?;self.birth_at=3;}
  3=>{self.quant.push([0;64]);if self.quant.len()==4{self.birth_at=4;}}
  4=>{self.huffman.try_reserve_exact(8).map_err(|_|invalid("JPEG Huffman state allocation refused"))?;self.birth_at=5;}
  5=>{self.huffman.push(Huffman::default());if self.huffman.len()==8{self.birth_at=6;}}
  6=>{if self.birth_index==8{self.birth_at=8}else{self.huffman[self.birth_index].symbols.try_reserve_exact(256).map_err(|_|invalid("JPEG Huffman symbols allocation refused"))?;self.birth_at=7;}}
  7=>{let symbols=&mut self.huffman[self.birth_index].symbols;symbols.resize((symbols.len()+32).min(256),0);if symbols.len()==256{self.birth_index+=1;self.birth_at=6;}}
  8=>{self.natural.try_reserve_exact(64).map_err(|_|invalid("JPEG transform state allocation refused"))?;self.birth_at=9;}
  9=>{self.natural.resize((self.natural.len()+32).min(64),0.);if self.natural.len()==64{self.birth_at=10;}}
  10=>{self.temporary.try_reserve_exact(64).map_err(|_|invalid("JPEG transform state allocation refused"))?;self.birth_at=11;}
  11=>{self.temporary.resize((self.temporary.len()+32).min(64),0.);if self.temporary.len()==64{self.birth_at=12;}}
  12=>self.phase="markers",
  _=>return Err(invalid("Invalid JPEG birth phase")),
 }Ok(work)}
}
