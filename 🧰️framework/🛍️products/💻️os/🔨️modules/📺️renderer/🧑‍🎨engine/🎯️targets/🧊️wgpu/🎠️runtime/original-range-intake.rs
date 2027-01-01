//! 📥️ Retains the exact shard wire owner during funded renderer admission.
use super::{ActorId, OriginalRangeOffer, ParallelRuntime, RangeReceiving, RetainedTurnInput, ShardOutcome};
use semio_framework_replication_mutation::parse_byte_file_url;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::OriginalSourceTurnIdentity;
use semio_plugin_host::shard::executor::{NativeRangeFrameLease, NativeRangeFrameView, NativeRangeInspection};
use std::future::Future;
use std::mem::{ManuallyDrop, size_of};
use std::task::{Context, Poll, Waker};

const MAX_RANGE_WIRE_BYTES: usize = 512;

struct DecodedRange {
    offer: Option<OriginalRangeOffer>,
    actor: ActorId,
    issued: RetainedTurnInput,
    source: OriginalSourceTurnIdentity,
    spent: RetainedCloneProgress,
    work: u64,
}

/// 🧷️ Keeps a claimed wire allocation and scheduler input before paid adoption.
pub struct PendingNativeRangeReceive {
    actor: ActorId,
    issued: RetainedTurnInput,
    frame: NativeRangeFrameLease,
    decoded: Option<DecodedRange>,
    #[cfg(feature = "testkit")]
    fixed_refusal: Option<FixedTestRefusal>,
}

/// 📦️ The paid renderer record and the still-resident exclusive wire lease.
pub struct RetainedNativeRangeReceive {
    frame: ManuallyDrop<Option<NativeRangeFrameLease>>,
    decoded: DecodedRange,
    acknowledgement: Option<NativeRangeAcknowledgement>,
    #[cfg(feature = "testkit")]
    fixed_retirement_permit: Option<(ActorId, RetainedTurnInput, u64)>,
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

fn cost(bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }
}

fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn wire_decode_quote(bytes: usize) -> Option<(RetirementDemand, u64)> {
    (bytes <= MAX_RANGE_WIRE_BYTES).then_some((cost(size_of::<Option<DecodedRange>>() + bytes), bytes as u64 + 1))
}

fn original_range(view: NativeRangeFrameView<'_>, actor: ActorId, issued: RetainedTurnInput) -> Option<OriginalRangeOffer> {
    if view.actor() != actor.0 { return None; }
    checked_range_wire(view.wire(), view.source(), view.sequence(), actor, issued)
}

fn checked_range_wire(
    wire: &[u8], source: &[u8], sequence: u64, actor: ActorId, issued: RetainedTurnInput,
) -> Option<OriginalRangeOffer> {
    if wire.first() != Some(&9) || wire.len() > MAX_RANGE_WIRE_BYTES { return None; }
    let mut offset = 0;
    let decoded = {
        let future = std::pin::pin!(ShardOutcome::pack_decode(wire, &mut offset));
        match future.poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(Ok(outcome)) => outcome,
            _ => return None,
        }
    };
    if offset != wire.len() { return None; }
    let offer = OriginalRangeOffer::checked(issued, decoded).ok()?;
    if offer.actor() != actor.0 || offer.source_identity().3 != sequence || offer.bytes().as_slice() != source { return None; }
    let file = parse_byte_file_url(offer.url())?;
    if offer.offset().checked_add(u64::from(offer.length()))? > file.byte_size { return None; }
    Some(offer)
}

fn receiving(offer: &OriginalRangeOffer) -> RangeReceiving {
    let ShardOutcome::OriginalRange {
        input, retained_policy, work_fuel, deadline_us, receiving_sequence, source_spent, source_work_units_spent, ..
    } = &offer.outcome else { unreachable!() };
    RangeReceiving {
        input: *input, remaining: *retained_policy, fuel: *work_fuel, deadline_us: *deadline_us,
        sequence: *receiving_sequence, spent: *source_spent, spent_work: *source_work_units_spent,
    }
}

impl ParallelRuntime {
    /// 📥️ Claims the exact actor frame or reports temporary contention to the renderer drain.
    pub async fn claim_native_range_receive(&self, actor: ActorId) -> NativeRangeInspection<PendingNativeRangeReceive> {
        let Some(issued) = self.kernel.issued_original_input(actor) else { return NativeRangeInspection::Stale; };
        let Some(record) = self.kernel.actor_record(actor).await else { return NativeRangeInspection::Stale; };
        let Some(executor) = self.shards.get(record.shard.0 as usize) else { return NativeRangeInspection::Stale; };
        let frame = executor.claim_native_range_frame(|view| {
            view.actor() == actor.0 && view.sequence() != 0 && view.wire().len() <= MAX_RANGE_WIRE_BYTES
                && view.issued_input().is_some_and(|input| super::checkout_within(input, issued))
        });
        match frame {
            NativeRangeInspection::Current(frame) if self.kernel.issued_original_input(actor) == Some(issued) => {
                NativeRangeInspection::Current(PendingNativeRangeReceive {
                    actor, issued, frame, decoded: None,
                    #[cfg(feature = "testkit")]
                    fixed_refusal: None,
                })
            }
            NativeRangeInspection::Busy => NativeRangeInspection::Busy,
            _ => NativeRangeInspection::Stale,
        }
    }

    /// 📏️ Quotes the bounded decode and receiving header without copying the wire.
    pub fn native_range_decode_quote(&self, pending: &PendingNativeRangeReceive) -> Option<(RetirementDemand, u64)> {
        Self::decode_quote(pending)
    }

    fn decode_quote(pending: &PendingNativeRangeReceive) -> Option<(RetirementDemand, u64)> {
        wire_decode_quote(pending.frame.inspect(|view| view.wire().len())?)
    }

    /// 🧾️ Decodes the claimed in-memory frame under a real renderer Source.
    pub fn decode_native_range_receive(
        &self, pending: &mut PendingNativeRangeReceive, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        Self::decode_checked_receive(self.kernel.issued_original_input(pending.actor), pending, effect)
    }

    fn decode_checked_receive(
        current: Option<RetainedTurnInput>, pending: &mut PendingNativeRangeReceive,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        if pending.decoded.is_some() || current != Some(pending.issued) {
            return Err(invalid("native range decoder lost its original checkout"));
        }
        #[cfg(feature = "testkit")]
        if pending.fixed_refusal.is_some() {
            return Err(invalid("native range decoder already has a fixed refusal owner"));
        }
        let source = effect.work_source_turn().ok_or_else(|| invalid("native range decoder has no renderer Source"))?;
        let (offer, demand, work) = match pending.frame.inspect_current(|view| {
            let (demand, work) = wire_decode_quote(view.wire().len())
                .ok_or_else(|| invalid("native range wire is out of bounds"))?;
            if !effect.funds(demand, work)? || !effect.performed(work)? {
                return Ok(None);
            }
            let offer = original_range(view, pending.actor, pending.issued)
                .ok_or_else(|| invalid("native range wire differs from the original checkout"))?;
            Ok(Some((offer, demand, work)))
        }) {
            NativeRangeInspection::Busy | NativeRangeInspection::Current(Ok(None)) => return Ok(Default::default()),
            NativeRangeInspection::Stale => return Err(invalid("native range decoder lost the executor checkout")),
            NativeRangeInspection::Current(result) => result?.expect("funded range decode"),
        };
        let spent = progress(demand);
        pending.decoded = Some(DecodedRange { offer: Some(offer), actor: pending.actor, issued: pending.issued, source, spent, work });
        Ok(spent)
    }

    /// 📏️ Quotes the two resident slot moves for the bounded renderer record.
    pub fn native_range_admission_quote(&self) -> (RetirementDemand, u64) { Self::admission_quote() }

    fn admission_quote() -> (RetirementDemand, u64) {
        let bytes = size_of::<Option<PendingNativeRangeReceive>>() + size_of::<Option<RetainedNativeRangeReceive>>();
        (cost(bytes), bytes as u64)
    }

    /// 🪢️ Moves the claim and decoded offer together under the same renderer Source and offered debit ceiling.
    pub fn admit_native_range_receive(
        &self, input: &mut Option<PendingNativeRangeReceive>, output: &mut Option<RetainedNativeRangeReceive>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let current = input.as_ref().and_then(|pending| self.kernel.issued_original_input(pending.actor));
        Self::admit_checked_receive(current, input, output, effect)
    }

    fn admit_checked_receive(
        current: Option<RetainedTurnInput>, input: &mut Option<PendingNativeRangeReceive>,
        output: &mut Option<RetainedNativeRangeReceive>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let pending = input.as_ref().ok_or_else(|| invalid("native range claim is absent"))?;
        let decoded = pending.decoded.as_ref().ok_or_else(|| invalid("native range claim is undecoded"))?;
        if output.is_some() || effect.work_source_turn() != Some(decoded.source) || current != Some(pending.issued) {
            return Err(invalid("native range admission Source or destination changed"));
        }
        let (demand, work) = Self::admission_quote();
        let offer = decoded.offer.as_ref().ok_or_else(|| invalid("native range offer is absent"))?;
        let receiver = receiving(offer);
        let spent = decoded.spent.checked_add(progress(demand))?;
        let total_work = decoded.work.checked_add(work).ok_or_else(|| invalid("native range receiver work overflow"))?;
        if !fits_receiver(spent, total_work, receiver.remaining, receiver.fuel) {
            return Err(invalid("native range receive loan does not cover the renderer record"));
        }
        if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(Default::default()); }
        let pending = input.take().expect("checked range claim");
        let mut decoded = pending.decoded.expect("checked range decoder");
        decoded.spent = spent;
        decoded.work = total_work;
        *output = Some(RetainedNativeRangeReceive { frame: ManuallyDrop::new(Some(pending.frame)), decoded, acknowledgement: None,
            #[cfg(feature = "testkit")]
            fixed_retirement_permit: None,
        });
        Ok(progress(demand))
    }
}

fn fits_receiver(spent: RetainedCloneProgress, work: u64, remaining: super::RetainedCloneGrant, fuel: u64) -> bool {
    spent.fits(remaining) && work <= fuel
}


const RANGE_ACK_WIRE_BYTES: usize = 1 + 18 * size_of::<u64>() + 3;

/// 🧾️ Canonical positive acknowledgement prepared from the actual paid renderer record.
pub struct NativeRangeAcknowledgement {
    actor: ActorId,
    input: RetainedTurnInput,
    sequence: u64,
    spent: RetainedCloneProgress,
    work: u64,
    receive_cap: RangeReceiving,
    wire: [u8; RANGE_ACK_WIRE_BYTES],
    request: u64,
    operation: u64,
    generation: u64,
    revision: [u8; 32],
}

impl NativeRangeAcknowledgement {
    /// 🎫️ Names the exact actor, issued checkout and receiving sequence.
    pub fn checkout(&self) -> (ActorId, RetainedTurnInput, u64) { (self.actor, self.input, self.sequence) }

    /// 🪪️ Names the mounted request, operation, generation and document revision.
    pub fn request_identity(&self) -> (u64, u64, u64, [u8; 32]) {
        (self.request, self.operation, self.generation, self.revision)
    }

    /// 🧮️ Returns the checked paid receive and acknowledgement debit.
    pub fn renderer_debit(&self) -> (RetainedCloneProgress, u64) { (self.spent, self.work) }

    /// 🔗️ Borrows the fixed canonical frame for the eventual originating-executor transaction.
    pub fn wire(&self) -> &[u8] { &self.wire }
}

fn encode_ack(
    actor: ActorId, input: RetainedTurnInput, sequence: u64, spent: RetainedCloneProgress, work: u64, accepted: bool,
) -> [u8; RANGE_ACK_WIRE_BYTES] {
    let mut wire = [0; RANGE_ACK_WIRE_BYTES];
    wire[0] = 5;
    let fields = [
        actor.0, input.operation, input.generation, input.epoch,
        input.work.clock_binding, input.work.absolute_deadline_us, input.work.fuel,
        input.grant.maximum_items as u64, input.grant.maximum_copy_bytes as u64,
        input.grant.maximum_capacity_bytes as u64, input.grant.maximum_release_bytes as u64,
        input.grant.maximum_depth as u64, spent.copied_items as u64, spent.copied_bytes as u64,
        spent.retained_capacity_bytes as u64, spent.released_bytes as u64, work,
    ];
    let tail = 1 + fields.len() * size_of::<u64>();
    for (slot, value) in wire[1..tail].chunks_exact_mut(size_of::<u64>()).zip(fields) {
        slot.copy_from_slice(&value.to_le_bytes());
    }
    let sequence_at = tail + 2;
    wire[sequence_at..sequence_at + size_of::<u64>()].copy_from_slice(&sequence.to_le_bytes());
    wire[RANGE_ACK_WIRE_BYTES - 1] = u8::from(accepted);
    wire
}

impl ParallelRuntime {
    /// 📏️ Quotes the fixed acknowledgement record and in-place wire construction.
    pub fn native_range_acknowledgement_quote(&self) -> (RetirementDemand, u64) { Self::acknowledgement_quote() }

    fn acknowledgement_quote() -> (RetirementDemand, u64) {
        let bytes = size_of::<Option<NativeRangeAcknowledgement>>() + RANGE_ACK_WIRE_BYTES;
        (cost(bytes), bytes as u64)
    }

    /// 🪙️ Prepares one reply only while the same raw frame, remote checkout and paid renderer Source are held.
    pub fn prepare_native_range_acknowledgement(
        &self, received: &mut RetainedNativeRangeReceive, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let current = self.kernel.issued_original_input(received.decoded.actor);
        Self::prepare_checked_acknowledgement(current, received, effect)
    }

    fn prepare_checked_acknowledgement(
        current: Option<RetainedTurnInput>, received: &mut RetainedNativeRangeReceive, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let frame = received.frame.as_ref().ok_or_else(|| invalid("native range wire already returned"))?;
        let decoded = &received.decoded;
        if effect.work_source_turn() != Some(decoded.source) {
            return Err(invalid("native range acknowledgement changed renderer Source"));
        }
        if received.acknowledgement.is_some() { return Ok(Default::default()); }
        let offer = decoded.offer.as_ref().ok_or_else(|| invalid("native range offer is absent"))?;
        let actor = ActorId(offer.actor());
        if current != Some(decoded.issued) {
            return Err(invalid("native range acknowledgement changed actor checkout"));
        }
        if !frame.checkout_is_current() { return Ok(Default::default()); }
        let receiver = receiving(offer);
        let (demand, work) = Self::acknowledgement_quote();
        let spent = decoded.spent.checked_add(progress(demand))?;
        let total_work = decoded.work.checked_add(work).ok_or_else(|| invalid("native range acknowledgement work overflow"))?;
        if !fits_receiver(spent, total_work, receiver.remaining, receiver.fuel) {
            return Err(invalid("native range loan cannot fund its acknowledgement"));
        }
        if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(Default::default()); }
        let wire = encode_ack(actor, receiver.input, receiver.sequence, spent, total_work, true);
        received.acknowledgement = Some(NativeRangeAcknowledgement {
            actor, input: receiver.input, sequence: receiver.sequence, spent, work: total_work, receive_cap: receiver, wire,
            request: offer.request_id(), operation: offer.operation(), generation: offer.generation(), revision: offer.revision(),
        });
        Ok(progress(demand))
    }
}
impl RetainedNativeRangeReceive {
    /// 🧾️ Borrows the funded reply while its exact raw frame remains held.
    pub fn acknowledgement(&self) -> Option<&NativeRangeAcknowledgement> { self.acknowledgement.as_ref() }

    /// 📄️ Borrows the exact renderer-admitted packet while its raw owner remains here.
    pub fn offer(&self) -> Option<&OriginalRangeOffer> { self.frame.as_ref()?; self.decoded.offer.as_ref() }

    /// 🧮️ Observes the receiver debit paid by the host under the offered ceiling.
    pub fn renderer_debit(&self) -> Option<(RetainedCloneProgress, u64)> {
        self.frame.as_ref().map(|_| self.acknowledgement.as_ref().map_or((self.decoded.spent, self.decoded.work), NativeRangeAcknowledgement::renderer_debit))
    }

 
    /// 🔒️ Matches the entire offer and live claimed bytes under the same funded host Source.
    pub fn matches_prepared_offer(&self, offer: &OriginalRangeOffer, effect: &RetainedAllocationEffect<'_>) -> bool {
        let (Some(frame), Some(ack)) = (self.frame.as_ref(), self.acknowledgement.as_ref()) else { return false; };
        effect.work_source_turn() == Some(self.decoded.source) && self.decoded.offer.is_none()
            && offer.actor() == ack.actor.0 && receiving(offer) == ack.receive_cap
            && frame.checkout_is_current()
            && frame.inspect(|view| view.actor() == offer.actor() && view.sequence() == ack.sequence
                && view.source() == offer.bytes().as_slice()) == Some(true)
    }

    /// 📏️ Quotes the exact fixed offer move to the pool before executor acknowledgement.
    pub fn prepared_offer_quote() -> (RetirementDemand, u64) {
        let bytes = 2 * size_of::<Option<OriginalRangeOffer>>();
        (cost(bytes), bytes as u64)
    }

    /// 📦️ Moves the checked packet once while keeping its raw frame and paid acknowledgement resident.
    pub fn take_prepared_offer_into(
        &mut self, slot: &mut Option<OriginalRangeOffer>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let frame = self.frame.as_ref().ok_or_else(|| invalid("native range frame was already returned"))?;
        if self.acknowledgement.is_none() || self.decoded.offer.is_none() || slot.is_some()
            || effect.work_source_turn() != Some(self.decoded.source) {
            return Err(invalid("native range pool handoff has no exact prepared offer or vacant slot"));
        }
        let (demand, work) = Self::prepared_offer_quote();
        if !frame.checkout_is_current() || !effect.funds(demand, work)? || !effect.performed(work)? {
            return Ok(Default::default());
        }
        *slot = self.decoded.offer.take();
        Ok(progress(demand))
    }

    /// 📏️ Quotes the paid move back into the existing frame-owner slot.
    pub fn frame_return_quote() -> (RetirementDemand, u64) {
        let bytes = 2 * size_of::<Option<NativeRangeFrameLease>>() + size_of::<Option<NativeRangeAcknowledgement>>();
        (cost(bytes), bytes as u64)
    }

    /// ↩️ Returns the same lease without dropping the actual wire owner or accepting the guest request.
    pub fn return_frame_into(
        &mut self, slot: &mut Option<NativeRangeFrameLease>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        if self.frame.is_none() || slot.is_some() || effect.work_source_turn() != Some(self.decoded.source) {
            return Err(invalid("native range frame return lost its Source or destination"));
        }
        let (demand, work) = Self::frame_return_quote();
        if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(Default::default()); }
        *slot = self.frame.take();
        self.acknowledgement = None;
        Ok(progress(demand))
    }
}

impl Drop for RetainedNativeRangeReceive {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.frame.is_none(), "renderer range receive requires paid frame return");
    }
}


/// 🧷️ A positive acknowledgement applied to the parked actor and settled by the renderer Source.
pub struct SettledNativeRangeAcknowledgement {
    committed: bool,
    source: OriginalSourceTurnIdentity,
    actor: ActorId,
    input: RetainedTurnInput,
    receiving_sequence: u64,
    request: u64,
    operation: u64,
    generation: u64,
    revision: [u8; 32],
}

impl SettledNativeRangeAcknowledgement {
    /// 🎫️ Returns the exact scheduler checkout and receiving sequence only after settlement.
    pub fn checkout(&self) -> Option<(ActorId, RetainedTurnInput, u64)> {
        self.committed.then_some((self.actor, self.input, self.receiving_sequence))
    }

    /// 🧷️ Checks the original renderer effect while leaving the host Source identity opaque.
    pub fn matches_source(&self, effect: &RetainedAllocationEffect<'_>) -> bool {
        self.committed && effect.work_source_turn() == Some(self.source)
    }

    /// 🪪️ Returns the request, mounted operation, mounted generation and document revision.
    pub fn request_identity(&self) -> Option<(u64, u64, u64, [u8; 32])> {
        self.committed.then_some((self.request, self.operation, self.generation, self.revision))
    }
}

#[cfg(feature = "testkit")]
#[derive(Clone, Copy, PartialEq, Eq)]
enum FixedTestRefusalPhase { Prepared, Applied, Permitted }

#[cfg(feature = "testkit")]
struct FixedTestRefusal {
    source: OriginalSourceTurnIdentity,
    checkout: (ActorId, RetainedTurnInput, u64),
    wire: [u8; RANGE_ACK_WIRE_BYTES],
    phase: FixedTestRefusalPhase,
}

#[cfg(feature = "testkit")]
fn post_test_retirement_checkout(
    checkout: (ActorId, RetainedTurnInput, u64),
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<Option<(ActorId, RetainedTurnInput, u64)>, semio_framework_job::OriginalTurnFailure> {
    use semio_framework_job::receive_original_retained_work;
    use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome};
    let bytes = size_of::<Option<(ActorId, RetainedTurnInput, u64)>>();
    let demand = cost(bytes);
    let work = bytes as u64;
    let mut permit = None;
    let grant = cx.retained_grant();
    let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
        if !effect.funds(demand, work)? || !effect.performed(work)? {
            return Ok::<_, ValueError>(RetainedCloneStep::Progress(Default::default()));
        }
        permit = Some(checkout);
        Ok(RetainedCloneStep::Progress(progress(demand)))
    })? else { return Ok(None); };
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
    Ok(permit)
}

#[cfg(feature = "testkit")]
impl ParallelRuntime {
    /// 🧪️ Opts the exact actor's executor into the bounded native range test route.
    pub async fn enable_test_native_range_receive(&self, actor: ActorId) -> bool {
        let Some(record) = self.kernel.actor_record(actor).await else { return false; };
        self.shards.get(record.shard.0 as usize).is_some_and(|executor| executor.enable_test_original_range_capture())
    }

    /// ↩️ Declines an unadmitted frame and returns the original owner for paid retirement.
    pub fn refuse_test_raw_range_into(
        &self, pending: &mut Option<PendingNativeRangeReceive>, raw: &mut Option<Vec<u8>>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let current = pending.as_ref().and_then(|pending| self.kernel.issued_original_input(pending.actor));
        Self::refuse_test_checked_raw_range(current, pending, raw, effect)
    }

    fn refuse_test_checked_raw_range(
        current: Option<RetainedTurnInput>, pending: &mut Option<PendingNativeRangeReceive>,
        raw: &mut Option<Vec<u8>>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let owner = pending.as_ref().ok_or_else(|| invalid("native range refusal has no original owner"))?;
        if owner.frame.test_is_fixed() || owner.decoded.is_some() || raw.is_some() || current != Some(owner.issued) || effect.work_source_turn().is_none() {
            return Err(invalid("native range refusal requires an unadmitted checkout, Source and vacant return slot"));
        }
        let (input, sequence) = owner.frame.inspect(|view| {
            let input = view.issued_input()?;
            (view.actor() == owner.actor.0 && super::checkout_within(input, owner.issued) && view.sequence() != 0)
                .then_some((input, view.sequence()))
        }).flatten().ok_or_else(|| invalid("native range refusal changed the leased wire checkout"))?;
        let demand = cost(size_of::<Option<PendingNativeRangeReceive>>() + size_of::<Option<Vec<u8>>>() + RANGE_ACK_WIRE_BYTES);
        let work = demand.copy_bytes as u64;
        if !effect.funds(demand, work)? || !effect.performed(work)? {
            return Ok(Default::default());
        }
        let refusal = encode_ack(owner.actor, input, sequence, Default::default(), 0, false);
        if owner.frame.test_acknowledgement_status() != Some(false) && !owner.frame.apply_test_acknowledgement(&refusal) {
            return Ok(Default::default());
        }
        let mut owner = pending.take().expect("checked range refusal owner");
        match owner.frame.take_test_refused() {
            Ok(wire) => {
                *raw = Some(wire);
                Ok(progress(demand))
            }
            Err(frame) => {
                owner.frame = frame;
                *pending = Some(owner);
                Ok(Default::default())
            }
        }
    }

    /// ↪️ Declines an unadmitted fixed frame and separately funds its in-place retirement.
    pub fn refuse_test_fixed_range_step(
        &self, pending: &mut Option<PendingNativeRangeReceive>, cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let current = pending.as_ref().and_then(|owner| self.kernel.issued_original_input(owner.actor));
        Self::refuse_test_checked_fixed_range_step(current, pending, cx)
    }

    fn refuse_test_checked_fixed_range_step(
        current: Option<RetainedTurnInput>, pending: &mut Option<PendingNativeRangeReceive>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::receive_original_retained_work;
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome};
        let owner = pending.as_mut().ok_or_else(|| invalid("fixed test refusal has no original owner"))?;
        let source = cx.original_source_turn_identity().ok_or_else(|| invalid("fixed test refusal requires a host Source"))?;
        if owner.decoded.is_some() || !owner.frame.test_is_fixed() || current != Some(owner.issued) {
            return Err(invalid("fixed test refusal requires the exact unadmitted checkout").into());
        }
        if cx.is_cancelled() { return Ok(false); }
        if owner.fixed_refusal.is_none() {
            let checkout = match owner.frame.inspect_current(|view| {
                let input = view.issued_input()?;
                (view.actor() == owner.actor.0 && view.sequence() != 0 && super::checkout_within(input, owner.issued))
                    .then_some((owner.actor, input, view.sequence()))
            }) {
                NativeRangeInspection::Busy => return Ok(false),
                NativeRangeInspection::Current(Some(checkout)) => checkout,
                _ => return Err(invalid("fixed test refusal lost its current wire").into()),
            };
            let mut prepared = None;
            let demand = cost(size_of::<Option<FixedTestRefusal>>());
            let work = demand.copy_bytes as u64;
            let grant = cx.retained_grant();
            let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
                if !effect.funds(demand, work)? || !effect.performed(work)? {
                    return Ok::<_, ValueError>(RetainedCloneStep::Progress(Default::default()));
                }
                let (actor, input, sequence) = checkout;
                let wire = encode_ack(actor, input, sequence, Default::default(), 0, false);
                prepared = Some(FixedTestRefusal { source, checkout, wire, phase: FixedTestRefusalPhase::Prepared });
                Ok(RetainedCloneStep::Progress(progress(demand)))
            })? else { return Ok(false); };
            receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
            owner.fixed_refusal = prepared;
            return Ok(false);
        }
        let refusal = owner.fixed_refusal.as_mut().expect("checked fixed refusal");
        if refusal.source != source {
            return Err(invalid("fixed test refusal changed host Source").into());
        }
        match refusal.phase {
            FixedTestRefusalPhase::Prepared => {
                if owner.frame.apply_test_acknowledgement(&refusal.wire) {
                    refusal.phase = FixedTestRefusalPhase::Applied;
                } else if owner.frame.test_fixed_receipt_failed() {
                    return Err(invalid("fixed test refusal failed with retained source custody").into());
                }
            }
            FixedTestRefusalPhase::Applied => {
                if post_test_retirement_checkout(refusal.checkout, cx)?.is_some() {
                    refusal.phase = FixedTestRefusalPhase::Permitted;
                }
            }
            FixedTestRefusalPhase::Permitted => {
                let mut owner = pending.take().expect("permitted fixed refusal retains its owner");
                match owner.frame.release_test_fixed_for_retirement() {
                    Ok(()) => return Ok(true),
                    Err(frame) => {
                        owner.frame = frame;
                        *pending = Some(owner);
                    }
                }
            }
        }
        Ok(false)
    }

    /// 🧪️ Applies the paid acknowledgement to the actual executor without retiring its raw owner.
    pub fn apply_test_paid_native_range_acknowledgement(
        &self, received: &RetainedNativeRangeReceive, settled: &mut Option<SettledNativeRangeAcknowledgement>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let current = self.kernel.issued_original_input(received.decoded.actor);
        Self::apply_test_checked_acknowledgement(current, received, settled, cx)
    }

    fn apply_test_checked_acknowledgement(
        current: Option<RetainedTurnInput>, received: &RetainedNativeRangeReceive,
        settled: &mut Option<SettledNativeRangeAcknowledgement>, cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::receive_original_retained_work;
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome};
        use semio_framework_value::retained_clone::retained_clone_grant_admits;
        let decoded = &received.decoded;
        let (Some(frame), Some(ack)) = (received.frame.as_ref(), received.acknowledgement()) else {
            return Err(invalid("native range test acknowledgement is absent").into());
        };
        if settled.is_some() || decoded.offer.is_some() || cx.original_source_turn_identity() != Some(decoded.source)
            || current != Some(decoded.issued) {
            return Err(invalid("native range test acknowledgement changed checkout or host Source").into());
        }
        let demand = cost(size_of::<Option<([u8; RANGE_ACK_WIRE_BYTES], SettledNativeRangeAcknowledgement)>>());
        let work = demand.copy_bytes as u64;
        let grant = cx.retained_grant();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < work || !retained_clone_grant_admits(grant, demand) {
            return Ok(false);
        }
        let mut staged = None;
        let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
            if !frame.checkout_is_current() || !effect.funds(demand, work)? || !effect.performed(work)? {
                return Ok::<_, ValueError>(RetainedCloneStep::Progress(Default::default()));
            }
            staged = Some((ack.wire, SettledNativeRangeAcknowledgement {
                committed: false, source: decoded.source, actor: ack.actor, input: ack.input, receiving_sequence: ack.sequence,
                request: ack.request, operation: ack.operation, generation: ack.generation, revision: ack.revision,
            }));
            Ok(RetainedCloneStep::Progress(progress(demand)))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
        let Some((wire, mut ready)) = staged else { return Ok(false); };
        if cx.is_cancelled() { return Ok(false); }
        if !frame.apply_test_acknowledgement(&wire) {
            if frame.test_fixed_receipt_failed() {
                return Err(invalid("fixed test receipt failed with retained source custody").into());
            }
            return Ok(false);
        }
        ready.committed = true;
        *settled = Some(ready);
        Ok(true)
    }

}

 
#[cfg(feature = "testkit")]
impl RetainedNativeRangeReceive {
    /// 🧱 Indicates that the wire lives in the actor shard rather than an executor allocation.
    pub fn holds_test_fixed_wire(&self) -> bool {
        self.frame.as_ref().is_some_and(NativeRangeFrameLease::test_is_fixed)
    }

    /// ♻️ Returns a projected fixed test lease only after posting its renderer retirement permit.
    pub fn finish_test_fixed_retirement_step(
        &mut self, settled: &SettledNativeRangeAcknowledgement,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(ack) = self.acknowledgement.as_ref() else { return Err(invalid("fixed test acknowledgement is absent").into()); };
        let checkout = ack.checkout();
        if cx.original_source_turn_identity() != Some(self.decoded.source) || settled.checkout() != Some(checkout)
            || settled.request_identity() != Some(ack.request_identity()) || settled.source != self.decoded.source
            || !self.holds_test_fixed_wire() {
            return Err(invalid("fixed test retirement changed checkout or host Source").into());
        }
        if cx.is_cancelled() { return Ok(false); }
        if self.fixed_retirement_permit != Some(checkout) {
            if self.fixed_retirement_permit.is_some() {
                return Err(invalid("fixed test retirement permit changed checkout").into());
            }
            self.fixed_retirement_permit = post_test_retirement_checkout(checkout, cx)?;
            return Ok(false);
        }
        let frame = self.frame.take().expect("checked fixed test lease");
        match frame.release_test_fixed_for_retirement() {
            Ok(()) => {
                self.fixed_retirement_permit = None;
                self.acknowledgement = None;
                Ok(true)
            }
            Err(frame) => {
                *self.frame = Some(frame);
                Ok(false)
            }
        }
    }

    /// 📏️ Quotes the claimed frame move into an empty resident test receiver slot.
    pub fn test_acknowledged_wire_quote() -> (RetirementDemand, u64) {
        let bytes = 2 * size_of::<Option<NativeRangeFrameLease>>() + 2 * size_of::<Option<Vec<u8>>>()
            + size_of::<Option<NativeRangeAcknowledgement>>();
        (cost(bytes), bytes as u64)
    }

    /// 🧪️ Returns the very same positively acknowledged Vec after projection, without encoding or cloning it.
    pub fn take_test_acknowledged_wire_into(
        &mut self, settled: &SettledNativeRangeAcknowledgement, slot: &mut Option<Vec<u8>>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let (Some(frame), Some(ack)) = (self.frame.as_ref(), self.acknowledgement.as_ref()) else {
            return Err(invalid("native test wire or acknowledgement is absent"));
        };
        if !settled.matches_source(effect) || effect.work_source_turn() != Some(self.decoded.source)
            || settled.checkout() != Some(ack.checkout())
            || settled.request_identity() != Some((ack.request, ack.operation, ack.generation, ack.revision))
            || slot.is_some() || frame.test_is_fixed() {
            return Err(invalid("native test wire does not match the settled acknowledgement or its destination"));
        }
        let (demand, work) = Self::test_acknowledged_wire_quote();
        if frame.test_acknowledgement_status() != Some(true) || !effect.funds(demand, work)? || !effect.performed(work)? {
            return Ok(Default::default());
        }
        let frame = self.frame.take().expect("checked native test wire lease");
        match frame.take_test_acknowledged() {
            Ok(bytes) => {
                *slot = Some(bytes);
                self.acknowledgement = None;
                Ok(progress(demand))
            }
            Err(frame) => {
                *self.frame = Some(frame);
                Ok(progress(cost(2 * size_of::<Option<NativeRangeFrameLease>>())))
            }
        }
    }
}

#[cfg(all(test, feature = "testkit"))]
#[path = "original-range-integration-test.rs"]
mod worker_integration;

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::RetainedCloneGrant;

    #[test]
    fn renderer_receive_debit_never_exceeds_either_issued_currency() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("original-range-intake.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let number = |name| row[name].as_u64().unwrap() as usize;
            let spent = RetainedCloneProgress { copied_items: 2, copied_bytes: number("copy"), ..Default::default() };
            let remaining = RetainedCloneGrant {
                maximum_items: number("items"), maximum_copy_bytes: number("grant"),
                maximum_depth: 1, ..Default::default()
            };
            assert_eq!(fits_receiver(spent, number("work") as u64, remaining, number("fuel") as u64), row["allowed"].as_bool().unwrap());
        }
    }
 
    #[test]
    fn native_capture_requires_the_exact_wire_actor_checkout_sequence_and_extent() {
        use semio_framework_actor::retained_turn::OriginalActorTurnWork;
        let cases: serde_json::Value = serde_json::from_str(include_str!("original-range-intake-wire.json")).unwrap();
        let grant = RetainedCloneGrant {
            maximum_items: 64, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096,
            maximum_release_bytes: 4096, maximum_depth: 8,
        };
        let issued = RetainedTurnInput {
            operation: 19, generation: 1, epoch: 4, grant,
            work: OriginalActorTurnWork { clock_binding: 3, absolute_deadline_us: 2000, fuel: 4000 },
        };
        for row in cases.as_array().unwrap() {
            let number = |name| row[name].as_u64().unwrap();
            let url = row["url"].as_str().unwrap();
            let mut source = [0; 156];
            source[..8].copy_from_slice(&7_u64.to_le_bytes());
            source[8..16].copy_from_slice(&9_u64.to_le_bytes());
            source[16..24].copy_from_slice(&3_u64.to_le_bytes());
            source[56..64].copy_from_slice(&number("offset").to_le_bytes());
            source[64..68].copy_from_slice(&(number("length") as u32).to_le_bytes());
            source[68] = url.len() as u8;
            source[69..69 + url.len()].copy_from_slice(url.as_bytes());
            let outcome = ShardOutcome::OriginalRange {
                actor: 7, input: issued, retained_policy: grant, work_fuel: 4000, deadline_us: 2000,
                receiving_sequence: 1, source_spent: Default::default(), source_work_units_spent: 0, bytes: source,
            };
            let mut wire = Vec::new();
            {
                let encode = std::pin::pin!(outcome.pack_encode(&mut wire));
                assert!(matches!(encode.poll(&mut Context::from_waker(Waker::noop())), Poll::Ready(Ok(()))));
            }
            if row["trailing"].as_bool().unwrap() { wire.push(0); }
            let candidate = RetainedTurnInput { epoch: number("epoch"), ..issued };
            let decoded = checked_range_wire(&wire, &source, number("sequence"), ActorId(number("actor")), candidate);
            assert_eq!(decoded.is_some(), row["admitted"].as_bool().unwrap());
        }
    }
 
    #[test]
    fn inline_acknowledgement_matches_the_shard_wire_codec() {
        use semio_framework_actor::retained_turn::OriginalActorTurnWork;
        use super::super::{RetainedCloneGrant, ShardFrame};
        let row: serde_json::Value = serde_json::from_str(include_str!("original-range-ack.json")).unwrap();
        let value = |name| row[name].as_u64().unwrap();
        let grant = |name| row["grant"][name].as_u64().unwrap() as usize;
        let spent = |name| row["spent"][name].as_u64().unwrap() as usize;
        let actor = ActorId(value("actor"));
        let input = RetainedTurnInput {
            operation: value("operation"), generation: value("generation"), epoch: value("epoch"),
            work: OriginalActorTurnWork { clock_binding: value("clock"), absolute_deadline_us: value("deadline"), fuel: value("fuel") },
            grant: RetainedCloneGrant {
                maximum_items: grant("items"), maximum_copy_bytes: grant("copy"),
                maximum_capacity_bytes: grant("capacity"), maximum_release_bytes: grant("release"),
                maximum_depth: grant("depth"),
            },
        };
        let spent = RetainedCloneProgress {
            copied_items: spent("items"), copied_bytes: spent("copy"),
            retained_capacity_bytes: spent("capacity"), released_bytes: spent("release"),
        };
        let sequence = value("sequence");
        let work = value("work");
        for (accepted, debit, work_units, fixture) in [
            (true, spent, work, "wire"),
            (false, RetainedCloneProgress::default(), 0, "refusalWire"),
        ] {
            let wire = encode_ack(actor, input, sequence, debit, work_units, accepted);
            let expected = ShardFrame::RangeReceived {
                actor, input, receiving_sequence: sequence, spent: debit, work_units_spent: work_units, accepted,
            };
            let mut canonical = Vec::new();
            {
                let encode = std::pin::pin!(expected.pack_encode(&mut canonical));
                assert!(matches!(encode.poll(&mut Context::from_waker(Waker::noop())), Poll::Ready(Ok(()))));
            }
            assert_eq!(wire.as_slice(), canonical.as_slice());
            let hex: String = wire.iter().map(|byte| format!("{byte:02x}")).collect();
            assert_eq!(hex, row[fixture].as_str().unwrap());
        }
    }
 
    #[test]
    fn only_a_settled_receipt_exposes_the_checkout_to_its_original_renderer_source() {
        use semio_framework_actor::retained_turn::OriginalActorTurnWork;
        use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
        use super::super::RetainedCloneGrant;
        let cases: serde_json::Value = serde_json::from_str(include_str!("original-range-settlement.json")).unwrap();
        let grant = RetainedCloneGrant {
            maximum_items: 64, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096,
            maximum_release_bytes: 4096, maximum_depth: 8,
        };
        let input = RetainedTurnInput {
            operation: 9, generation: 1, epoch: 5, grant,
            work: OriginalActorTurnWork { clock_binding: 3, absolute_deadline_us: 2000, fuel: 4000 },
        };
        let make_caller = |id| {
            let mut caller = OriginalJobFixtureCaller::admit(OperationId(id), Generation(1), grant, default_now_us, u64::MAX, 10_000_000);
            caller.retain_dispatch().unwrap();
            caller
        };
        let mut original = make_caller(31);
        let mut foreign = make_caller(32);
        let source = original.with_source_effect(grant, |effect| effect.work_source_turn()).ok().unwrap().unwrap();
        for row in cases.as_array().unwrap() {
            let flag = |name| row[name].as_bool().unwrap();
            let receipt = SettledNativeRangeAcknowledgement {
                committed: flag("admitted") && flag("posted"), source, actor: ActorId(7), input,
                receiving_sequence: 4, request: 11, operation: 13, generation: 2, revision: [4; 32],
            };
            assert_eq!(receipt.checkout().is_some(), flag("checkout"));
            assert_eq!(receipt.request_identity().is_some(), flag("checkout"));
            let caller = if flag("original") { &mut original } else { &mut foreign };
            assert_eq!(caller.with_source_effect(grant, |effect| receipt.matches_source(effect)).ok().unwrap(), flag("matches"));
        }
        original.retire(grant);
        foreign.retire(grant);
    }
}
