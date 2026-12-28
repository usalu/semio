//! 🌳️ Nested borrowed records use only caller-admitted typed frame slots.
use super::*;
use super::record::BorrowedScalarRecordCursor;

/// 🧱️ One typed traversal frame, held in the caller's already-admitted storage.
pub struct BorrowedRecordFrame{cursor:BorrowedScalarRecordCursor,spec:R,segment:[usize;5],segment_len:usize,prefix_len:usize}
/// 🧵️ Retains original source identity and a frontier into caller-owned frame slots.
pub struct BorrowedRecordTree{identity:Option<usize>,frame_base:Option<usize>,root:Option<R>,depth:usize,started:bool,closed:bool,written:usize}
/// 🧾️ Reports the actual output prefix and the minimum caller-owned frame count.
#[derive(Default,Debug)]
pub struct BorrowedRecordTreeProgress{pub written_bytes:usize,pub complete:bool,pub required_frames:usize}
/// ⚠️ Preserves the refusal, initialized output prefix and a separate settlement refusal.
#[derive(Debug)]
pub struct BorrowedRecordTreeFailure{pub reason:ValueError,pub written_bytes:usize,pub settlement:Option<ValueError>}
struct PrefixSource<'a>{source:&'a dyn FieldProjectionSource,parents:&'a[Option<BorrowedRecordFrame>],segment:[usize;5],segment_len:usize,prefix_len:usize}
impl PrefixSource<'_>{
    fn full_path(&self,path:&[usize])->Result<([usize;64],usize),ValueError>{
        let length=self.prefix_len.checked_add(path.len()).ok_or_else(||ValueError::literal(ValueRefusalKind::DepthLimit,"borrowed record source path overflows"))?;
        if length>=64{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"borrowed record source path exceeds canonical depth"))}
        let mut full=[0usize;64];let mut offset=0usize;
        for parent in self.parents.iter().skip(1){let parent=parent.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed record parent frame is absent"))?;let end=offset.checked_add(parent.segment_len).filter(|end|*end<=self.prefix_len&&parent.segment_len<=5).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed record parent segment changed"))?;full[offset..end].copy_from_slice(&parent.segment[..parent.segment_len]);offset=end;}
        let end=offset.checked_add(self.segment_len).filter(|end|*end<=self.prefix_len&&self.segment_len<=5).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed record active segment changed"))?;full[offset..end].copy_from_slice(&self.segment[..self.segment_len]);offset=end;
        if offset!=self.prefix_len{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed record frame prefix changed"))}
        full[offset..length].copy_from_slice(path);Ok((full,length))
    }
}
impl FieldProjectionSource for PrefixSource<'_>{
    fn projection_identity(&self)->usize{self.source.projection_identity()}
    fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{let(full,length)=self.full_path(path)?;self.source.projection_view(&full[..length])}
    fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{let(full,length)=self.full_path(path)?;self.source.projection_key(&full[..length],index)}
    fn projection_key_view(&self,path:&[usize],index:usize)->Result<semio_framework_dsl_record_emission::native_encoding::TextReadView<'_>,ValueError>{let(full,length)=self.full_path(path)?;self.source.projection_key_view(&full[..length],index)}
    fn projection_work_demand(&self,path:&[usize])->Result<u64,ValueError>{let(full,length)=self.full_path(path)?;self.source.projection_work_demand(&full[..length])}
    fn projection_key_work_demand(&self,path:&[usize],index:usize)->Result<u64,ValueError>{let(full,length)=self.full_path(path)?;self.source.projection_key_work_demand(&full[..length],index)}
    fn projection_view_funded<'a>(&'a self,path:&[usize],effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<V<'a>>,ValueError>{let(full,length)=self.full_path(path)?;self.source.projection_view_funded(&full[..length],effect)}
    fn projection_key_view_funded<'a>(&'a self,path:&[usize],index:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<semio_framework_dsl_record_emission::native_encoding::TextReadView<'a>>,ValueError>{let(full,length)=self.full_path(path)?;self.source.projection_key_view_funded(&full[..length],index,effect)}
}
impl Default for BorrowedRecordTree{
    fn default()->Self{Self{identity:None,frame_base:None,root:None,depth:0,started:false,closed:false,written:0}}
}
impl BorrowedRecordTree{
    fn failure(reason:ValueError,written_bytes:usize,settlement:Option<ValueError>)->BorrowedRecordTreeFailure{BorrowedRecordTreeFailure{reason,written_bytes,settlement}}
    fn invalid(message:&'static str)->BorrowedRecordTreeFailure{Self::failure(ValueError::literal(ValueRefusalKind::InvariantViolated,message),0,None)}
    /// 📏️ Quotes the actual typed capacity of a caller-owned frame slice.
    pub fn frame_storage_bytes(count:usize)->Result<usize,ValueError>{std::mem::size_of::<Option<BorrowedRecordFrame>>().checked_mul(count).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"borrowed record frame storage overflows"))}
    /// 📍️ Reports the total output bytes initialized by this tree.
    pub fn emitted_bytes(&self)->usize{self.written}
    /// 🍂️ Reports that every caller frame has been paid closed.
    pub fn terminal_is_empty(&self)->bool{self.closed&&!self.started}
    /// 📏️ Quotes the next initialized output span of the active frame.
    pub fn next_output_byte_demand(&self,frames:&[Option<BorrowedRecordFrame>])->Result<usize,ValueError>{if !self.started{return Ok(0)}if self.frame_base!=Some(frames.as_ptr() as usize){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed record frame storage changed"))}let frame=frames.get(self.depth).and_then(Option::as_ref).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed record active frame is absent"))?;Ok(frame.cursor.next_output_byte_demand())}
    /// ⏱️ Advances one real frame, source or output action without allocating frame storage.
    pub fn advance(&mut self,source:&dyn FieldProjectionSource,spec:R,frames:&mut[Option<BorrowedRecordFrame>],output:&mut[u8],control:&mut NativeEncodeControl<'_>)->Result<BorrowedRecordTreeProgress,BorrowedRecordTreeFailure>{
        if self.closed{return Err(Self::invalid("borrowed record tree is closed"))}
        if self.started&&(self.identity!=Some(source.projection_identity())||self.frame_base!=Some(frames.as_ptr() as usize)||self.root.is_some_and(|old|old.fields.as_ptr()!=spec.fields.as_ptr()||old.fields.len()!=spec.fields.len()||old.keyword!=spec.keyword||old.layout!=spec.layout)){return Err(Self::invalid("borrowed record tree source or schema changed"))}
        if !self.started{
            if frames.is_empty(){return Ok(BorrowedRecordTreeProgress{required_frames:1,..Default::default()})}
            if frames[0].is_some(){return Err(Self::invalid("borrowed record root slot is occupied"))}
            control.checkpoint().map_err(|error|Self::failure(error,0,None))?;
            if !control.prepare_work(1).map_err(|error|Self::failure(error,0,None))?{return Ok(BorrowedRecordTreeProgress{required_frames:1,..Default::default()})}
            frames[0]=Some(BorrowedRecordFrame{cursor:BorrowedScalarRecordCursor::default(),spec,segment:[0;5],segment_len:0,prefix_len:0});
            self.identity=Some(source.projection_identity());self.frame_base=Some(frames.as_ptr() as usize);self.root=Some(spec);self.started=true;
            control.commit_work(1).map_err(|error|Self::failure(error,0,None))?;
            return Ok(BorrowedRecordTreeProgress{required_frames:1,..Default::default()})
        }
        let frame=frames.get(self.depth).and_then(Option::as_ref).ok_or_else(||Self::invalid("borrowed record active frame is absent"))?;
        if frame.cursor.terminal_is_empty(){
            if self.depth==0{return Err(Self::invalid("borrowed record root frame closed before tree retirement"))}
            control.checkpoint().map_err(|error|Self::failure(error,0,None))?;
            if !control.prepare_work(1).map_err(|error|Self::failure(error,0,None))?{return Ok(BorrowedRecordTreeProgress{required_frames:self.depth+1,..Default::default()})}
            let child=frames[self.depth].take().unwrap();let context=child.cursor.format_context();self.depth-=1;
            frames[self.depth].as_mut().unwrap().cursor.finish_child(context.0,context.1,context.2);
            control.commit_work(1).map_err(|error|Self::failure(error,0,None))?;
            return Ok(BorrowedRecordTreeProgress{required_frames:self.depth+1,..Default::default()})
        }
        if frame.cursor.is_complete(){
            if self.depth==0{return Ok(BorrowedRecordTreeProgress{complete:true,required_frames:1,..Default::default()})}
            frames[self.depth].as_mut().unwrap().cursor.close(control).map_err(|error|Self::failure(error,0,None))?;
            return Ok(BorrowedRecordTreeProgress{required_frames:self.depth+1,..Default::default()})
        }
        if let Some((child,segment,segment_len,line_open,glued,indent))=frame.cursor.child_request(){
            let needed=self.depth+2;if frames.len()<needed{return Ok(BorrowedRecordTreeProgress{required_frames:needed,..Default::default()})}
            if frames[self.depth+1].is_some(){return Err(Self::invalid("borrowed record child slot is occupied"))}
            let prefix_len=frame.prefix_len;
            if prefix_len+segment_len>=64{return Err(Self::failure(ValueError::literal(ValueRefusalKind::DepthLimit,"borrowed record source path exceeds canonical depth"),0,None))}
            control.checkpoint().map_err(|error|Self::failure(error,0,None))?;
            if !control.prepare_work(1).map_err(|error|Self::failure(error,0,None))?{return Ok(BorrowedRecordTreeProgress{required_frames:needed,..Default::default()})}
            frames[self.depth+1]=Some(BorrowedRecordFrame{cursor:BorrowedScalarRecordCursor::nested(line_open,glued,indent),spec:child,segment,segment_len,prefix_len:prefix_len+segment_len});self.depth+=1;
            control.commit_work(1).map_err(|error|Self::failure(error,0,None))?;
            return Ok(BorrowedRecordTreeProgress{required_frames:needed,..Default::default()})
        }
        let (parents,active)=frames.split_at_mut(self.depth);let frame=active[0].as_mut().unwrap();
        if frame.cursor.next_output_byte_demand()!=0&&self.written==usize::MAX{return Err(Self::failure(ValueError::literal(ValueRefusalKind::WorkLimit,"borrowed record output length overflow"),0,None))}
        let projected=PrefixSource{source,parents,segment:frame.segment,segment_len:frame.segment_len,prefix_len:frame.prefix_len};
        let turn=match frame.cursor.advance(&projected,frame.spec,output,control){
            Ok(turn)=>turn,
            Err(failure)=>{self.written+=failure.written_bytes;return Err(Self::failure(failure.reason,failure.written_bytes,failure.settlement))}
        };
        self.written+=turn.written_bytes;
        Ok(BorrowedRecordTreeProgress{written_bytes:turn.written_bytes,complete:self.depth==0&&turn.complete,required_frames:self.depth+1})
    }
    /// 🍂️ Pays each child and slot retirement while leaving frame storage with its caller.
    pub fn close(&mut self,frames:&mut[Option<BorrowedRecordFrame>],control:&mut NativeEncodeControl<'_>)->Result<bool,ValueError>{
        if self.terminal_is_empty(){return Ok(true)}
        if !self.started{control.checkpoint()?;if !control.prepare_work(1)?{return Ok(false)}self.closed=true;control.commit_work(1)?;return Ok(true)}
        if self.frame_base!=Some(frames.as_ptr() as usize){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed record frame storage changed"))}
        let frame=frames.get_mut(self.depth).and_then(Option::as_mut).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"borrowed record close frame is absent"))?;
        if !frame.cursor.terminal_is_empty(){frame.cursor.close(control)?;return Ok(false)}
        control.checkpoint()?;if !control.prepare_work(1)?{return Ok(false)}
        frames[self.depth]=None;
        if self.depth==0{self.started=false;self.closed=true;self.identity=None;self.frame_base=None;self.root=None}else{self.depth-=1}
        control.commit_work(1)?;Ok(self.terminal_is_empty())
    }
}

#[cfg(test)]
#[path="🧪️tests/tree.rs"]
mod tests;
