//! 📤️ Original edit metadata and forward operation pages feed the bounded causal message writer; derived inverses never travel.
use super::{ArtifactOperationWire,ArtifactOriginalOperationBytes,ArtifactPreparedOperationOutput};
use semio_os_spr::Edit;
use semio_framework_value::{RetainedAllocationEffect,ValueError,ValueRefusalKind,RetirementDemand,ErasedSnapshotRetirement};
use crate::completed;
use semio_framework_pack_json::{retained_alias,retained_alias_demand};
use semio_framework_value::retained_clone::{RetainedCloneRef,RetainedOwnedProjection,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,retained_clone_grant_admits};
use semio_framework_replication_causal::binary::native_encoding::{CausalEnvelopeField,CausalEnvelopeShape,CausalEnvelopeWireSource,CausalEnvelopeWireCursor};
use std::mem::{ManuallyDrop,size_of};
use semio_framework_value::paged::PagedBytes;
#[path="👁️.rs"]
mod view;
pub use view::OriginalEditWireHeaders;
use view::EditWireView;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"original edit wire frontier differs from its retained source")}
fn header<T>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()}}

/// 🧵️ The original edit remains owned by its issuer until all encoded field aliases return.
pub struct ArtifactOriginalEditWire<M:Sync>{
    original:ManuallyDrop<Option<RetainedOwnedProjection<Edit<M>>>>,
    projection:ManuallyDrop<Option<RetainedOwnedProjection<M>>>,
    child:ManuallyDrop<Option<Box<ArtifactOriginalOperationBytes<M>>>>,
    forward:ManuallyDrop<Option<Box<ArtifactOriginalOperationBytes<M>>>>,
    wire:ArtifactOperationWire<M>,
    output:ArtifactPreparedOperationOutput,
    cursor:CausalEnvelopeWireCursor,
    pending:[u8;super::ARTIFACT_OPERATION_FRAGMENT_BYTES],length:usize,offset:usize,row:usize,phase:u8,closing:bool,
}
impl<M:Sync> ArtifactOriginalEditWire<M>{
    pub fn birth_demands()->RetirementDemand{header::<Self>()}
    pub fn admit(source:&mut Option<RetainedOwnedProjection<Edit<M>>>,wire:ArtifactOperationWire<M>,maximum_payload:usize,maximum_capacity:usize,grant:RetainedCloneGrant)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
        let d=Self::birth_demands();if !retained_clone_grant_admits(grant,d){return Ok(None)}
        let original=source.as_ref().ok_or_else(invalid)?.borrow()?;let edit=original.get();if edit.forwards.len()!=edit.mutation_meta.len(){return Err(invalid())}
        let output=ArtifactPreparedOperationOutput::empty(maximum_payload,maximum_capacity)?;
        Ok(Some((Self{original:ManuallyDrop::new(source.take()),projection:ManuallyDrop::new(None),child:ManuallyDrop::new(None),forward:ManuallyDrop::new(None),wire,output,cursor:Default::default(),pending:[0;super::ARTIFACT_OPERATION_FRAGMENT_BYTES],length:0,offset:0,row:0,phase:0,closing:false},RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))
    }
    fn element(&self)->Result<Option<RetainedCloneRef<'_,M>>,ValueError>{
        let row=self.row;let edit=self.original.as_ref().ok_or_else(invalid)?.borrow()?;
        if row>=edit.get().forwards.len(){return Ok(None)}
        Ok(Some(edit.project(row,move|edit|&edit.forwards[row])))
    }
    fn child_birth()->RetirementDemand{let mut d=ArtifactOriginalOperationBytes::<M>::birth_demands();d.capacity_bytes=size_of::<ArtifactOriginalOperationBytes<M>>();d.copy_bytes+=size_of::<Option<Box<ArtifactOriginalOperationBytes<M>>>>();d}
    fn child_drop()->RetirementDemand{RetirementDemand{release_bytes:size_of::<ArtifactOriginalOperationBytes<M>>(),..header::<Option<Box<ArtifactOriginalOperationBytes<M>>>>()}}
    pub fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
        if self.closing{return self.close_demands(body)}
        let mut d=match self.phase{
            0=>match self.element()?{Some(element)=>retained_alias_demand(element)?,None=>header::<u8>()},
            1=>Self::child_birth(),2=>self.child.as_ref().ok_or_else(invalid)?.demands(body)?,
            3 if self.offset<self.length=>self.output.append_demands((self.length-self.offset).min(body))?,
            3=>self.cursor.demand(body),
            4=>self.forward.as_ref().map_or(Ok(header::<u8>()),|owner|if owner.terminal_is_empty(){Ok(Self::child_drop())}else{owner.close_demands(body)})?,
            5 if self.offset<self.length=>self.output.append_demands((self.length-self.offset).min(body))?,
            5 if !self.cursor.is_complete()=>header::<(usize,u8)>(),
            5=>header::<u8>(),
            6=>self.original.as_ref().map_or(Ok(header::<u8>()),|owner|if owner.terminal_is_empty(){Ok(header::<Option<RetainedOwnedProjection<Edit<M>>>>())}else{owner.next_close_demand(body)})?,
            7=>header::<PagedBytes<{isize::MAX as usize}>>(),_=>return Err(invalid()),
        };d.copy_bytes=d.copy_bytes.checked_add(size_of::<usize>()*3+size_of::<u8>()).ok_or_else(invalid)?;d.depth=d.depth.max(1);Ok(d)
    }
    /// ✍️ Advances one actual bounded native action, and while writing row bytes chains the following actions that allocate nothing into the same step until the copy grant is spent.
    pub fn advance(&mut self,headers:OriginalEditWireHeaders<'_>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        let grant=effect.grant();
        if self.closing{return Err(invalid())}if self.phase==7{return Ok(RetainedCloneStep::Complete(Default::default()))}
        let d=self.demands(grant.maximum_copy_bytes)?;if !retained_clone_grant_admits(grant,d){return Ok(RetainedCloneStep::Progress(Default::default()))}
        let metadata=size_of::<usize>()*3+size_of::<u8>();
        let mut p=self.act(headers,RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-metadata,..grant},effect)?;
        if self.phase==0&&p==Default::default(){return Ok(RetainedCloneStep::Progress(p))}
        while self.writes_bytes(){
            let left=grant.maximum_copy_bytes-metadata-p.copied_bytes;
            let next=self.demands(left)?;
            if next.capacity_bytes!=0||next.release_bytes!=0||next.depth>grant.maximum_depth||next.copy_bytes>left{break}
            let more=self.act(headers,RetainedCloneGrant{maximum_copy_bytes:left,maximum_capacity_bytes:0,maximum_release_bytes:0,..grant},effect)?;
            if more==Default::default(){break}
            p.copied_bytes+=more.copied_bytes;
        }
        let p=p.checked_add(RetainedCloneProgress{copied_items:usize::from(p.copied_items==0),copied_bytes:metadata,..Default::default()})?;if !p.fits(grant){return Err(invalid().with_retained_progress(p))}Ok(if self.phase==7{RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})
    }
    fn writes_bytes(&self)->bool{self.phase==3||self.phase==5&&self.offset<self.length}
    fn act(&mut self,headers:OriginalEditWireHeaders<'_>,g:RetainedCloneGrant,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
        Ok(match self.phase{
            0=>match self.element()?{None=>{self.phase=3;RetainedCloneProgress{copied_items:1,..Default::default()}},Some(element)=>{let Some((owner,p))=retained_alias(element,&mut effect.nested(g))? else{return Ok(Default::default())};*self.projection=Some(owner);self.phase=1;p}},
            1=>{let(owner,mut p)=ArtifactOriginalOperationBytes::admit_paged(&mut self.projection,self.wire,self.output.maximum_payload_bytes(),self.output.maximum_capacity_bytes(),g)?.ok_or_else(invalid)?;*self.child=Some(Box::new(owner));p.retained_capacity_bytes+=size_of::<ArtifactOriginalOperationBytes<M>>();p.copied_bytes+=size_of::<Option<Box<ArtifactOriginalOperationBytes<M>>>>();self.phase=2;p},
            2=>{let step=self.child.as_mut().ok_or_else(invalid)?.advance(&mut effect.nested(g))?;if matches!(step,RetainedCloneStep::Complete(_)){*self.forward=self.child.take();self.phase=3}step.progress()},
            3 if self.offset<self.length=>{let before=self.output.len();let p=self.output.append(&self.pending[self.offset..self.length],&mut effect.nested(g))?;self.offset+=self.output.len()-before;p},
            3=>{let original=self.original.as_ref().ok_or_else(invalid)?.borrow()?;let view=EditWireView{edit:original.get(),wire:self.wire,headers,current:self.row,forward:self.forward.as_deref()};let step=self.cursor.advance(&view,&mut self.pending,g)?;self.length=step.written_bytes;self.offset=0;if self.cursor.row_index()>self.row||self.cursor.is_complete(){if let Some(owner)=self.forward.as_mut(){owner.begin_close()}self.phase=4}step.progress},
            4=>{if let Some(owner)=self.forward.as_mut(){if !owner.terminal_is_empty(){owner.close_step(&mut effect.nested(g))?.progress()}else{drop(self.forward.take());self.phase=5;RetainedCloneProgress{copied_items:1,copied_bytes:Self::child_drop().copy_bytes,released_bytes:Self::child_drop().release_bytes,..Default::default()}}}else{self.phase=5;RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<u8>(),..Default::default()}}},
            5 if self.offset<self.length=>{let before=self.output.len();let p=self.output.append(&self.pending[self.offset..self.length],&mut effect.nested(g))?;self.offset+=self.output.len()-before;p},
            5 if !self.cursor.is_complete()=>{self.row=self.cursor.row_index();self.phase=0;RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<usize>()+size_of::<u8>(),..Default::default()}},
            5=>{self.phase=6;RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<u8>(),..Default::default()}},
            6=>{if let Some(original)=self.original.as_mut(){if !original.terminal_is_empty(){let body=effect.grant().maximum_copy_bytes;completed(original.close_step(body,&mut effect.nested(g)))?.progress()}else{self.original.take();self.phase=7;RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<RetainedOwnedProjection<Edit<M>>>>(),..Default::default()}}}else{return Err(invalid())}},
            _=>return Err(invalid()),
        })
    }
    /// 📊️ Causal message bytes written so far, including the forward operation still being encoded.
    pub fn written(&self)->u64{(self.output.len()+self.child.as_ref().map_or(0,|child|child.output_len()))as u64}
    pub fn payload_ready(&self)->bool{self.phase==7&&!self.closing}
    pub fn payload_len(&self)->Result<usize,ValueError>{if !self.payload_ready(){return Err(invalid())}Ok(self.output.len())}
    pub fn read_payload(&self,offset:usize,output:&mut[u8])->Result<usize,ValueError>{let len=self.payload_len()?;if offset>len{return Err(invalid())}let count=(len-offset).min(output.len());if self.output.read(offset,&mut output[..count])!=count{return Err(invalid())}Ok(count)}
    pub fn take(&mut self,grant:RetainedCloneGrant)->Result<Option<(PagedBytes<{isize::MAX as usize}>,RetainedCloneProgress)>,ValueError>{if self.phase!=7||self.closing{return Err(invalid())}self.output.take_bytes(grant)}
    pub fn begin_close(&mut self){self.closing=true;self.output.begin_close();for owner in [&mut self.child,&mut self.forward]{if let Some(owner)=owner.as_mut(){owner.begin_close()}}}
    pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
        for owner in [&self.child,&self.forward]{if let Some(owner)=owner.as_ref(){return if owner.terminal_is_empty(){Ok(Self::child_drop())}else{owner.close_demands(body)}}}
        if let Some(owner)=self.projection.as_ref(){return if owner.terminal_is_empty(){Ok(header::<Option<RetainedOwnedProjection<M>>>())}else{owner.next_close_demand(body)}}
        if let Some(owner)=self.original.as_ref(){return if owner.terminal_is_empty(){Ok(header::<Option<RetainedOwnedProjection<Edit<M>>>>())}else{owner.next_close_demand(body)}}
        self.output.retirement_demands()
    }
    pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        let grant=effect.grant();if !self.closing{return Err(invalid())}let d=self.close_demands(grant.maximum_copy_bytes)?;if !retained_clone_grant_admits(grant,d){return Ok(RetainedCloneStep::Progress(Default::default()))}
        for owner in [&mut self.child,&mut self.forward]{if let Some(child)=owner.as_mut(){if !child.terminal_is_empty(){return child.close_step(effect).map(|step|RetainedCloneStep::Progress(step.progress()))}drop(owner.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))}}
        if let Some(owner)=self.projection.as_mut(){if !owner.terminal_is_empty(){return completed(owner.close_step(grant.maximum_copy_bytes,effect)).map(|step|RetainedCloneStep::Progress(step.progress()))}self.projection.take();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
        if let Some(owner)=self.original.as_mut(){if !owner.terminal_is_empty(){return completed(owner.close_step(grant.maximum_copy_bytes,effect)).map(|step|RetainedCloneStep::Progress(step.progress()))}self.original.take();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
        completed(self.output.close_step(grant.maximum_copy_bytes,effect))
    }
    pub fn terminal_is_empty(&self)->bool{self.child.is_none()&&self.forward.is_none()&&self.projection.is_none()&&self.original.is_none()&&self.output.terminal_is_empty()}
}
impl<M:Sync> Drop for ArtifactOriginalEditWire<M>{fn drop(&mut self){assert!(self.terminal_is_empty()||std::thread::panicking(),"original edit encoder requires paid closure");}}
#[cfg(test)]
#[path="🧪️.rs"]
mod tests;
#[path="🧳️custody/🦀️.rs"]
mod custody;
pub use custody::ArtifactOriginalEditMessage;
#[path="🚪️admission/🦀️.rs"]
mod admission;
pub use admission::with_original_edit_message;
