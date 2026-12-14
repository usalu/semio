//! 🎒️ Durable output custody composes the shared retained codec and declared semio framing.
use super::*;
use ::pack::record::BorrowedPackDocumentCursor;
use semio_framework_dsl_record::{BorrowedDslRecord,native_encoding::FieldProjectionSource};

#[derive(Default)]
pub struct DurablePackOutputV1 { cursor:Option<Box<BorrowedPackDocumentCursor>>, output:Option<Vec<u8>>, prefix:usize, phase:u8 }
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
impl DurablePackOutputV1 {
    pub fn next_demand(&self)->Result<RetirementDemand,ValueError>{
        Ok(match self.phase {
            0=>RetirementDemand{capacity_bytes:size_of::<BorrowedPackDocumentCursor>(),..copy(size_of::<BorrowedPackDocumentCursor>()+size_of::<Option<Box<BorrowedPackDocumentCursor>>>()+size_of::<u8>()+size_of::<usize>())},
            1 if self.cursor.as_ref().unwrap().output_len().is_some()=>copy(size_of::<u8>()),
            1|4=>{let cursor=self.cursor.as_ref().unwrap();RetirementDemand{capacity_bytes:cursor.next_capacity_byte_demand()?,copy_bytes:cursor.next_copy_byte_demand()?+usize::from(self.phase==4),depth:cursor.next_depth_demand()?+1,..Default::default()}},
            2=>RetirementDemand{capacity_bytes:self.cursor.as_ref().unwrap().output_len().unwrap().checked_add(self.prefix).ok_or_else(||invalid("durable Pack total length overflow"))?,..copy(size_of::<Vec<u8>>()+size_of::<u8>())},
            3=>copy(1+size_of::<usize>()),
            5=>{let mut demand=self.cursor.as_ref().unwrap().retirement_demands()?;demand.depth+=1;Ok::<_,ValueError>(demand)?},
            6=>RetirementDemand{release_bytes:size_of::<BorrowedPackDocumentCursor>(),..copy(size_of::<Option<Box<BorrowedPackDocumentCursor>>>()+size_of::<u8>())},
            _=>Default::default(),
        })
    }
    pub fn advance<T:BorrowedDslRecord+FieldProjectionSource>(&mut self,source:&T,envelope:&str,maximum:usize,grant:RetainedCloneGrant,native:&mut NativeEncodeControl<'_>)->Result<RetainedCloneProgress,ValueError>{
        self.advance_source(source,T::RECORD,envelope,maximum,grant,native)
    }
    /// 📦️ Drives the authored borrowed source and declaration supplied by the snapshot owner.
    pub fn advance_view(&mut self,view:semio_os_store_text_io::OriginalSnapshotPackView<'_>,maximum:usize,grant:RetainedCloneGrant,native:&mut NativeEncodeControl<'_>)->Result<RetainedCloneProgress,ValueError>{
        self.advance_source(view.source,view.spec,view.envelope,maximum,grant,native)
    }
    fn advance_source(&mut self,source:&dyn FieldProjectionSource,spec:semio_framework_dsl_record::BorrowedRecordSpec,envelope:&str,maximum:usize,grant:RetainedCloneGrant,native:&mut NativeEncodeControl<'_>)->Result<RetainedCloneProgress,ValueError>{
        if self.ready(){return Ok(Default::default());}
        let demand=self.next_demand()?;if !permit(demand,grant){return Ok(Default::default());}native.checkpoint()?;
        let mut receipt=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
        match self.phase {
            0=>{self.prefix=semio_os_semio::declared_envelope_prefix_len(envelope,semio_os_semio::Component::Pack,1)?;let ceiling=maximum.checked_sub(self.prefix).ok_or_else(||invalid("durable envelope exceeds output ceiling"))?;native.admit_turn_capacity(grant.maximum_capacity_bytes)?;native.charge(size_of::<BorrowedPackDocumentCursor>())?;self.cursor=Some(Box::new(BorrowedPackDocumentCursor::with_maximum_file_len(ceiling).with_maximum_body_len(maximum).with_maximum_source_depth(DURABLE_OWNED_GROUP_JSON_MAX_DEPTH)));self.phase=1;receipt.retained_capacity_bytes=size_of::<BorrowedPackDocumentCursor>();},
            1 if self.cursor.as_ref().unwrap().output_len().is_some()=>self.phase=2,
            1|4=>{
                let emitting=self.phase==4;let cursor=self.cursor.as_mut().unwrap();
                let chunk=if emitting{grant.maximum_copy_bytes.saturating_sub(cursor.next_copy_byte_demand()?).clamp(1,DURABLE_CANONICAL_CHUNK_BYTES)}else{0};
                let mut buffer=[0u8;DURABLE_CANONICAL_CHUNK_BYTES];
                let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-chunk,maximum_depth:grant.maximum_depth-1,..grant};
                let work=cursor.next_work_demand()?;
                let mut outcome=None;
                for events in [DURABLE_PACK_BATCH_EVENTS,DURABLE_PACK_FALLBACK_EVENTS,1]{
                    outcome=native.with_effect(child,work.saturating_add(events-1),|_,effect|cursor.advance_batch(source,spec,&mut buffer[..chunk],effect,events as usize,||false))?;
                    if outcome.is_some(){break;}
                }
                let Some(outcome)=outcome else{return Ok(Default::default())};
                let step=match outcome{Ok(step)=>step,Err(failure)=>{let mut progress=failure.reason.retained_progress();if failure.written_bytes!=0{if !emitting||failure.written_bytes>chunk{return Err(invalid("durable Pack refusal exposed an invalid output prefix").with_retained_progress(progress));}let output=self.output.as_mut().unwrap();if output.len()+failure.written_bytes>output.capacity(){return Err(invalid("durable Pack refusal exceeded measured output").with_retained_progress(progress));}output.extend_from_slice(&buffer[..failure.written_bytes]);progress.copied_bytes+=failure.written_bytes;}return Err(failure.reason.with_retained_progress(progress));}};
                receipt=step.progress;
                if step.written_bytes!=0{let output=self.output.as_mut().unwrap();if step.written_bytes>chunk||output.len()+step.written_bytes>output.capacity(){return Err(invalid("durable Pack changed its measured output length").with_retained_progress(receipt));}output.extend_from_slice(&buffer[..step.written_bytes]);receipt.copied_bytes+=step.written_bytes;}
                if step.complete{self.phase=5;}
            },
            2=>{native.admit_turn_capacity(grant.maximum_capacity_bytes)?;self.output=Some(native.allocate_vec(demand.capacity_bytes)?);self.phase=3;receipt.retained_capacity_bytes=demand.capacity_bytes;},
            3=>{let output=self.output.as_mut().unwrap();let mut run=0;while run<grant.maximum_copy_bytes-size_of::<usize>()&&run<DURABLE_CANONICAL_CHUNK_BYTES{let Some(byte)=semio_os_semio::declared_binary_prefix_byte(envelope,semio_os_semio::Component::Pack,1,output.len())?else{break};output.push(byte);run+=1;}if run==0{self.phase=4;}receipt.copied_bytes+=run.saturating_sub(1);},
            5=>{let cursor=self.cursor.as_mut().unwrap();let work=cursor.next_close_work_demand();let Some(outcome)=native.with_effect(RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant},work,|_,effect|cursor.close(effect))? else{return Ok(Default::default())};let step=outcome.map_err(|failure|failure.reason)?;receipt=step.progress;if step.complete{self.phase=6;}},
            6=>{self.cursor=None;self.phase=7;receipt.released_bytes=size_of::<BorrowedPackDocumentCursor>();},
            _=>return Err(invalid("durable Pack caller has an invalid frontier")),
        }
        if !receipt.fits(grant){return Err(invalid("durable Pack child exceeded original grant").with_retained_progress(receipt));}Ok(receipt)
    }
    pub fn ready(&self)->bool{self.phase==7&&self.output.is_some()}
    pub fn next_take_demand(&self)->RetirementDemand{copy(size_of::<Option<Vec<u8>>>()+size_of::<u8>())}
    pub fn take(&mut self,grant:RetainedCloneGrant)->Option<(Vec<u8>,RetainedCloneProgress)>{let demand=self.next_take_demand();if !self.ready()||!permit(demand,grant){return None;}self.phase=8;Some((self.output.take()?,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
    /// 🍂️ Quotes the selected child retirement action.
    pub fn next_close_work_demand(&self)->u64{self.cursor.as_ref().filter(|cursor|!cursor.terminal_is_empty()).map_or(1,|cursor|cursor.next_close_work_demand())}
    pub fn next_close_demand(&self)->Result<RetirementDemand,ValueError>{if self.cursor.as_ref().is_some_and(|cursor|!cursor.terminal_is_empty()){let mut demand=self.cursor.as_ref().unwrap().retirement_demands()?;demand.depth+=1;Ok(demand)}else{Ok(RetirementDemand{release_bytes:self.output.as_ref().map_or(0,Vec::capacity)+usize::from(self.cursor.is_some())*size_of::<BorrowedPackDocumentCursor>(),..copy(size_of::<Option<Vec<u8>>>()+size_of::<Option<Box<BorrowedPackDocumentCursor>>>()+size_of::<u8>())})}}
    pub fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{let grant=effect.grant();if self.terminal_is_empty(){return Ok(Default::default());}let demand=self.next_close_demand()?;if !permit(demand,grant){return Ok(Default::default());}if self.cursor.as_ref().is_some_and(|cursor|!cursor.terminal_is_empty()){return self.cursor.as_mut().unwrap().close(&mut effect.nested(RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant})).map(|step|step.progress).map_err(|failure|failure.reason);}if !effect.performed(1)?{return Ok(Default::default());}self.cursor=None;self.output=None;self.phase=8;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()})}
    pub fn terminal_is_empty(&self)->bool{self.phase==8&&self.output.is_none()&&self.cursor.is_none()}
}
impl Drop for DurablePackOutputV1 {fn drop(&mut self){assert!(std::thread::panicking()||(self.output.is_none()&&self.cursor.as_ref().is_none_or(|cursor|cursor.terminal_is_empty())),"durable Pack output must hand off or retire its exact children before Drop");}}
