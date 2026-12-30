//! 🧪 Test-only lifecycle gate; not an Original Source authorization or a production quote.
const SIMULATED_WORK:u64=1_100_000;
struct Frame { image:Option<Vec<u8>>, cursor:Option<CompactCursor>, output:Option<Vec<u8>>, closing:bool, done:bool }
impl Frame {
 fn birth_demand(input:usize)->RetirementDemand {
  let reserve=(input*9+24)/8+6;
  RetirementDemand{capacity_bytes:WINDOW+3*WINDOW*std::mem::size_of::<u32>()+reserve,copy_bytes:WINDOW+3*WINDOW*std::mem::size_of::<u32>(),depth:1,..Default::default()}
 }
 fn admit(donor:&mut Option<Vec<u8>>,grant:RetainedCloneGrant)->Result<Option<Self>,HistoryError>{
  let Some(image)=donor.as_ref()else{return Ok(None)};let demand=Self::birth_demand(image.len());
  if !retained_clone_grant_admits(grant,demand){return Ok(None)}
  let cursor=CompactCursor::new(image.len())?;let mut output=Vec::new();output.try_reserve_exact((image.len()*9+24)/8+6).map_err(|_|HistoryError::Allocation)?;
  Ok(Some(Self{image:donor.take(),cursor:Some(cursor),output:Some(output),closing:false,done:false}))
 }
 fn step_demand(&self)->RetirementDemand{
  let n=self.image.as_ref().unwrap().len();let reserve=(n*9+24)/8+6;
  RetirementDemand{capacity_bytes:(n+2)*std::mem::size_of::<CompactUndo>(),copy_bytes:n+reserve+(n+2)*(std::mem::size_of::<CompactUndo>()+3*std::mem::size_of::<u32>()),depth:1,..Default::default()}
 }
 fn step(&mut self,grant:RetainedCloneGrant,work:u64)->Result<bool,HistoryError>{
  if self.closing||self.done{return Ok(false)}
  if !retained_clone_grant_admits(grant,self.step_demand())||work<SIMULATED_WORK{return Ok(false)}
  let bytes=self.image.as_ref().unwrap();self.cursor.as_mut().unwrap().push(bytes,true,self.output.as_mut().unwrap())?;self.done=true;Ok(true)
 }
 fn cancel(&mut self){self.closing=true}
 fn release_demand(&self)->Option<RetirementDemand>{
  if !self.closing{return None}
  let c=self.cursor.as_ref().unwrap();
  let bytes=if c.bytes.capacity()!=0 {c.bytes.capacity()}else if c.head.capacity()!=0 {c.head.capacity()*4}else if c.prev.capacity()!=0 {c.prev.capacity()*4}else if c.tag.capacity()!=0 {c.tag.capacity()*4}else if self.output.as_ref().is_some_and(|x|x.capacity()!=0){self.output.as_ref().unwrap().capacity()}else if self.image.as_ref().is_some_and(|x|x.capacity()!=0){self.image.as_ref().unwrap().capacity()}else{return None};
  Some(RetirementDemand{copy_bytes:std::mem::size_of::<Vec<u8>>(),release_bytes:bytes,depth:1,..Default::default()})
 }
 fn release(&mut self,grant:RetainedCloneGrant)->usize{
  let Some(demand)=self.release_demand()else{return 0};if !retained_clone_grant_admits(grant,demand){return 0}
  let c=self.cursor.as_mut().unwrap();
  if c.bytes.capacity()!=0{drop(std::mem::take(&mut c.bytes))}else if c.head.capacity()!=0{drop(std::mem::take(&mut c.head))}else if c.prev.capacity()!=0{drop(std::mem::take(&mut c.prev))}else if c.tag.capacity()!=0{drop(std::mem::take(&mut c.tag))}else if self.output.as_ref().is_some_and(|x|x.capacity()!=0){drop(self.output.take())}else{drop(self.image.take())}
  demand.release_bytes
 }
 fn terminal(&self)->bool{self.closing&&self.release_demand().is_none()}
}
