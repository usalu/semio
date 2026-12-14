//! 🔐️ Funded output custody without retained references into owned Huffman tables.
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};
use super::{OutputError,OutputTurn,Vp8lOutputStore};
use super::super::{OwnedVp8lLiteralCursor,owned::LiteralState,backref::{BackrefState,Vp8lBackrefCursor},cache::ColorCache,Vp8lLiteralCursor};

/// 🧵️ Owns literal state and borrows only the external destination and cache.
pub struct OwnedVp8lOutputStore<'s,'d,'c,'b> {
    literal:OwnedVp8lLiteralCursor<'s>,destination:&'d mut [[u8;4]],cache:Option<&'c mut ColorCache<'b>>,
    written:usize,backref:Option<BackrefState>,copy_remaining:usize,copy_distance:usize,copy_end_bit:usize,
    failure:Option<OutputError>,subtract_green_position:Option<usize>,cache_pending:bool,
}
impl<'s,'d,'c,'b> OwnedVp8lOutputStore<'s,'d,'c,'b>{
    /// 🎟️ Moves the literal phase into exact caller-owned output custody.
    pub fn admit(input:&mut Option<OwnedVp8lLiteralCursor<'s>>,destination:&'d mut [[u8;4]],cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,OutputError>,ValueError>{Self::admit_inner(input,destination,None,cancelled,effect)}
    /// 🗃️ Moves the literal phase and pins a freshly initialized cache.
    pub fn admit_cached(input:&mut Option<OwnedVp8lLiteralCursor<'s>>,destination:&'d mut [[u8;4]],cache:&'c mut ColorCache<'b>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,OutputError>,ValueError>{Self::admit_inner(input,destination,Some(cache),cancelled,effect)}
    fn admit_inner(input:&mut Option<OwnedVp8lLiteralCursor<'s>>,destination:&'d mut [[u8;4]],cache:Option<&'c mut ColorCache<'b>>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,OutputError>,ValueError>{
        if cancelled{return Ok(Err(OutputError::Cancelled));}let Some(literal)=input.as_ref() else{return Ok(Err(OutputError::Mismatch));};
        let cursor=literal.view();
        if destination.len()!=cursor.total||cursor.emitted!=0||cursor.channel!=0||cursor.depth!=0||cursor.code!=0||cursor.failure.is_some()||cursor.complete||match &cache{Some(cache)=>!cache.fresh()||cache.bits()!=cursor.cache_bits,None=>cursor.cache_bits!=0}{return Ok(Err(OutputError::Mismatch));}
        let bytes=size_of::<Option<OwnedVp8lLiteralCursor<'_>>>()+size_of::<Self>();let grant=effect.grant();
        if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(Ok(None));}
        let owner=Self{literal:input.take().expect("validated literal"),destination,cache,written:0,backref:None,copy_remaining:0,copy_distance:0,copy_end_bit:0,failure:None,subtract_green_position:None,cache_pending:false};
        Ok(Ok(Some((owner,RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn written_pixels(&self)->usize{self.written}
    pub fn position_bits(&self)->usize{self.literal.position_bits()}
    pub fn failure(&self)->Option<OutputError>{self.failure}
    fn reconstruction_complete(&self)->bool{self.literal.complete()&&self.written==self.destination.len()&&!self.cache_pending&&self.failure.is_none()}
    pub fn complete(&self)->bool{self.reconstruction_complete()&&self.subtract_green_position.is_none_or(|position|position==self.destination.len())}
    /// ▶️ Pays one transient output turn and stores only owned scalar child state.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<OutputTurn>,OutputError>,ValueError>{
        if cancelled{return Ok(Err(OutputError::Cancelled));}if self.reconstruction_complete()||self.failure.is_some(){return Ok(Ok(None));}
        let own=2*size_of::<LiteralState>()+2*size_of::<BackrefState>()+256;
        let child=size_of::<Vp8lOutputStore<'_,'_,'_,'_,'_,'_,'_>>()+2*size_of::<Vp8lLiteralCursor<'_,'_,'_>>()+size_of::<Vp8lBackrefCursor<'_,'_,'_>>()+256;
        let grant=effect.grant();if grant.maximum_items<4||grant.maximum_copy_bytes<own+child||grant.maximum_depth<1||effect.remaining_work_units()?<6||!effect.performed(1)?{return Ok(Ok(None));}
        let mut literal=self.literal.view();let backref=self.backref.map(|state|state.bind(self.literal.source(),self.literal.distance_tree()));
        let mut cursor=Vp8lOutputStore{literal:&mut literal,destination:&mut *self.destination,cache:self.cache.as_deref_mut(),written:self.written,backref,copy_remaining:self.copy_remaining,copy_distance:self.copy_distance,copy_end_bit:self.copy_end_bit,failure:self.failure,subtract_green_position:self.subtract_green_position,cache_pending:self.cache_pending};
        let mut turn=match cursor.advance(false,effect)?{Ok(Some(turn))=>turn,Ok(None)=>return Err(ValueError::invariant("funded owned output turn stalled")),Err(error)=>return Ok(Err(error))};
        self.written=cursor.written;self.backref=cursor.backref.as_ref().map(BackrefState::capture);self.copy_remaining=cursor.copy_remaining;self.copy_distance=cursor.copy_distance;self.copy_end_bit=cursor.copy_end_bit;self.failure=cursor.failure;self.subtract_green_position=cursor.subtract_green_position;self.cache_pending=cursor.cache_pending;
        drop(cursor);let state=LiteralState::capture(&literal);drop(literal);self.literal.restore(state);
        turn.progress.copied_items+=1;turn.progress.copied_bytes+=own;
        Ok(Ok(Some(turn)))
    }
    /// 🎟️ Starts the paid subtract-green inverse after encoded reconstruction and cache completion.
    pub fn begin_subtract_green(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<RetainedCloneProgress>,OutputError>,ValueError>{
        if cancelled{return Ok(Err(OutputError::Cancelled));}if !self.reconstruction_complete()||self.subtract_green_position.is_some(){return Ok(Err(OutputError::Mismatch));}
        let bytes=size_of::<Option<usize>>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}
        self.subtract_green_position=Some(0);Ok(Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))
    }
    /// 🎨 Pays and applies one inverse pixel.
    pub fn advance_subtract_green(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<OutputTurn>,OutputError>,ValueError>{
        if cancelled{return Ok(Err(OutputError::Cancelled));}let Some(position)=self.subtract_green_position else{return Ok(Err(OutputError::Mismatch));};if position==self.destination.len(){return Ok(Ok(None));}
        let bytes=size_of::<Option<usize>>()+size_of::<[u8;4]>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<4||!effect.performed(4)?{return Ok(Ok(None));}
        super::super::super::subtract_green::inverse(&mut self.destination[position]);self.subtract_green_position=Some(position+1);
        Ok(Ok(Some(OutputTurn{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()},written:position+1,complete:self.complete(),failure:None})))
    }
    /// 📤️ Returns the owned literal phase and abandons any unfinished output progress.
    pub fn take_literal(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(OwnedVp8lLiteralCursor<'s>,RetainedCloneProgress)>,OutputError>,ValueError>{
        if cancelled{return Ok(Err(OutputError::Cancelled));}if input.is_none(){return Ok(Err(OutputError::Mismatch));}
        let bytes=size_of::<Option<Self>>()+size_of::<OwnedVp8lLiteralCursor<'_>>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(Ok(None));}
        let Self{literal,..}=input.take().expect("present output");Ok(Ok(Some((literal,RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
}
