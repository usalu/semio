//! 📥️ Drives the retained atomic receiving pages on the exact attached document port.

use super::*;
use crate::BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_os_spr::{CausalPayload, VerifiedAtomicEdit};

/// 🐚️ Parks an incomplete physical group and resumes funded verification after its last part.
#[derive(Default)]
pub struct AtomicBackboneInbox {
    hot: Option<AtomicPortFrame>,
    frame: Option<CausalPayload>,
    receiver: Option<AtomicBackboneReceive>,
    retiring_frame: Option<ControlledRetirement<CausalPayload>>,
    ready: Option<VerifiedAtomicEdit>,
}

struct AtomicPortFrame {
    original: Option<Vec<u8>>,
    body_start: usize,
    body: Option<CausalPayload>,
}

#[derive(Default)]
pub struct AtomicDocumentBackboneWork {
    pub inbox: AtomicBackboneInbox,
    pub original: Option<Vec<u8>>,
    pub outbound: Option<AtomicBackboneDelivery>,
}

impl AtomicDocumentBackboneWork {
    pub fn input_pending(&self) -> bool { self.original.is_some() || self.inbox.runnable() }

    pub fn pending(&self) -> bool { self.input_pending() || self.outbound.is_some() }

    pub fn terminal(&self) -> bool { self.original.is_none() && self.inbox.original_frames_terminal() && self.inbox.ready().is_none() && self.outbound.is_none() }
}

pub enum AtomicInboxStep {
    Waiting,
    Runnable,
    Ready,
}

impl AtomicBackboneInbox {
    pub fn recognizes_hot(wire: &[u8]) -> bool { atomic_wire_front(wire) }

    /// 📩️ Takes the original event buffer only after its exact transport structure and owner are live.
    pub fn take_hot(&mut self, original: &mut Option<Vec<u8>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VcsError> {
        let wire = original.as_ref().ok_or_else(|| VcsError::InverseRefused(invalid()))?;
        let body_start = parse_atomic_hot(wire)?;
        if self.hot.is_some() || self.frame.is_some() || self.ready.is_some() || self.retiring_frame.is_some() {
            return Err(VcsError::InverseRefused(invalid()));
        }
        let demand = RetirementDemand { copy_bytes: size_of::<AtomicPortFrame>() + size_of::<Option<Vec<u8>>>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(VcsError::InverseRefused)? {
            return Ok(Default::default());
        }
        self.hot = Some(AtomicPortFrame { original: original.take(), body_start, body: Some(CausalPayload::default()) });
        Ok(progress(demand))
    }

    /// 📦️ Moves one exact paid physical frame to an empty receiver without decoding or publishing its group.
    pub fn advance_retained_frame(&mut self, output: &mut Option<CausalPayload>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), VcsError> {
        if output.is_some() || self.receiver.is_some() || self.ready.is_some() || self.retiring_frame.is_some() {
            return Err(VcsError::InverseRefused(invalid()));
        }
        if self.hot.is_some() { return self.advance_hot(effect).map(|receipt| (false, receipt)); }
        let Some(frame) = self.frame.as_ref() else { return Ok((false, Default::default())); };
        let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<CausalPayload>>(), depth: 1, ..Default::default() };
        let work = 1 + semio_os_spr::atomic_group::ATOMIC_BACKBONE_HEADER_BYTES as u64;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units().map_err(VcsError::InverseRefused)? < work || !effect.performed(work).map_err(VcsError::InverseRefused)? {
            return Ok((false, Default::default()));
        }
        AtomicBackbonePart::parse_paged(frame).map_err(VcsError::InverseRefused)?;
        *output = self.frame.take();
        Ok((true, progress(demand)))
    }

    /// 🕰️ Arms another funded actor turn only when a real receive or close frontier remains.
    pub fn runnable(&self) -> bool {
        self.hot.is_some() || self.frame.is_some() || self.retiring_frame.is_some() || self.ready.is_some() ||
            self.receiver.as_ref().is_some_and(AtomicBackboneReceive::can_seal)
    }

    fn advance_hot(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VcsError> {
        let hot = self.hot.as_mut().unwrap();
        let wire = hot.original.as_ref().unwrap();
        let body = hot.body.as_mut().unwrap();
        let from = hot.body_start + body.len();
        if from == wire.len() {
            let demand = RetirementDemand {
                copy_bytes: size_of::<Option<AtomicPortFrame>>() + size_of::<Option<CausalPayload>>(),
                release_bytes: wire.capacity(), depth: 1, ..Default::default()
            };
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(VcsError::InverseRefused)? {
                return Ok(Default::default());
            }
            self.frame = hot.body.take();
            self.hot = None;
            return Ok(progress(demand));
        }
        let demand = body.byte_backing_demand().map_err(VcsError::InverseRefused)?;
        if demand != Default::default() {
            if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(Default::default()); }
            return body.reserve_byte_backing_funded(effect).map_err(VcsError::InverseRefused);
        }
        let window = wire.len().saturating_sub(from).min(effect.grant().maximum_copy_bytes).min(4096);
        if effect.grant().maximum_items == 0 || effect.grant().maximum_depth == 0 { return Ok(Default::default()); }
        let mut copied = 0;
        for &byte in &wire[from..from + window] {
            if body.byte_backing_demand().map_err(VcsError::InverseRefused)? != Default::default() ||
                !effect.performed(1).map_err(VcsError::InverseRefused)? { break; }
            body.push_reserved_byte(byte).map_err(VcsError::InverseRefused)?;
            copied += 1;
        }
        Ok(RetainedCloneProgress { copied_items: usize::from(copied != 0), copied_bytes: copied, ..Default::default() })
    }

    /// 📥️ Holds only one frontier from the authenticated port and preserves it under a short grant.
    pub fn advance(
        &mut self, input: &mut Option<CausalPayload>, binding: [u8; 32], document: &str, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(AtomicInboxStep, RetainedCloneProgress), VcsError> {
        if self.ready.is_some() { return Ok((AtomicInboxStep::Ready, Default::default())); }
        if self.hot.is_some() {
            return self.advance_hot(effect).map(|receipt| (AtomicInboxStep::Runnable, receipt));
        }
        if self.receiver.as_ref().is_some_and(AtomicBackboneReceive::is_sealed) {
            return Ok((AtomicInboxStep::Runnable, Default::default()));
        }
        if self.frame.is_none() && !self.receiver.as_ref().is_some_and(AtomicBackboneReceive::can_seal) {
            if input.is_none() { return Ok((AtomicInboxStep::Waiting, Default::default())); }
            let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<CausalPayload>>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(VcsError::InverseRefused)? {
                return Ok((AtomicInboxStep::Runnable, Default::default()));
            }
            self.frame = input.take();
            return Ok((AtomicInboxStep::Runnable, progress(demand)));
        }
        if self.receiver.is_none() {
            let original = self.frame.as_ref().ok_or_else(|| VcsError::InverseRefused(invalid()))?;
            if let Some((owner, receipt)) = AtomicBackboneReceive::admit(original, binding, effect).map_err(VcsError::InverseRefused)? {
                self.receiver = Some(owner);
                return Ok((AtomicInboxStep::Runnable, receipt));
            }
            return Ok((AtomicInboxStep::Runnable, Default::default()));
        }
        let receiver = self.receiver.as_mut().unwrap();
        if self.frame.is_some() {
            let receipt = receiver.push(&binding, &mut self.frame, effect).map_err(VcsError::InverseRefused)?;
            return Ok((AtomicInboxStep::Runnable, receipt));
        }
        let (ready, receipt) = receiver.seal_at_document(&binding, document, effect)?;
        self.ready = ready;
        Ok((if self.ready.is_some() { AtomicInboxStep::Ready } else { AtomicInboxStep::Runnable }, receipt))
    }

    /// 🎟️ Lends the whole authored group to the Store until its single publication accepts.
    pub fn ready(&self) -> Option<&VerifiedAtomicEdit> { self.ready.as_ref() }

    pub fn accept_ready(&mut self) -> Option<VerifiedAtomicEdit> { self.ready.take() }

    pub fn cleanup_due(&self) -> bool {
        self.receiver.as_ref().is_some_and(AtomicBackboneReceive::is_sealed)
    }

    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let result = self.close_original_frames(effect).map(|receipt| {
            if self.original_frames_terminal() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) }
        }).map_err(|error| ValueError::new(ValueRefusalKind::InvariantViolated, error.to_string()).into());
        RetirementPollExit::settle(effect, result)
    }

    pub fn close_receiver(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VcsError> {
        let Some(owner) = self.receiver.as_mut() else { return Ok(Default::default()); };
        let receipt = match RetirementPollExit::resume(owner.close(4096, effect)) {
            Ok(step) => step.progress(),
            Err(RetirementPollExit::Pending(_)) => Default::default(),
            Err(RetirementPollExit::Failed(failure)) => return Err(VcsError::InverseRefused(failure.into_value_error())),
        };
        if owner.terminal_is_empty() { self.receiver = None; }
        Ok(receipt)
    }

    pub fn close_original_frames(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VcsError> {
        if let Some(hot) = self.hot.as_mut() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<AtomicPortFrame>>() + size_of::<Option<CausalPayload>>(),
                release_bytes: hot.original.as_ref().map_or(0, Vec::capacity), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(VcsError::InverseRefused)? {
                return Ok(Default::default());
            }
            self.frame = hot.body.take();
            self.hot = None;
            return Ok(progress(demand));
        }
        if self.frame.is_some() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<CausalPayload>>() + size_of::<Option<ControlledRetirement<CausalPayload>>>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(VcsError::InverseRefused)? {
                return Ok(Default::default());
            }
            self.retiring_frame = Some(ControlledRetirement::new(self.frame.take().unwrap()).map_err(|(error, _)| VcsError::InverseRefused(error))?);
            return Ok(progress(demand));
        }
        if let Some(frame) = self.retiring_frame.as_mut() {
            let receipt = match RetirementPollExit::resume(frame.step(4096, effect)) {
                Ok(step) => step.progress(),
                Err(RetirementPollExit::Pending(_)) => Default::default(),
                Err(RetirementPollExit::Failed(failure)) => return Err(VcsError::InverseRefused(failure.into_value_error())),
            };
            if frame.terminal_is_empty() { self.retiring_frame = None; }
            return Ok(receipt);
        }
        self.close_receiver(effect)
    }

    pub fn original_frames_terminal(&self) -> bool { self.hot.is_none() && self.frame.is_none() && self.receiver.is_none() && self.retiring_frame.is_none() }
}

/// 📏️ Lends only the exact canonical mutation body of one bounded hot frame.
pub fn parse_mutation_hot(wire: &[u8]) -> Result<usize, VcsError> { parse_mutation_hot_source(wire) }

/// 📐️ Validates the exact canonical mutation wrapper over the original retained source.
pub fn parse_mutation_hot_source<S:semio_os_spr::RetainedWireByteSource+?Sized>(wire:&S)->Result<usize,VcsError>{
    let invalid=||VcsError::InverseRefused(invalid());let size=wire.original_source_identity().extent;
    if size>BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES{return Err(invalid())}let prefix=[1,1,0,1,0,8];
    for (index,expected) in prefix.iter().enumerate(){if wire.byte_at(index)!=Some(*expected){return Err(invalid())}}
    let mut extent=0usize;for index in 0..4{let byte=wire.byte_at(prefix.len()+index).ok_or_else(invalid)?;extent|=usize::from(byte&127)<<(index*7);if byte&128!=0{continue}let start=prefix.len()+index+1;if (index!=0&&byte==0)||size.checked_sub(start)!=Some(extent){return Err(invalid())}return Ok(start)}Err(invalid())
}

fn parse_atomic_hot(wire: &[u8]) -> Result<usize, VcsError> {
    let start = parse_mutation_hot(wire)?;
    semio_os_spr::atomic_group::AtomicBackbonePart::parse(&wire[start..]).map_err(VcsError::InverseRefused)?;
    Ok(start)
}

#[cfg(test)]
mod replay_frame_tests {
    use super::*;
    #[test]
    fn retained_hot_frame_moves_to_paid_pages_or_closes_without_publication() {
        use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,retirement::controlled::ControlledRetirement};
        use crate::OpBinary;
        let law:serde_json::Value=serde_json::from_str(include_str!("atomic-frame-bridge.json")).unwrap();
        let logical:Vec<u8>=law["logical"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
        let grant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
        fn run<R>(grant:RetainedCloneGrant,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{AuthoringWallet::new(grant,1<<20).run_invoked(grant,1<<20,|outer|{let mut effect=outer.reborrow(grant,1<<20).unwrap();f(&mut effect)}).unwrap().unwrap().output}
        let mut sender=AtomicBackboneSender::begin(&logical).unwrap();
        let mut physical=None;
        for _ in 0..10000{if physical.is_some(){break}run(grant,|effect|sender.advance(&logical,&mut physical,effect)).unwrap();}
        let physical=physical.unwrap();assert!(sender.terminal_is_empty());
        let (part,_)=AtomicBackbonePart::parse(&physical).unwrap();
        let digest=part.key.digest.iter().map(|byte|format!("{byte:02x}")).collect::<String>();
        assert_eq!(digest,law["sha256"].as_str().unwrap());
        let mut malformed=AtomicBackboneInbox::default();
        let mut input=Some(CausalPayload::try_from_slice(b"not-an-atomic-frame").unwrap());
        run(grant,|effect|malformed.advance(&mut input,[0;32],"document",effect)).unwrap();
        assert!(input.is_none());
        let mut refused=None;
        assert!(run(grant,|effect|malformed.advance_retained_frame(&mut refused,effect)).is_err());
        assert!(refused.is_none());assert_eq!(law["invalid"],"refused");
        for _ in 0..10000{if malformed.original_frames_terminal(){break}match run(grant,|effect|malformed.close(effect)){semio_framework_value::RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();},_=>{}}}
        assert!(malformed.original_frames_terminal());
        for cancel in [false,true]{
            let wire=crate::BackboneMessage::Mutations{envelopes:crate::original_outbox::OriginalBackboneMessageBytes::try_from_slice(&physical).unwrap()}.encode_op().unwrap();
            let mut original=Some(wire);let pointer=original.as_ref().unwrap().as_ptr();
            let mut inbox=AtomicBackboneInbox::default();
            let denied=RetainedCloneGrant{maximum_items:0,maximum_copy_bytes:0,maximum_capacity_bytes:0,..grant};
            assert_eq!(run(denied,|effect|inbox.take_hot(&mut original,effect)).unwrap(),RetainedCloneProgress::default());
            assert_eq!(original.as_ref().unwrap().as_ptr(),pointer);
            assert_eq!(law["denied"],"retained");
            run(grant,|effect|inbox.take_hot(&mut original,effect)).unwrap();assert!(original.is_none());
            let mut occupied=Some(CausalPayload::default());
            assert!(run(grant,|effect|inbox.advance_retained_frame(&mut occupied,effect)).is_err());
            assert!(occupied.is_some());occupied.take();
            let mut output=None;
            assert_eq!(run(denied,|effect|inbox.advance_retained_frame(&mut output,effect)).unwrap().1,RetainedCloneProgress::default());
            assert!(output.is_none());
            if cancel {
                run(grant,|effect|inbox.advance_retained_frame(&mut output,effect)).unwrap();
                for _ in 0..10000{if inbox.original_frames_terminal(){break}match run(grant,|effect|inbox.close(effect)){semio_framework_value::RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();},_=>{}}}
                assert!(inbox.original_frames_terminal());assert!(output.is_none());assert_eq!(law["cancel"],"retired");
            } else {
                for _ in 0..10000{if output.is_some(){break}run(grant,|effect|inbox.advance_retained_frame(&mut output,effect)).unwrap();}
                let body=output.take().expect("paid frame");assert_eq!(body.iter().collect::<Vec<_>>(),physical);assert_eq!(law["completed"],"exact");
                assert!(inbox.original_frames_terminal());
                let mut close=ControlledRetirement::new(body).unwrap_or_else(|_|panic!("frame retirement"));
                for _ in 0..10000{if close.terminal_is_empty(){break}match run(grant,|effect|close.step(4096,effect)){semio_framework_value::RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();},_=>{}}}
                assert!(close.terminal_is_empty());
            }
        }
    }

    #[test]
    fn original_hot_mutation_frame_requires_exact_canonical_extent() {
        let law: serde_json::Value = serde_json::from_str(include_str!("replay-frame.json")).unwrap();
        for row in law["cases"].as_array().unwrap() {
            let hex = row["wire"].as_str().unwrap();
            let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
            let actual = parse_mutation_hot(&bytes).ok();
            assert_eq!(actual, row["start"].as_u64().map(|n| n as usize), "{}", row["id"]);
        }
    }
}
