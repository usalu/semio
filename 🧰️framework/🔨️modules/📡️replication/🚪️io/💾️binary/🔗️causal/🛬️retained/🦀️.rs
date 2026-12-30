//! 🛬️ A source-bound cursor exposes one canonical causal field per funded turn.
use semio_framework_replication_wire_core::{OriginalWireSourceIdentity,RetainedWireByteSource};
#[path="batch.rs"]
mod batch;
pub use batch::RetainedCausalBatchReceiver;
#[path="recipient.rs"]
mod recipient;
pub use recipient::RetainedCausalEnvelopeRecipient;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RetainedCausalField { Mutation,Document,Actor,Dependency,Observed,Target,DiffSchema,DiffPayload,InverseSchema,InversePayload,TransactionId,TransactionTool,Verb,Line,References }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RetainedCausalScalar { BatchCount,DependencyCount,ObservedFlag,TargetCount,TimestampActor,TimestampPhysical,TimestampLogical,Flags }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RetainedCausalToken { Field(RetainedCausalField,(usize,usize)),Scalar(RetainedCausalScalar,u64),EndEnvelope }

/// 🧭️ Traverses canonical batch fields while the caller retains the same immutable original source. This receiver is the
/// guest port, so one operation may carry up to the batch bound; what a peer sends is judged before it gets here.
#[derive(semio_framework_value::RetireOwned)]
pub enum RetainedCausalFieldDecoder { Text(semio_framework_replication_wire_core::RetainedWireFieldDecode), Bytes(semio_framework_replication_wire_core::RetainedWireBytesDecode) }

#[derive(Clone)]
pub struct RetainedCausalCursor { identity:OriginalWireSourceIdentity,limits:super::DocumentBackboneBatchLimitsV1,position:usize,phase:u8,remaining:usize,entries:usize,dependencies:usize,targets:usize,payload:usize,flags:u64,complete:bool,cancelled:bool,pending:Option<(RetainedCausalField,(usize,usize))>,receipt:Option<(RetainedCloneGrant,RetainedCloneProgress)> }
/// 🧹️ Retains the unique source-bound cursor until its paid inline close completes.
pub struct RetainedCausalCursorRetirement { original:Option<RetainedCausalCursor> }
impl semio_framework_value::retirement::RetireOwned for RetainedCausalCursor {
 type RetirementCursor=RetainedCausalCursorRetirement;
 fn retirement_ready(&self)->bool{self.receipt.is_none()}
 fn retirement_seed(self)->Self::RetirementCursor{RetainedCausalCursorRetirement{original:Some(self)}}
 fn controlled_retirement_supported()->bool{true}
}
impl semio_framework_value::retirement::RetirementCursor for RetainedCausalCursorRetirement {
 semio_framework_value::native_retirement_reply!();
 fn next_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:if self.original.is_some(){std::mem::size_of::<Option<RetainedCausalCursor>>()}else{0},depth:usize::from(self.original.is_some()),..Default::default()})}
 fn terminal_is_empty(&self)->bool{self.original.is_none()}
 fn next_close_byte_demand(&self)->Option<usize>{Some(0)}
 fn next_birth_bytes(&self,_:usize)->Option<usize>{Some(0)}
 fn terminal_release_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self>())}
}
impl RetainedCausalCursorRetirement {
 fn close_step(&mut self,_:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::retirement::RetirementStep{
  use semio_framework_value::retirement::{RetirementCursor,RetirementStep};
  if self.original.is_none(){return RetirementStep::Complete(0)}
  let demand=self.next_demand(0).expect("inline causal cursor demand");if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.maximum_work_units()==0{return RetirementStep::BudgetExhausted}
  let work=match semio_framework_value::retirement::record_retirement_work(effect,1){Ok(work)=>work,Err((error,work))=>return RetirementStep::Failure(error.into(),work)};
  self.original=None;RetirementStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},work)
 }
}
semio_framework_value::artifact_retire_leaf!(RetainedCausalField);
semio_framework_value::artifact_retire_leaf!(RetainedCausalScalar);
semio_framework_value::artifact_retire_leaf!(RetainedCausalToken);
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
impl RetainedCausalCursor {
    pub fn new<S:RetainedWireByteSource+?Sized>(source:&S)->Result<Self,ValueError>{Self::with_limits(source,Default::default())}
    /// 📏️ Captures one complete local policy, bounded by the ordinary hot-port ceiling.
    pub fn with_limits<S:RetainedWireByteSource+?Sized>(source:&S,limits:super::DocumentBackboneBatchLimitsV1)->Result<Self,ValueError>{
        let ceiling=super::DocumentBackboneBatchLimitsV1::default();
        if limits.maximum_bytes>ceiling.maximum_bytes||limits.maximum_envelopes>ceiling.maximum_envelopes||limits.maximum_dependencies_per_envelope>ceiling.maximum_dependencies_per_envelope||limits.maximum_total_dependencies>ceiling.maximum_total_dependencies||limits.maximum_target_segments_per_envelope>ceiling.maximum_target_segments_per_envelope||limits.maximum_total_target_segments>ceiling.maximum_total_target_segments||limits.maximum_identifier_bytes>ceiling.maximum_identifier_bytes||limits.maximum_schema_bytes>ceiling.maximum_schema_bytes||limits.maximum_payload_bytes>ceiling.maximum_payload_bytes{return Err(invalid("causal batch policy exceeds ceiling"))}
        let identity=source.original_source_identity();if identity.extent>limits.maximum_bytes{return Err(invalid("causal batch exceeds byte limit"))}Ok(Self{identity,limits,position:0,phase:0,remaining:0,entries:0,dependencies:0,targets:0,payload:0,flags:0,complete:false,cancelled:false,pending:None,receipt:None})
    }
    pub fn demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:usize::from(!self.complete&&!self.cancelled),..Default::default()}}
    pub fn is_complete(&self)->bool{self.complete&&self.receipt.is_none()}
    pub fn take_receipt(&mut self)->Option<(RetainedCloneGrant,RetainedCloneProgress)>{self.receipt.take()}
    pub fn cancel(&mut self){self.cancelled=true;self.pending=None}
    pub fn is_cancelled(&self)->bool{self.cancelled}
    pub fn field_demands(&self)->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<RetainedCausalFieldDecoder>(),depth:usize::from(self.pending.is_some()),..Default::default()}}
    /// 📥️ Transfers the exact pending field to its retained decoder without copying source bytes.
    pub fn take_field<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,recipient:&mut Option<RetainedCausalFieldDecoder>,grant:RetainedCloneGrant)->Result<bool,ValueError>{
        if source.original_source_identity()!=self.identity{return Err(invalid("causal cursor source changed"))}let Some((kind,range))=self.pending else{return Ok(false)};if self.receipt.is_some()||recipient.is_some()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<self.field_demands().copy_bytes{return Ok(false)}
        let owner=match kind{RetainedCausalField::DiffPayload|RetainedCausalField::InversePayload=>RetainedCausalFieldDecoder::Bytes(semio_framework_replication_wire_core::RetainedWireBytesDecode::new_range(source,range)?),_=>RetainedCausalFieldDecoder::Text(semio_framework_replication_wire_core::RetainedWireFieldDecode::new_range(source,range,true)?)};*recipient=Some(owner);self.pending=None;self.receipt=Some((grant,RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<RetainedCausalFieldDecoder>(),..Default::default()}));Ok(true)
    }
    fn varint<S:RetainedWireByteSource+?Sized>(&mut self,source:&S)->Result<u64,ValueError>{let mut pos=self.position;let mut result=0u64;for shift in (0..70).step_by(7){let b=source.byte_at(pos).ok_or_else(||invalid("truncated causal varint"))?;pos+=1;if shift==63&&b>1{return Err(invalid("causal varint overflow"))}result|=u64::from(b&127)<<shift;if b&128==0{if shift!=0&&b==0{return Err(invalid("nonminimal causal varint"))}self.position=pos;return Ok(result)}}Err(invalid("causal varint overflow"))}
    fn field<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,kind:RetainedCausalField,maximum:usize)->Result<RetainedCausalToken,ValueError>{let before=self.position;let length=self.varint(source)?;let length=usize::try_from(length).map_err(|_|invalid("causal field length overflow"))?;let end=self.position.checked_add(length).filter(|end|*end<=self.identity.extent).ok_or_else(||invalid("truncated causal field"))?;if length>maximum{self.position=before;return Err(invalid("causal field exceeds limit"))}let start=self.position;self.position=end;Ok(RetainedCausalToken::Field(kind,(start,end)))}
    pub fn advance<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,grant:RetainedCloneGrant)->Result<Option<RetainedCausalToken>,ValueError>{let mut next=self.clone();let result=next.advance_inner(source,grant)?;*self=next;Ok(result)}
    fn advance_inner<S:RetainedWireByteSource+?Sized>(&mut self,source:&S,grant:RetainedCloneGrant)->Result<Option<RetainedCausalToken>,ValueError>{
        if source.original_source_identity()!=self.identity{return Err(invalid("causal cursor source changed"))}if self.cancelled||self.complete||self.pending.is_some()||self.receipt.is_some(){return Ok(None)}let d=self.demands();if grant.maximum_items==0||grant.maximum_depth<d.depth||grant.maximum_copy_bytes<d.copy_bytes{return Ok(None)}
        use RetainedCausalField as F;use RetainedCausalScalar as N;use RetainedCausalToken as T;
        let ident=self.limits.maximum_identifier_bytes;let schema=self.limits.maximum_schema_bytes;
        let token=match self.phase {
            0=>{let n=self.varint(source)?;if n>self.limits.maximum_envelopes as u64{return Err(invalid("too many causal envelopes"))}self.remaining=n as usize;self.phase=if n==0{24}else{1};Some(T::Scalar(N::BatchCount,n))},
            1..=3=>{let kind=match self.phase{1=>F::Mutation,2=>F::Document,_=>F::Actor};let v=self.field(source,kind,ident)?;self.phase+=1;Some(v)},
            4=>{let n=self.varint(source)?;if n>self.limits.maximum_dependencies_per_envelope as u64{return Err(invalid("too many causal dependencies"))}self.dependencies=self.dependencies.checked_add(n as usize).ok_or_else(||invalid("dependency count overflow"))?;if self.dependencies>self.limits.maximum_total_dependencies{return Err(invalid("too many total causal dependencies"))}self.entries=n as usize;self.phase=if n==0{6}else{5};Some(T::Scalar(N::DependencyCount,n))},
            5=>{let v=self.field(source,F::Dependency,ident)?;self.entries-=1;if self.entries==0{self.phase=6}Some(v)},
            6=>{let n=self.varint(source)?;self.phase=match n{0=>8,1=>7,_=>return Err(invalid("invalid observed flag"))};Some(T::Scalar(N::ObservedFlag,n))},
            7=>{let v=self.field(source,F::Observed,ident)?;self.phase=8;Some(v)},
            8=>{let n=self.varint(source)?;if n>self.limits.maximum_target_segments_per_envelope as u64{return Err(invalid("too many target segments"))}self.targets=self.targets.checked_add(n as usize).ok_or_else(||invalid("target count overflow"))?;if self.targets>self.limits.maximum_total_target_segments{return Err(invalid("too many total target segments"))}self.entries=n as usize;self.phase=if n==0{10}else{9};Some(T::Scalar(N::TargetCount,n))},
            9=>{let v=self.field(source,F::Target,ident)?;self.entries-=1;if self.entries==0{self.phase=10}Some(v)},
            10..=13=>{let (kind,max)=match self.phase{10=>(F::DiffSchema,schema),11=>(F::DiffPayload,self.limits.maximum_payload_bytes.saturating_sub(self.payload)),12=>(F::InverseSchema,schema),_=>(F::InversePayload,self.limits.maximum_payload_bytes.saturating_sub(self.payload))};let v=self.field(source,kind,max)?;if let T::Field(F::DiffPayload|F::InversePayload,(start,end))=v{self.payload+=end-start;}self.phase+=1;Some(v)},
            14..=16=>{let kind=match self.phase{14=>N::TimestampActor,15=>N::TimestampPhysical,_=>N::TimestampLogical};let n=self.varint(source)?;self.phase+=1;Some(T::Scalar(kind,n))},
            17=>{let n=self.varint(source)?;if n>15{return Err(invalid("invalid causal flags"))}self.flags=n;self.phase=18;Some(T::Scalar(N::Flags,n))},
            18=>if self.flags&1!=0{let v=self.field(source,F::TransactionId,ident)?;self.phase=19;Some(v)}else{self.phase=20;None},
            19=>{let v=self.field(source,F::TransactionTool,ident)?;self.phase=20;Some(v)},
            20=>if self.flags&2!=0{let v=self.field(source,F::Verb,ident)?;self.phase=21;Some(v)}else{self.phase=21;None},
            21=>if self.flags&4!=0{let v=self.field(source,F::Line,ident)?;self.phase=22;Some(v)}else{self.phase=22;None},
            22=>if self.flags&8!=0{let v=self.field(source,F::References,semio_framework_replication_mutation::ENVELOPE_REFERENCES_MAXIMUM_BYTES)?;self.phase=23;Some(v)}else{self.phase=23;None},
            23=>{self.remaining-=1;self.phase=if self.remaining==0{24}else{1};Some(T::EndEnvelope)},
            24=>{if self.position!=self.identity.extent{return Err(invalid("trailing causal bytes"))}self.complete=true;None},
            _=>return Err(invalid("invalid causal cursor phase")),
        };if let Some(T::Field(kind,range))=token{self.pending=Some((kind,range))}self.receipt=Some((grant,RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}));Ok(token)
    }
}
#[cfg(test)]
#[path="🧪️.rs"]
mod tests;
