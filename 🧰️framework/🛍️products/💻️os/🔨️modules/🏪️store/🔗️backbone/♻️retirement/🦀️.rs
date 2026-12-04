//! ♻️ Original transport queues and message backing remain attached until physical release admission.
use crate::{Backbones, BackboneMessage};
use semio_framework_value::ErasedSnapshotRetirement;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}, retirement::arc_custody::shared_retirement_allocation_bytes};
use std::mem::ManuallyDrop;

type Wake = std::sync::OnceLock<Arc<dyn Fn() + Send + Sync>>;
type Queue = Mutex<VecDeque<BackboneMessage>>;
type PagedRetirement=semio_framework_value::retirement::controlled::ControlledRetirement<crate::original_outbox::OriginalBackboneMessageBytes>;

/// 🪪️ Identifies the retained member page and original lane allocations across queue growth.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MemberFrontIdentity { page:usize, length:usize, owner:(usize,usize,usize), slot:(usize,usize,usize), child:(usize,usize,usize) }
impl MemberFrontIdentity {
    pub fn bind(message:&BackboneMessage)->Option<Self> {
        let BackboneMessage::Member { owner, slot, child_id, envelopes } = message else { return None };
        let text=|value:&String| (value.as_ptr() as usize,value.len(),value.capacity());
        Some(Self { page:envelopes.retained_bytes().backing_ptr(0)? as usize, length:envelopes.len(), owner:text(owner), slot:text(slot), child:text(child_id) })
    }
}

semio_framework_value::artifact_retire_leaf!(MemberFrontIdentity);

pub struct ArtifactStoreBackboneRetirement {
    member: ManuallyDrop<Option<Box<crate::member_inbound::RetainedMemberInbound>>>,
    member_retirement: ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,
    pub outbox: ManuallyDrop<Option<crate::original_outbox::OriginalBackboneOutbox>>,
    pub backbone: ManuallyDrop<Option<Backbones>>,
    pub queue: ManuallyDrop<Option<VecDeque<BackboneMessage>>>,
    pub message: ManuallyDrop<Option<BackboneMessage>>,
    pub bytes: ManuallyDrop<Option<Vec<u8>>>,
    pub paged:ManuallyDrop<Option<PagedRetirement>>,
    pub wake: ManuallyDrop<Option<Arc<Wake>>>,
}

impl ArtifactStoreBackboneRetirement {
    pub fn new(backbone: Backbones) -> Self { Self { member:ManuallyDrop::new(None),member_retirement:ManuallyDrop::new(None),outbox:ManuallyDrop::new(None),backbone: ManuallyDrop::new(Some(backbone)), queue: ManuallyDrop::new(None), message: ManuallyDrop::new(None), bytes: ManuallyDrop::new(None), paged:ManuallyDrop::new(None), wake: ManuallyDrop::new(None) } }
    pub(super) fn from_queue(queue: VecDeque<BackboneMessage>) -> Self { Self { member:ManuallyDrop::new(None),member_retirement:ManuallyDrop::new(None),outbox:ManuallyDrop::new(None),backbone: ManuallyDrop::new(None), queue: ManuallyDrop::new(Some(queue)), message: ManuallyDrop::new(None), bytes: ManuallyDrop::new(None), paged:ManuallyDrop::new(None), wake: ManuallyDrop::new(None) } }
    pub const fn constructor_capacity_bytes() -> usize { size_of::<Self>() }
    pub(super) fn admit_queue(queue: VecDeque<BackboneMessage>, grant: RetainedCloneGrant) -> Result<(Box<dyn ErasedSnapshotRetirement>, RetainedCloneProgress), (ValueError, VecDeque<BackboneMessage>)> { Self::admit_frame(queue, grant, Self::from_queue) }
    pub(super) fn admit_backbone(backbone: Backbones, grant: RetainedCloneGrant) -> Result<(Box<dyn ErasedSnapshotRetirement>, RetainedCloneProgress), (ValueError, Backbones)> { Self::admit_frame(backbone, grant, Self::new) }
    /// 🎟️ Quotes the original front member handoff without moving the deque or its backing.
    pub fn member_front_birth_demands()->RetirementDemand { RetirementDemand { copy_bytes: size_of::<VecDeque<BackboneMessage>>() + size_of::<BackboneMessage>() + size_of::<Option<BackboneMessage>>(), capacity_bytes: Self::constructor_capacity_bytes(), depth: 1, ..Default::default() } }
    /// 📥️ Admits only the exact verified front member to its existing paid transport retirement.
    pub fn admit_member_front(queue: &mut VecDeque<BackboneMessage>, grant: RetainedCloneGrant, expected: MemberFrontIdentity) -> Result<(Option<Box<dyn ErasedSnapshotRetirement>>, RetainedCloneProgress), ValueError> {
        let Some(front) = queue.front() else { return Ok((None, Default::default())); };
        if MemberFrontIdentity::bind(front) != Some(expected) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "member retirement requires the exact verified front")); }
        let demand = Self::member_front_birth_demands();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok((None, Default::default())); }
        match Self::admit_frame((), grant, |_| {
            let mut frame = Self::from_queue(VecDeque::new());
            *frame.queue = None;
            *frame.message = queue.pop_front();
            frame
        }) {
            Ok((owner, mut progress)) => { progress.copied_bytes = demand.copy_bytes; Ok((Some(owner), progress)) }
            Err((error, ())) => Err(error),
        }
    }
    /// 🎟️ Quotes the active receiver transfer before moving its original partial owners.
    pub fn member_active_birth_demands()->RetirementDemand { RetirementDemand { copy_bytes:size_of::<Option<Box<crate::member_inbound::RetainedMemberInbound>>>() + size_of::<VecDeque<BackboneMessage>>(), capacity_bytes:Self::constructor_capacity_bytes(), depth:1, ..Default::default() } }
    /// ♻️ Moves the exact active receiver into the same paid Store backbone close frame.
    pub fn admit_member_active(active:&mut Option<Box<crate::member_inbound::RetainedMemberInbound>>,queue:&mut VecDeque<BackboneMessage>,grant:RetainedCloneGrant)->Result<(Option<Box<dyn ErasedSnapshotRetirement>>,RetainedCloneProgress),ValueError>{
        let Some(original)=active.as_ref() else{return Ok((None,Default::default()))};if queue.front().and_then(MemberFrontIdentity::bind)!=Some(original.identity){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"active member source is not the exact inbox front"))}let d=Self::member_active_birth_demands();if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Ok((None,Default::default()))}
        match Self::admit_frame((),grant,|_|{let mut frame=Self::from_queue(std::mem::take(queue));*frame.member=active.take();frame}){Ok((owner,mut progress))=>{progress.copied_bytes=d.copy_bytes;Ok((Some(owner),progress))},Err((error,()))=>Err(error)}
    }
    pub fn original_outbox_birth_demands()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>()+size_of::<crate::original_outbox::OriginalBackboneOutbox>(),capacity_bytes:size_of::<Self>(),depth:1,..Default::default()}}
    pub fn admit_original_outbox(outbox:&mut crate::original_outbox::OriginalBackboneOutbox,grant:RetainedCloneGrant)->Result<(Option<Box<dyn ErasedSnapshotRetirement>>,RetainedCloneProgress),ValueError>{let d=Self::original_outbox_birth_demands();if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Ok((None,Default::default()))}let original=std::mem::take(outbox);match Self::admit_frame(original,grant,|mut original|{original.begin_close();let mut frame=Self::from_queue(VecDeque::new());*frame.queue=None;*frame.outbox=Some(original);frame}){Ok((owner,mut p))=>{p.copied_bytes+=d.copy_bytes;Ok((Some(owner),p))},Err((error,original))=>{*outbox=original;Err(error)}}}
    pub fn admit_attached(queue: &mut VecDeque<BackboneMessage>, backbone: &mut Option<Backbones>, grant: RetainedCloneGrant) -> Result<(Option<Box<dyn ErasedSnapshotRetirement>>, RetainedCloneProgress), ValueError> {
        if queue.capacity() != 0 {
            return match Self::admit_queue(std::mem::take(queue), grant) {
                Ok((owner, progress)) => Ok((Some(owner), progress)),
                Err((error, original)) => { *queue = original; Err(error) }
            };
        }
        let Some(original) = backbone.take() else { return Ok((None, RetainedCloneProgress { copied_items: usize::from(grant.maximum_items != 0 && grant.maximum_depth != 0), ..Default::default() })); };
        match Self::admit_backbone(original, grant) {
            Ok((owner, progress)) => Ok((Some(owner), progress)),
            Err((error, original)) => { *backbone = Some(original); Err(error) }
        }
    }
    fn admit_frame<T>(original: T, grant: RetainedCloneGrant, create: impl FnOnce(T) -> Self) -> Result<(Box<dyn ErasedSnapshotRetirement>, RetainedCloneProgress), (ValueError, T)> {
        let refusal = if grant.maximum_items == 0 { Some((ValueRefusalKind::WorkLimit, "backbone frame requires one admitted item")) }
        else if grant.maximum_depth == 0 { Some((ValueRefusalKind::DepthLimit, "backbone frame requires admitted depth")) }
        else if grant.maximum_capacity_bytes < Self::constructor_capacity_bytes() { Some((ValueRefusalKind::OwnershipLimit, "backbone frame exceeds admitted capacity")) } else { None };
        if let Some((kind, message)) = refusal { return Err((ValueError::literal(kind, message), original)); }
        let layout = std::alloc::Layout::new::<Self>();
        let Some(pointer) = std::ptr::NonNull::new(unsafe { std::alloc::alloc(layout) }.cast::<Self>()) else { return Err((ValueError::literal(ValueRefusalKind::AllocationFailed, "backbone frame allocation failed"), original)); };
        let owner = unsafe { pointer.as_ptr().write(create(original)); Box::from_raw(pointer.as_ptr()) };
        Ok((owner, RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: layout.size(), ..Default::default() }))
    }
    fn transfer_string(value: &mut String) -> Option<Vec<u8>> { (value.capacity() != 0).then(|| std::mem::take(value).into_bytes()) }
    fn message_release(message: &BackboneMessage) -> usize {
        match message {
            BackboneMessage::Ack { op_ids } | BackboneMessage::Retract { mutation_ids: op_ids } if op_ids.is_empty() => op_ids.capacity() * size_of::<String>(),
            _ => 0,
        }
    }
    pub fn demands(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(retirement)=self.member_retirement.as_ref(){return semio_framework_value::factory_ticket_demands(retirement,4096)}
        if let Some(member)=self.member.as_ref(){return semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(member)}
        if let Some(outbox)=self.outbox.as_ref(){return if outbox.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<crate::original_outbox::OriginalBackboneOutbox>>(),depth:1,..Default::default()})}else{outbox.close_demands(4096)}}
        if let Some(paged)=self.paged.as_ref(){return if paged.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<PagedRetirement>>(),depth:1,..Default::default()})}else{paged.next_demand(4096)}}
        let paged_transfer = |envelopes: &crate::original_outbox::OriginalBackboneMessageBytes| -> RetirementDemand {
            let copy_bytes = if envelopes.retained_bytes().terminal_is_empty() {
                size_of::<Option<BackboneMessage>>()
            } else {
                size_of::<crate::original_outbox::OriginalBackboneMessageBytes>() + size_of::<Option<PagedRetirement>>()
            };
            RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
        };
        match self.message.as_ref() {
            Some(BackboneMessage::Mutations { envelopes }) => return Ok(paged_transfer(envelopes)),
            Some(BackboneMessage::Member { envelopes, .. }) if !envelopes.retained_bytes().terminal_is_empty() => {
                return Ok(paged_transfer(envelopes));
            }
            _ => {}
        }
        let release_bytes = if let Some(bytes) = self.bytes.as_ref() { bytes.capacity() }
        else if let Some(message) = self.message.as_ref() { Self::message_release(message) }
        else if let Some(queue) = self.queue.as_ref() { if queue.is_empty() { queue.capacity() * size_of::<BackboneMessage>() } else { 0 } }
        else if let Some(wake) = self.wake.as_ref() { Self::wake_release_bytes(wake) } else if let Some(backbone) = self.backbone.as_ref() {
            match backbone {
                Backbones::Port(value) if value.uri.capacity() == 0 && value.channel.is_some() => return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "external backbone channel has no admitted retirement authority")),
                Backbones::Memory(value) if value.uri.capacity() == 0 && (value.inbox.is_some() || value.outbox.is_some()) => shared_retirement_allocation_bytes::<Queue>(),
                Backbones::Channel(value) if value.uri.capacity() == 0 && (value.inbound.is_some() || value.outbound.is_some()) => shared_retirement_allocation_bytes::<Queue>(),
                _ => 0,
            }
        } else { 0 };
        Ok(RetirementDemand { release_bytes, depth: usize::from(!self.terminal_is_empty()), ..Default::default() })
    }
    fn wake_release_bytes(wake: &Wake) -> usize {
        let callback = wake.get().filter(|callback| Arc::strong_count(callback) == 1).map_or(0, |callback| std::alloc::Layout::new::<[usize; 2]>().extend(std::alloc::Layout::for_value(&**callback)).map_or(0, |(layout, _)| layout.pad_to_align().size()));
        shared_retirement_allocation_bytes::<Wake>() + callback
    }
    /// 🔗️ Releases this end's alias of a queue the peer end may still share; only the last end receives the queue to retire its messages. See [`MemoryBackbone::pair`](crate::MemoryBackbone::pair).
    fn release_queue(owner: &mut Option<Arc<Queue>>) -> Option<VecDeque<BackboneMessage>> {
        owner.take().and_then(Arc::into_inner).map(|queue| queue.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner))
    }
}

impl ErasedSnapshotRetirement for ArtifactStoreBackboneRetirement {
    fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
    fn next_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { if let Some(retirement)=self.member_retirement.as_ref(){semio_framework_value::factory_ticket_demands(retirement,body)}else if self.member.is_some(){self.demands()}else if let Some(outbox)=self.outbox.as_ref().filter(|owner|!owner.terminal_is_empty()){outbox.close_demands(body)}else if let Some(paged)=self.paged.as_ref().filter(|owner|!owner.terminal_is_empty()){paged.next_demand(body)}else{self.demands()} }
    fn close_step(&mut self, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        let grant = effect.grant();
        let result = (|| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> {
        let empty = RetainedCloneProgress::default();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(empty)); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(empty)); }
        if self.member_retirement.is_some(){return semio_framework_value::RetirementPollExit::resume(semio_framework_value::close_factory_ticket(&mut self.member_retirement,body,effect)).map(|step|RetainedCloneStep::Progress(step.progress()))}
        if self.member.is_some(){let turn=semio_framework_value::retirement::controlled::admit_typed_controlled_retirement(&mut self.member,effect);return match turn.result?{Some((owner,progress))=>{*self.member_retirement=Some(owner);Ok(RetainedCloneStep::Progress(progress))},None=>Ok(RetainedCloneStep::Progress(empty))}}
        if let Some(outbox)=self.outbox.as_mut(){if !outbox.terminal_is_empty(){return outbox.close_step(effect).map(|step|RetainedCloneStep::Progress(step.progress()))}let demand=self.demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(RetainedCloneStep::Progress(empty))}self.outbox.take();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
        if let Some(paged)=self.paged.as_mut(){let d=if paged.terminal_is_empty(){RetirementDemand{copy_bytes:size_of::<Option<PagedRetirement>>(),depth:1,..Default::default()}}else{paged.next_demand(grant.maximum_copy_bytes)?};if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Ok(RetainedCloneStep::Progress(empty))}if !paged.terminal_is_empty(){return semio_framework_value::RetirementPollExit::resume(paged.step(body,effect)).map(|step|RetainedCloneStep::Progress(step.progress()))}self.paged.take();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
        let demand = self.demands()?;
        if grant.maximum_copy_bytes<demand.copy_bytes{return Ok(RetainedCloneStep::Progress(empty))}
        if grant.maximum_depth < demand.depth || grant.maximum_release_bytes < demand.release_bytes { return Ok(RetainedCloneStep::Progress(empty)); }
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes:demand.copy_bytes, released_bytes: demand.release_bytes, ..empty };
        if self.bytes.is_some() { drop(self.bytes.take()); }
        else if let Some(message) = self.message.as_mut() {
            match message {
                BackboneMessage::Genesis { pack } if pack.capacity() != 0 => { *self.bytes = Some(std::mem::take(pack)); }
                BackboneMessage::Mutations{envelopes}=>{if envelopes.retained_bytes().terminal_is_empty(){drop(self.message.take());}else{*self.paged=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(std::mem::take(envelopes)).map_err(|(error,_)|error)?);}}
                BackboneMessage::Ack { op_ids } | BackboneMessage::Retract { mutation_ids: op_ids } => {
                    if let Some(id) = op_ids.pop() { *self.bytes = Some(id.into_bytes()); }
                    else if op_ids.capacity() != 0 { drop(std::mem::take(op_ids)); }
                    else { drop(self.message.take()); }
                }
                BackboneMessage::Member { owner, slot, child_id, envelopes } => {
                    if !envelopes.retained_bytes().terminal_is_empty() {
                        *self.paged = Some(PagedRetirement::new(std::mem::take(envelopes)).map_err(|(error, _)| error)?);
                    } else if let Some(bytes) = Self::transfer_string(owner).or_else(|| Self::transfer_string(slot)).or_else(|| Self::transfer_string(child_id)) { *self.bytes = Some(bytes); }
                    else { drop(self.message.take()); }
                }
                _ => { drop(self.message.take()); }
            }
        } else if let Some(queue) = self.queue.as_mut() {
            if let Some(message) = queue.pop_front() { *self.message = Some(message); }
            else { drop(self.queue.take()); }
        } else if let Some(wake) = self.wake.take() {
            progress.released_bytes = Arc::into_inner(wake).map_or(0, |wake| Self::wake_release_bytes(&wake));
        } else {
            let backbone = self.backbone.as_mut().unwrap();
            let uri = match backbone { Backbones::Port(value) => &mut value.uri, Backbones::Memory(value) => &mut value.uri, Backbones::Channel(value) => &mut value.uri };
            if let Some(bytes) = Self::transfer_string(uri) { *self.bytes = Some(bytes); }
            else {
                let queue = match backbone {
                    Backbones::Memory(value) => if value.inbox.is_some() { Some(&mut value.inbox) } else if value.outbox.is_some() { Some(&mut value.outbox) } else { None },
                    Backbones::Channel(value) => if value.inbound.is_some() { Some(&mut value.inbound) } else if value.outbound.is_some() { Some(&mut value.outbound) } else { None },
                    Backbones::Port(_) => None,
                };
                if let Some(queue) = queue {
                    match Self::release_queue(queue) { Some(queue) => *self.queue = Some(queue), None => progress.released_bytes = 0 }
                } else if let Some(Backbones::Channel(value)) = self.backbone.take() { *self.wake = Some(value.outbound_wake); }
                else { drop(self.backbone.take()); }
            }
        }
        Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
    })();
        semio_framework_value::RetirementPollExit::settle(effect, result)
    }
    fn next_computational_work(&self, body: usize) -> Result<u64, ValueError> {
        if self.terminal_is_empty() { return Ok(0); }
        if let Some(member)=self.member_retirement.as_ref(){return member.next_computational_work(body).map(|work|work.max(1))}
        match self.paged.as_ref().filter(|paged| !paged.terminal_is_empty()) { Some(paged) => paged.next_computational_work(body).map(|work| work.max(1)), None => Ok(1) }
    }
    fn terminal_is_empty(&self) -> bool { self.member.is_none() && self.member_retirement.is_none() && self.outbox.is_none() && self.paged.is_none() && self.backbone.is_none() && self.queue.is_none() && self.message.is_none() && self.bytes.is_none() && self.wake.is_none() }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.demands()?.copy_bytes) }
    fn next_capacity_byte_demand(&self, _: usize) -> Result<usize, ValueError> { Ok(self.demands()?.capacity_bytes) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.demands()?.release_bytes) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.demands()?.depth) }
}

impl Drop for ArtifactStoreBackboneRetirement {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "backbone retirement abandoned original transport ownership");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.member); ManuallyDrop::drop(&mut self.member_retirement); ManuallyDrop::drop(&mut self.outbox); ManuallyDrop::drop(&mut self.backbone); ManuallyDrop::drop(&mut self.queue); ManuallyDrop::drop(&mut self.message); ManuallyDrop::drop(&mut self.bytes); ManuallyDrop::drop(&mut self.paged); ManuallyDrop::drop(&mut self.wake); } }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
