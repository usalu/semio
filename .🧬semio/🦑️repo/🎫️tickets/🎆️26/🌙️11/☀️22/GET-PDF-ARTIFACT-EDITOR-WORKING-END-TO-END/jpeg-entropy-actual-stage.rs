//! 🧪 Snapshot harness for the exact extracted JPEG entropy methods, not a paid production owner.
struct StageInput<'a>{data:&'a [u8]}
struct OneBlock([i32;64]);
impl std::ops::Index<usize> for OneBlock{type Output=[i32;64];fn index(&self,i:usize)->&Self::Output{assert_eq!(i,0);&self.0}}
impl std::ops::IndexMut<usize> for OneBlock{fn index_mut(&mut self,i:usize)->&mut Self::Output{assert_eq!(i,0);&mut self.0}}
struct StageComponent{coefficients:OneBlock,predictor:i32}
struct StageComponents{index:usize,value:StageComponent}
impl std::ops::Index<usize> for StageComponents{type Output=StageComponent;fn index(&self,i:usize)->&Self::Output{assert_eq!(i,self.index);&self.value}}
impl std::ops::IndexMut<usize> for StageComponents{fn index_mut(&mut self,i:usize)->&mut Self::Output{assert_eq!(i,self.index);&mut self.value}}
struct BlockStage<'a>{input:StageInput<'a>,at:usize,consumed:usize,bits:u8,bit_count:u8,eob_run:usize,progressive:bool,spectral_start:usize,spectral_end:usize,successive_high:u8,successive_low:u8,dc:[usize;4],ac:[usize;4],huffman:&'a [Huffman;8],components:StageComponents}
#[derive(Debug,PartialEq,Eq,Clone)]struct BlockSnapshot{block:[i32;64],predictor:i32,at:usize,consumed:usize,bits:u8,bit_count:u8,eob_run:usize,unit:usize,scan_component:usize,sub_block:usize,restart_units:usize,restart_index:u8}
impl BlockSnapshot{fn capture(job:&JpegDecodeJob,index:usize,block:usize)->Self{Self{block:job.components[index].coefficients[block],predictor:job.components[index].predictor,at:job.at,consumed:job.consumed,bits:job.bits,bit_count:job.bit_count,eob_run:job.eob_run,unit:job.unit,scan_component:job.scan_component,sub_block:job.sub_block,restart_units:job.restart_units,restart_index:job.restart_index}}}
impl<'a> BlockStage<'a>{
 fn from_job(job:&'a JpegDecodeJob,index:usize,block:usize)->Self{let components=StageComponents{index,value:StageComponent{coefficients:OneBlock(job.components[index].coefficients[block]),predictor:job.components[index].predictor}};Self{input:StageInput{data:&job.input.data},at:job.at,consumed:job.consumed,bits:job.bits,bit_count:job.bit_count,eob_run:job.eob_run,progressive:job.progressive,spectral_start:job.spectral_start,spectral_end:job.spectral_end,successive_high:job.successive_high,successive_low:job.successive_low,dc:job.dc,ac:job.ac,huffman:&job.huffman,components}}
 fn snapshot(&self,original:&BlockSnapshot,index:usize)->BlockSnapshot{let mut value=original.clone();value.block=self.components[index].coefficients[0];value.predictor=self.components[index].predictor;value.at=self.at;value.consumed=self.consumed;value.bits=self.bits;value.bit_count=self.bit_count;value.eob_run=self.eob_run;value}
 // @ENTROPY_METHODS@
}
struct PendingBlock{value:Option<BlockSnapshot>}
#[derive(Clone,Copy)]struct CommitGrant{items:usize,copy:usize,depth:usize,work:u64}
impl PendingBlock{
 fn commit(&mut self,plane:&mut PagedList<[i32;64],{usize::MAX}>,index:usize,host:&mut BlockSnapshot,grant:CommitGrant)->bool{
  let depth=plane.next_get_depth_demand(index).unwrap();let lookup=plane.get_source_work_demand(index).unwrap();let copy=std::mem::size_of::<BlockSnapshot>()+std::mem::size_of::<[i32;64]>();let work=lookup+1;
  if grant.items==0||grant.copy<copy||grant.depth<depth||grant.work<work||self.value.is_none(){return false}
  let turn=plane.get_mut_source_step(index,lookup);assert_eq!(turn.work,u128::from(lookup));let slot=turn.result.unwrap().unwrap();let value=self.value.take().unwrap();*slot=value.block;*host=value;true
 }
}
