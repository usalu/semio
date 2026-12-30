//! 🧪 Extracted transform witness; allocation and effect grants are test models.
struct OneCoefficient{index:usize,value:[i32;64]}
impl std::ops::Index<usize> for OneCoefficient{type Output=[i32;64];fn index(&self,i:usize)->&Self::Output{assert_eq!(i,self.index);&self.value}}
struct OneSamples{pixels:[u8;64],bx:usize,by:usize,stride:usize}
impl std::ops::IndexMut<usize> for OneSamples{fn index_mut(&mut self,i:usize)->&mut u8{let y=i/self.stride;let x=i%self.stride;assert!(y>=self.by&&y<self.by+8&&x>=self.bx&&x<self.bx+8);&mut self.pixels[(y-self.by)*8+x-self.bx]}}
impl std::ops::Index<usize> for OneSamples{type Output=u8;fn index(&self,i:usize)->&u8{let y=i/self.stride;let x=i%self.stride;assert!(y>=self.by&&y<self.by+8&&x>=self.bx&&x<self.bx+8);&self.pixels[(y-self.by)*8+x-self.bx]}}
struct OneComponent{cols:usize,rows:usize,quant:usize,bands:[i8;64],coefficients:OneCoefficient,samples:OneSamples}
struct OneComponents{index:usize,value:OneComponent}
impl std::ops::Index<usize> for OneComponents{type Output=OneComponent;fn index(&self,i:usize)->&Self::Output{assert_eq!(i,self.index);&self.value}}
impl std::ops::IndexMut<usize> for OneComponents{fn index_mut(&mut self,i:usize)->&mut Self::Output{assert_eq!(i,self.index);&mut self.value}}
struct TransformStage<'a>{transform_component:usize,transform_block:usize,component_count:usize,components:OneComponents,quant:&'a [[u16;64];4],natural:[f64;64],temporary:[f64;64],phase:&'static str}
#[derive(Debug,PartialEq,Clone)]struct TransformState{component:usize,block:usize,natural:[f64;64],temporary:[f64;64]}
impl TransformState{fn capture(j:&JpegDecodeJob)->Self{Self{component:j.transform_component,block:j.transform_block,natural:j.natural,temporary:j.temporary}}}
impl<'a> TransformStage<'a>{
 fn from_job(j:&'a JpegDecodeJob,block:[i32;64])->Self{let c=&j.components[j.transform_component];let bx=j.transform_block%c.cols*8;let by=j.transform_block/c.cols*8;let stride=c.cols*8;Self{transform_component:j.transform_component,transform_block:j.transform_block,component_count:j.component_count,components:OneComponents{index:j.transform_component,value:OneComponent{cols:c.cols,rows:c.rows,quant:c.quant,bands:c.bands,coefficients:OneCoefficient{index:j.transform_block,value:block},samples:OneSamples{pixels:[0;64],bx,by,stride}}},quant:&j.quant,natural:j.natural,temporary:j.temporary,phase:j.phase}}
 fn result(&self)->TransformState{TransformState{component:self.transform_component,block:self.transform_block,natural:self.natural,temporary:self.temporary}}
 // @TRANSFORM@
}
struct PendingTransform{pixels:[u8;64],bx:usize,by:usize,stride:usize,next:usize,state:TransformState,published:bool}
#[derive(Clone,Copy)]struct TinyGrant{items:usize,copy:usize,depth:usize,work:u64}
fn read_coefficient(plane:&PagedList<[i32;64],{usize::MAX}>,index:usize,grant:TinyGrant)->Option<[i32;64]>{let depth=plane.next_get_depth_demand(index).unwrap();let lookup=plane.get_source_work_demand(index).unwrap();let copy=std::mem::size_of::<TransformStage<'_>>();if grant.items==0||grant.copy<copy||grant.depth<depth||grant.work<lookup+1{return None}let turn=plane.get_source_step(index,lookup);assert_eq!(turn.work,u128::from(lookup));Some(*turn.result.unwrap().unwrap())}
impl PendingTransform{
 fn location(&self)->usize{(self.by+self.next/8)*self.stride+self.bx+self.next%8}
 fn write_one(&mut self,plane:&mut PagedList<u8,{usize::MAX}>,grant:TinyGrant)->bool{if self.next>=64{return false}let at=self.location();let depth=plane.next_get_depth_demand(at).unwrap();let lookup=plane.get_source_work_demand(at).unwrap();let copy=1+std::mem::size_of::<usize>();if grant.items==0||grant.copy<copy||grant.depth<depth||grant.work<lookup+1{return false}let turn=plane.get_mut_source_step(at,lookup);assert_eq!(turn.work,u128::from(lookup));*turn.result.unwrap().unwrap()=self.pixels[self.next];self.next+=1;true}
 fn publish(&mut self,host:&mut TransformState,grant:TinyGrant)->bool{if self.next!=64||self.published||grant.items==0||grant.copy<std::mem::size_of::<TransformState>()+1||grant.depth==0||grant.work==0{return false}*host=self.state.clone();self.published=true;true}
}
impl JpegDecodeJob{
 fn witness_transform_step(&mut self)->Result<u64,JpegDecodeError>{
  if self.transform_component==self.component_count{return self.transform_step()}
  let original=TransformState::capture(self);let comp=self.transform_component;let block=self.transform_block;let c=&self.components[comp];let coefficients=witness_list(&c.coefficients);let depth=coefficients.next_get_depth_demand(block).unwrap();let work=coefficients.get_source_work_demand(block).unwrap();let work=work+1;let copy=std::mem::size_of::<TransformStage<'_>>();for denied in [TinyGrant{items:0,copy,depth,work},TinyGrant{items:1,copy:copy-1,depth,work},TinyGrant{items:1,copy,depth:depth-1,work},TinyGrant{items:1,copy,depth,work:work-1}]{assert!(read_coefficient(&coefficients,block,denied).is_none());}let coefficient=read_coefficient(&coefficients,block,TinyGrant{items:1,copy,depth,work}).unwrap();assert_eq!(depth,coefficients.height()+1);
  let staged={let mut stage=TransformStage::from_job(self,coefficient);assert_eq!(stage.transform_step()?,64);let s=&stage.components.value.samples;PendingTransform{pixels:s.pixels,bx:s.bx,by:s.by,stride:s.stride,next:0,state:stage.result(),published:false}};
  let mut pending=staged;let mut host=original.clone();let mut plane=witness_list(&self.components[comp].samples);
  while pending.next<64{let old_cursor=pending.next;let at=pending.location();let depth=plane.next_get_depth_demand(at).unwrap();let work=plane.get_source_work_demand(at).unwrap()+1;MAX_WORK.fetch_max(work,std::sync::atomic::Ordering::Relaxed);MAX_DEPTH.fetch_max(depth,std::sync::atomic::Ordering::Relaxed);let copy=1+std::mem::size_of::<usize>();let old=*plane.get_source_step(at,100).result.unwrap().unwrap();let ptr=plane.get_source_step(at,100).result.unwrap().unwrap() as *const u8;for denied in [TinyGrant{items:0,copy,depth,work},TinyGrant{items:1,copy:copy-1,depth,work},TinyGrant{items:1,copy,depth:depth-1,work},TinyGrant{items:1,copy,depth,work:work-1}]{assert!(!pending.write_one(&mut plane,denied));assert_eq!(pending.next,old_cursor);let v=plane.get_source_step(at,100).result.unwrap().unwrap();assert_eq!(*v,old);assert_eq!(v as *const u8,ptr);assert_eq!(host,original);}assert!(pending.write_one(&mut plane,TinyGrant{items:1,copy,depth,work}));assert_eq!(pending.next,old_cursor+1);}
  let copy=std::mem::size_of::<TransformState>()+1;assert!(!pending.publish(&mut host,TinyGrant{items:1,copy:copy-1,depth:1,work:1}));assert_eq!(host,original);assert!(pending.publish(&mut host,TinyGrant{items:1,copy,depth:1,work:1}));assert!(!pending.publish(&mut host,TinyGrant{items:1,copy,depth:1,work:1}));
  let result=self.transform_step()?;assert_eq!(host,TransformState::capture(self));assert_eq!(host.natural.map(f64::to_bits),self.natural.map(f64::to_bits));assert_eq!(host.temporary.map(f64::to_bits),self.temporary.map(f64::to_bits));for(i,expected)in self.components[comp].samples.iter().enumerate(){let q=plane.get_source_work_demand(i).unwrap();let actual=plane.get_source_step(i,q);assert_eq!(actual.work,u128::from(q));assert_eq!(*actual.result.unwrap().unwrap(),*expected);}TRANSFORMS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);Ok(result)
 }
}
