//! 🧳️ Owned VP8L output workspace with transient field borrows.
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};
use super::{OutputError,OutputTurn,Vp8lOutputStore};
use super::super::{LiteralFeatures,OwnedVp8lLiteralCursor,owned::LiteralState,backref::{BackrefState,Vp8lBackrefCursor},cache::ColorCacheState,Vp8lLiteralCursor};
use super::super::super::huffman::Vp8lHuffman;

type Tables=[Vp8lHuffman<'static>;5];
/// 📦️ Returns each allocation and table to the normal image owner for funded cleanup.
pub struct OwnedOutputParts{pub source:Vec<u8>,pub pixels:Vec<[u8;4]>,pub cache:Option<Vec<[u8;4]>>,pub tables:Tables}
/// 🧵️ Owns all output workspace buffers and retains only scalar child snapshots.
pub struct OwnedOutputWorkspace{source:Vec<u8>,payload_start:usize,payload_end:usize,pixels:Vec<[u8;4]>,cache:Option<Vec<[u8;4]>>,cache_state:Option<ColorCacheState>,tables:Tables,literal:LiteralState,written:usize,backref:Option<BackrefState>,copy_remaining:usize,copy_distance:usize,copy_end_bit:usize,failure:Option<OutputError>,subtract_green_position:Option<usize>,cache_pending:bool}
impl OwnedOutputWorkspace{
    /// 🎟️ Moves the exact source, tables, pixel extent and optional cache into one owner.
    pub fn admit(source:&mut Option<Vec<u8>>,payload_start:usize,payload_end:usize,start:usize,tables:&mut Option<Tables>,pixels:&mut Option<Vec<[u8;4]>>,cache:&mut Option<Vec<[u8;4]>>,width:u32,height:u32,maximum_pixels:usize,features:LiteralFeatures,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,OutputError>,ValueError>{
        if cancelled{return Ok(Err(OutputError::Cancelled));}let (Some(src),Some(dst))=(source.as_ref(),pixels.as_ref()) else{return Ok(Err(OutputError::Mismatch));};let Some(payload)=src.get(payload_start..payload_end)else{return Ok(Err(OutputError::Mismatch));};let Some(end)=payload.len().checked_mul(8)else{return Ok(Err(OutputError::Mismatch));};let count=usize::try_from(u64::from(width)*u64::from(height)).ok();if count!=Some(dst.len())||tables.is_none()||features.cache_bits>11||match cache.as_ref(){Some(slots)=>features.cache_bits==0||slots.len()!=1usize<<features.cache_bits,None=>features.cache_bits!=0}{return Ok(Err(OutputError::Mismatch));}
        let own=size_of::<Self>()+size_of::<Option<Tables>>()+3*size_of::<Option<Vec<u8>>>();let child=size_of::<Option<Tables>>()+size_of::<OwnedVp8lLiteralCursor<'_>>()+size_of::<Vp8lLiteralCursor<'_,'_,'_>>();let grant=effect.grant();
        if grant.maximum_items<7||grant.maximum_copy_bytes<own+child||grant.maximum_depth<1||effect.remaining_work_units()?<(own+child) as u64+1{return Ok(Ok(None));}
        let (trees,state)={let (literal,_)=match OwnedVp8lLiteralCursor::admit(payload,start,end,tables,width,height,maximum_pixels,features,false,effect)?{Ok(Some(value))=>value,Ok(None)=>return Err(ValueError::invariant("funded workspace literal stalled")),Err(error)=>return Ok(Err(OutputError::Literal(error)))};literal.split()};
        if !effect.performed(own as u64)?{return Err(ValueError::invariant("funded output workspace transfer stalled"));}
        let owner=Self{source:source.take().unwrap(),payload_start,payload_end,pixels:pixels.take().unwrap(),cache:cache.take(),cache_state:(features.cache_bits!=0).then(||ColorCacheState::new(features.cache_bits)),tables:trees,literal:state,written:0,backref:None,copy_remaining:0,copy_distance:0,copy_end_bit:0,failure:None,subtract_green_position:None,cache_pending:false};
        Ok(Ok(Some((owner,RetainedCloneProgress{copied_items:7,copied_bytes:own+child,..Default::default()}))))
    }
    pub fn frontier(&self)->(usize,usize,usize){(self.cache_state.map_or(0,|s|s.initialized()),self.written,self.literal.position())}
    fn reconstruction_complete(&self)->bool{self.literal.complete()&&self.written==self.pixels.len()&&!self.cache_pending&&self.failure.is_none()}
    pub fn complete(&self)->bool{self.reconstruction_complete()&&self.subtract_green_position.is_none_or(|position|position==self.pixels.len())}
    pub fn next_demand(&self)->(usize,usize,u64){let own=2*size_of::<LiteralState>()+2*size_of::<BackrefState>()+2*size_of::<ColorCacheState>()+256;let child=size_of::<Vp8lOutputStore<'_,'_,'_,'_,'_,'_,'_>>()+2*size_of::<Vp8lLiteralCursor<'_,'_,'_>>()+size_of::<Vp8lBackrefCursor<'_,'_,'_>>()+256;(4,own+child,6)}
    /// ▶️ Pays one cache initialization or one output/backreference turn.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<OutputTurn>,OutputError>,ValueError>{
        if cancelled{return Ok(Err(OutputError::Cancelled));}if self.reconstruction_complete()||self.failure.is_some(){return Ok(Ok(None));}
        let own=2*size_of::<LiteralState>()+2*size_of::<BackrefState>()+2*size_of::<ColorCacheState>()+256;let child=size_of::<Vp8lOutputStore<'_,'_,'_,'_,'_,'_,'_>>()+2*size_of::<Vp8lLiteralCursor<'_,'_,'_>>()+size_of::<Vp8lBackrefCursor<'_,'_,'_>>()+256;let grant=effect.grant();
        if grant.maximum_items<4||grant.maximum_copy_bytes<own+child||grant.maximum_depth<1||effect.remaining_work_units()?<6||!effect.performed(1)?{return Ok(Ok(None));}
        if let Some(state)=self.cache_state{let slots=self.cache.as_mut().expect("cache storage");if state.initialized()<slots.len(){let mut cache=state.bind(slots);let progress=match cache.initialize(false,effect)?{Ok(Some(p))=>p,Ok(None)=>return Err(ValueError::invariant("funded cache initialization stalled")),Err(error)=>return Ok(Err(OutputError::Cache(error)))};self.cache_state=Some(ColorCacheState::capture(&cache));return Ok(Ok(Some(OutputTurn{progress:RetainedCloneProgress{copied_items:progress.copied_items+1,copied_bytes:progress.copied_bytes+own,..Default::default()},written:self.written,complete:false,failure:None})));}}
        let payload=&self.source[self.payload_start..self.payload_end];let mut literal=self.literal.bind(payload,&self.tables);let backref=self.backref.map(|state|state.bind(payload,&self.tables[4]));let mut cache=self.cache_state.map(|state|state.bind(self.cache.as_mut().expect("cache storage")));
        let mut cursor=Vp8lOutputStore{literal:&mut literal,destination:&mut self.pixels,cache:cache.as_mut(),written:self.written,backref,copy_remaining:self.copy_remaining,copy_distance:self.copy_distance,copy_end_bit:self.copy_end_bit,failure:self.failure,subtract_green_position:self.subtract_green_position,cache_pending:self.cache_pending};
        let mut turn=match cursor.advance(false,effect)?{Ok(Some(turn))=>turn,Ok(None)=>return Err(ValueError::invariant("funded workspace output stalled")),Err(error)=>return Ok(Err(error))};
        self.written=cursor.written;self.backref=cursor.backref.as_ref().map(BackrefState::capture);self.copy_remaining=cursor.copy_remaining;self.copy_distance=cursor.copy_distance;self.copy_end_bit=cursor.copy_end_bit;self.failure=cursor.failure;self.subtract_green_position=cursor.subtract_green_position;self.cache_pending=cursor.cache_pending;
        drop(cursor);self.literal=LiteralState::capture(&literal);if let Some(cache)=cache.as_ref(){self.cache_state=Some(ColorCacheState::capture(cache));}turn.progress.copied_items+=1;turn.progress.copied_bytes+=own;Ok(Ok(Some(turn)))
    }
    /// 🎟️ Starts subtract-green after encoded-domain cache reconstruction.
    pub fn begin_subtract_green(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<RetainedCloneProgress>,OutputError>,ValueError>{
        if cancelled{return Ok(Err(OutputError::Cancelled));}if !self.reconstruction_complete()||self.subtract_green_position.is_some(){return Ok(Err(OutputError::Mismatch));}let bytes=size_of::<Option<usize>>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}self.subtract_green_position=Some(0);Ok(Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))
    }
    /// 🎨 Pays and applies one inverse pixel.
    pub fn advance_subtract_green(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<OutputTurn>,OutputError>,ValueError>{
        if cancelled{return Ok(Err(OutputError::Cancelled));}let Some(position)=self.subtract_green_position else{return Ok(Err(OutputError::Mismatch));};if position==self.pixels.len(){return Ok(Ok(None));}let bytes=size_of::<Option<usize>>()+size_of::<[u8;4]>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<4||!effect.performed(4)?{return Ok(Ok(None));}super::super::super::subtract_green::inverse(&mut self.pixels[position]);self.subtract_green_position=Some(position+1);Ok(Ok(Some(OutputTurn{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()},written:position+1,complete:self.complete(),failure:None})))
    }
    pub(crate) fn retirement_empty(&self)->bool{self.source.capacity()==0&&self.pixels.capacity()==0&&self.cache.is_none()}
    pub(crate) fn retirement_demand(&self)->crate::job::retire_one::Quote{if self.source.capacity()!=0{crate::job::retire_one::vector(&self.source)}else if self.pixels.capacity()!=0{crate::job::retire_one::vector(&self.pixels)}else{crate::job::retire_one::option_vector(&self.cache)}}
    pub(crate) fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if self.source.capacity()!=0{crate::job::retire_one::release_vec(&mut self.source,effect)}else if self.pixels.capacity()!=0{crate::job::retire_one::release_vec(&mut self.pixels,effect)}else{crate::job::retire_one::release_option_vec(&mut self.cache,effect)}}
    /// 📤️ Returns every owned allocation only after a complete output.
    pub fn finish(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(OwnedOutputParts,RetainedCloneProgress)>,OutputError>,ValueError>{Self::take(input,true,cancelled,effect)}
    /// 🛑️ Returns every owned allocation while abandoning unfinished output.
    pub fn abandon(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(OwnedOutputParts,RetainedCloneProgress)>,OutputError>,ValueError>{Self::take(input,false,cancelled,effect)}
    fn take(input:&mut Option<Self>,completed:bool,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(OwnedOutputParts,RetainedCloneProgress)>,OutputError>,ValueError>{
        if cancelled{return Ok(Err(OutputError::Cancelled));}if input.as_ref().is_none_or(|owner|completed&&!owner.complete()){return Ok(Err(OutputError::Mismatch));}let bytes=size_of::<Option<Self>>()+size_of::<OwnedOutputParts>();let grant=effect.grant();if grant.maximum_items<5||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(Ok(None));}let Self{source,pixels,cache,tables,..}=input.take().unwrap();Ok(Ok(Some((OwnedOutputParts{source,pixels,cache,tables},RetainedCloneProgress{copied_items:5,copied_bytes:bytes,..Default::default()}))))
    }
}
