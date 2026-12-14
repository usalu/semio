//! 🏗️ Funded allocation and retirement of owned simple-WebP workspace buffers.
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};
use super::OwnedWebpPreludeResult;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorkspaceError{Cancelled,Bounds,AllocationFailed,NotReady}
/// 📦️ Complete workspace moved to the decoder without internal references.
pub struct OwnedWorkspaceParts{pub source:Vec<u8>,pub info:OwnedWebpPreludeResult,pub rosters:[Vec<u8>;5],pub pixels:Vec<[u8;4]>,pub cache:Option<Vec<[u8;4]>>,pub output:Vec<u8>}
/// 🧵️ Retains source and workspace allocations until paid transfer or retirement.
pub struct OwnedWebpWorkspace{source:Option<Vec<u8>>,info:OwnedWebpPreludeResult,rosters:[Vec<u8>;5],pixels:Vec<[u8;4]>,cache:Option<Vec<[u8;4]>>,output:Vec<u8>,lengths:[usize;5],total:usize,cache_len:usize,stage:u8,index:usize,retiring:bool,retired:u8}
impl OwnedWebpWorkspace{
    /// 🎟️ Moves the encoded source and validates all requested workspace bounds.
    pub fn admit(source:&mut Option<Vec<u8>>,info:OwnedWebpPreludeResult,maximum_pixels:usize,maximum_workspace_bytes:usize,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,WorkspaceError>,ValueError>{
        if cancelled{return Ok(Err(WorkspaceError::Cancelled));}let Some(src)=source.as_ref()else{return Ok(Err(WorkspaceError::Bounds));};let Some(total)=usize::try_from(u64::from(info.header.width)*u64::from(info.header.height)).ok()else{return Ok(Err(WorkspaceError::Bounds));};if total==0||total>maximum_pixels||info.cache_bits>11||info.payload_start>info.payload_end||info.payload_end>src.len()||(info.payload_end-info.payload_start).checked_mul(8).is_none_or(|n|info.next_bit>n){return Ok(Err(WorkspaceError::Bounds));}
        let cache_len=if info.cache_bits==0{0}else{1usize<<info.cache_bits};let lengths=[280+cache_len,256,256,256,40];let requested=lengths.iter().try_fold(0usize,|sum,n|sum.checked_add(*n)).and_then(|n|total.checked_mul(8).and_then(|pixels|n.checked_add(pixels))).and_then(|n|cache_len.checked_mul(4).and_then(|cache|n.checked_add(cache)));if requested.is_none_or(|bytes|bytes>maximum_workspace_bytes){return Ok(Err(WorkspaceError::Bounds));}
        let bytes=size_of::<Self>()+size_of::<Option<Vec<u8>>>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}
        let owner=Self{source:source.take(),info,rosters:std::array::from_fn(|_|Vec::new()),pixels:Vec::new(),cache:(cache_len!=0).then(Vec::new),output:Vec::new(),lengths,total,cache_len,stage:0,index:0,retiring:false,retired:0};Ok(Ok(Some((owner,RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn frontier(&self)->(u8,usize){(self.stage,self.index)}
    pub fn ready(&self)->bool{self.stage==15&&!self.retiring}
    pub fn retired(&self)->bool{self.retiring&&self.retired==9}
    pub fn retirement_started(&self)->bool{self.retiring}
    pub fn next_retire_release(&self)->usize{match self.retired{0=>self.source.as_ref().map_or(0,|v|v.capacity()),1..=5=>self.rosters[usize::from(self.retired-1)].capacity(),6=>self.pixels.capacity()*4,7=>self.cache.as_ref().map_or(0,|v|v.capacity()*4),8=>self.output.capacity(),_=>0}}
    pub fn next_capacity_demand(&self)->usize{match self.stage{0..=4=>self.lengths[usize::from(self.stage)],5=>self.total*4,6=>self.cache_len*4,7=>self.total*4,_=>0}}
    /// ▶️ Pays one reservation, one initialization element, or one phase transition.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<RetainedCloneProgress>,WorkspaceError>,ValueError>{
        if cancelled{return Ok(Err(WorkspaceError::Cancelled));}if self.retiring{return Ok(Err(WorkspaceError::NotReady));}if self.ready(){return Ok(Ok(None));}
        let capacity=self.next_capacity_demand();let bytes=size_of::<Vec<u8>>()+size_of::<usize>()+4;let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_capacity_bytes<capacity||grant.maximum_depth<1||effect.remaining_work_units()?<2||!effect.performed(2)?{return Ok(Ok(None));}
        let mut retained=0;
        match self.stage{
            0..=4=>{let v=&mut self.rosters[usize::from(self.stage)];let before=v.capacity();if v.try_reserve_exact(self.lengths[usize::from(self.stage)]).is_err(){return Ok(Err(WorkspaceError::AllocationFailed));}retained=v.capacity()-before;self.stage+=1;},
            5=>{let before=self.pixels.capacity();if self.pixels.try_reserve_exact(self.total).is_err(){return Ok(Err(WorkspaceError::AllocationFailed));}retained=(self.pixels.capacity()-before)*4;self.stage+=1;},
            6=>{if let Some(v)=self.cache.as_mut(){let before=v.capacity();if v.try_reserve_exact(self.cache_len).is_err(){return Ok(Err(WorkspaceError::AllocationFailed));}retained=(v.capacity()-before)*4;}self.stage+=1;},
            7=>{let before=self.output.capacity();if self.output.try_reserve_exact(self.total*4).is_err(){return Ok(Err(WorkspaceError::AllocationFailed));}retained=self.output.capacity()-before;self.stage+=1;},
            8..=12=>{let i=usize::from(self.stage-8);if self.index<self.lengths[i]{self.rosters[i].push(0);self.index+=1;}else{self.stage+=1;self.index=0;}},
            13=>{if self.index<self.total{self.pixels.push([0;4]);self.index+=1;}else{self.stage+=1;self.index=0;}},
            14=>{if self.index<self.cache_len{self.cache.as_mut().expect("cache allocation").push([0;4]);self.index+=1;}else{self.stage+=1;self.index=0;}},
            _=>return Err(ValueError::invariant("invalid workspace phase")),
        }
        if retained>capacity{return Err(ValueError::invariant("workspace reservation exceeded its quote"));}Ok(Ok(Some(RetainedCloneProgress{copied_items:2,copied_bytes:bytes,retained_capacity_bytes:retained,..Default::default()})))
    }
    /// 📤️ Transfers every fully initialized buffer to the decoder owner.
    pub fn finish(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(OwnedWorkspaceParts,RetainedCloneProgress)>,WorkspaceError>,ValueError>{
        if cancelled{return Ok(Err(WorkspaceError::Cancelled));}if !input.as_ref().is_some_and(Self::ready){return Ok(Err(WorkspaceError::NotReady));}let bytes=size_of::<Option<Self>>()+size_of::<OwnedWorkspaceParts>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}let Self{source,info,rosters,pixels,cache,output,..}=input.take().unwrap();Ok(Ok(Some((OwnedWorkspaceParts{source:source.unwrap(),info,rosters,pixels,cache,output},RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
    /// ♻️ Starts explicit cleanup of every owned allocation, including the encoded source.
    pub fn begin_retire(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<RetainedCloneProgress>,WorkspaceError>,ValueError>{
        if cancelled{return Ok(Err(WorkspaceError::Cancelled));}if self.retiring{return Ok(Err(WorkspaceError::NotReady));}let bytes=size_of::<bool>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}self.retiring=true;Ok(Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))
    }
    /// 🧹️ Releases one allocation under its exact release-byte grant.
    pub fn retire(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<RetainedCloneProgress>,WorkspaceError>,ValueError>{
        if cancelled{return Ok(Err(WorkspaceError::Cancelled));}if !self.retiring||self.retired==9{return Ok(Err(WorkspaceError::NotReady));}let released=self.next_retire_release();let bytes=size_of::<Vec<u8>>()+size_of::<u8>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_release_bytes<released||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}
        match self.retired{0=>drop(self.source.take()),1..=5=>drop(std::mem::take(&mut self.rosters[usize::from(self.retired-1)])),6=>drop(std::mem::take(&mut self.pixels)),7=>drop(self.cache.take()),_=>drop(std::mem::take(&mut self.output))}self.retired+=1;Ok(Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,released_bytes:released,..Default::default()})))
    }
}
