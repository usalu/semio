//! 📥️ Starts native membership only after actor return and settlement of the older Shell publication.

use super::{ShellNativeRangeSources, ShellSyncChannel, ShellSyncOwner};
use semio_renderer_wgpu_program_bridge::{
    native_query_replies::NativeQueryDocument, NativeCurrentByteIdentity, NativeRangeHostSourceWitness, NativeRangeLease, NativeRangeBodyChallenge, NativeRangeMembershipReceipt, ProgramBridgeEntry, ProgramFault,
};
use semio_renderer_wgpu_shell_surfaces::ShellPoolFuture;
use semio_renderer_wgpu_native_archive::range_recipient::{NativeRangeBodyIdentity, NativeRangeCompletedBody, NativeRangeRecipient};
use semio_renderer_wgpu_native_archive::range_handback::NativeRangeHandback;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use std::sync::{Arc, mpsc};

impl semio_renderer_wgpu_native_archive::range_read_job::NativeRangeReadSources for ShellNativeRangeSources {
    fn source_count(&self) -> usize { ShellNativeRangeSources::source_count(self) }

    fn open_exact_source(&self, index: usize, hash: &semio_framework_blob_folder::BlobAddress, extent: usize)
        -> Result<Option<semio_framework_blob_folder::ExactBlobFile>, semio_framework_blob_folder::BlobError>
    {
        ShellNativeRangeSources::open_exact_source(self, index, hash, extent)
    }
}

type Answer = (NativeRangeLease, Result<Option<NativeRangeMembershipReceipt>, ProgramFault>);

struct QueryTask {
    task: Arc<ShellPoolFuture>,
    answer: mpsc::Receiver<Answer>,
}

impl QueryTask {
    fn start(program: ProgramBridgeEntry, owner: ShellSyncOwner, range: NativeRangeLease, expected: Option<NativeCurrentByteIdentity>, challenge: Option<NativeRangeBodyChallenge>) -> Self {
        let (sender, answer) = mpsc::sync_channel(1);
        let task = ShellPoolFuture::spawn(
            semio_renderer_wgpu_host_base::renderer_worker_pool(),
            semio_framework_async::Lane::Interactive,
            async move {
                let document = NativeQueryDocument {
                    app_id: &owner.app_id,
                    generation: owner.binding_generation,
                    actor_uri: &owner.actor_uri,
                    document_key: &owner.document_key,
                };
                let result = match (expected, challenge) {
                    (Some(expected), Some(challenge)) => program.read_native_range_body_membership_receipt(&range, document, expected, challenge).await,
                    (None, None) => program.read_native_range_membership_receipt(&range, document, None).await,
                    _ => Err("native-query.invalid-body-challenge".into()),
                };
                let _ = sender.try_send((range, result));
                semio_renderer_wgpu_host_base::wake_host();
            },
        );
        Self { task, answer }
    }
}

impl Drop for QueryTask {
    fn drop(&mut self) { self.task.cancel(); }
}

enum MembershipPhase {
    Waiting(NativeRangeLease),
    Querying(QueryTask),
    Authorized(NativeRangeLease, NativeRangeMembershipReceipt),
}

/// 🚦️ Reports what the frame owner must do with the retained membership check.
pub enum NativeRangeMembershipProgress { Pending, Advanced, Discard, Refused(ProgramFault) }

/// 🧷️ Holds one range outside the ordinary Shell I/O lane until its checkout returns.
pub struct ShellNativeRangeMembership {
    owner: ShellSyncOwner,
    sources: Arc<ShellNativeRangeSources>,
    expected: Option<NativeCurrentByteIdentity>,
    challenge: Option<NativeRangeBodyChallenge>,
    phase: Option<MembershipPhase>,
}

fn can_begin_membership(actor_returned: bool, checkout_returned: bool, other_checkout: bool, current: bool) -> bool {
    actor_returned && checkout_returned && !other_checkout && current
}

fn matches_original_identity(expected: Option<NativeCurrentByteIdentity>, observed: NativeCurrentByteIdentity) -> bool {
    expected.is_none_or(|expected| expected == observed)
}

fn matches_completed_body(url_and_range: bool, length: bool, identity: bool) -> bool {
    url_and_range && length && identity
}

fn can_form_publication_candidate(current: bool, live: bool, actor_returned: bool, checkout_returned: bool, owner: bool, actor_identity: bool, body: bool) -> bool {
    current && live && actor_returned && checkout_returned && owner && actor_identity && body
}

fn matches_host_lineage(lease: bool, body: bool) -> bool { lease && body }

fn can_redeem(redeemed: bool, authorized: bool, empty: bool, funded: bool) -> bool {
    !redeemed && authorized && empty && funded
}

fn body_matches_packet(body: &NativeRangeCompletedBody<'_>, range: &NativeRangeLease, identity: bool) -> bool {
    let packet = range.packet();
    let Some(to) = packet.offset().checked_add(u64::from(packet.length())) else { return false };
    matches_completed_body(
        body.matches_url(packet.url(), packet.offset(), to),
        usize::try_from(packet.length()).ok() == Some(body.len()),
        identity,
    )
}

/// 🪪️ Retains the exact positive lease, original actor identity and document-scoped sources together.
pub struct ShellNativeRangeAuthorization {
    owner: ShellSyncOwner,
    sources: Arc<ShellNativeRangeSources>,
    range: NativeRangeLease,
    identity: NativeCurrentByteIdentity,
    receipt: NativeRangeMembershipReceipt,
}

impl ShellNativeRangeAuthorization {
    /// 🪪️ Borrows the exact Shell owner captured by the first query.
    pub fn owner(&self) -> &ShellSyncOwner { &self.owner }
    /// 🧷️ Borrows the original positive lease without releasing its Source custody.
    pub fn range(&self) -> &NativeRangeLease { &self.range }
    /// 🪢️ Borrows the exact live lease exclusively for a one-time funded host Source binding.
    pub fn range_for_host_binding(&mut self, channel: &ShellSyncChannel) -> Option<&mut NativeRangeLease> {
        let packet = self.range.packet();
        if !self.sources.is_current(channel) || !self.receipt.matches(&self.range) || !packet.witness().is_live()
            || !self.range.fence().ready_for(packet.instance()) || packet.instance() != self.owner.instance_id
            || self.identity.revision != packet.revision() {
            return None;
        }
        Some(&mut self.range)
    }
    /// 📚️ Borrows only the source scope captured by the same live document.
    pub fn sources(&self) -> &ShellNativeRangeSources { &self.sources }
    /// 📚️ Shares the same captured scope without cloning individual folder handles.
    pub fn shared_sources(&self) -> Arc<ShellNativeRangeSources> { Arc::clone(&self.sources) }
    /// 🪪️ The identity accepted by the first membership query.
    pub fn identity(&self) -> NativeCurrentByteIdentity { self.identity }

    /// 🔁️ Stages a second membership query only for the exact borrowed completed-body proof.
    pub fn stage_revalidation(self, body: &NativeRangeCompletedBody<'_>, channel: &ShellSyncChannel) -> Result<ShellNativeRangeRevalidation, Self> {
        let packet = self.range.packet();
        if !self.sources.is_current(channel) || !self.receipt.matches(&self.range) || !packet.witness().is_live()
            || packet.instance() != self.owner.instance_id || self.identity.revision != packet.revision()
            || !body_matches_packet(body, &self.range, true) {
            return Err(self);
        }
        let Some(challenge) = NativeRangeBodyChallenge::capture(&self.range, body) else { return Err(self) };
        let body_identity = body.identity();
        let Self { owner, sources, range, identity, receipt: _ } = self;
        Ok(ShellNativeRangeRevalidation {
            inner: ShellNativeRangeMembership { owner, sources, expected: Some(identity), challenge: Some(challenge), phase: Some(MembershipPhase::Waiting(range)) },
            body_identity,
        })
    }
}

/// ✅️ Holds a successful second query apart from first-stage membership.
pub struct ShellNativeRangeRevalidated {
    authorization: ShellNativeRangeAuthorization,
    actor_identity: NativeCurrentByteIdentity,
    body_identity: NativeRangeBodyIdentity,
    redeemed: bool,
}

impl ShellNativeRangeRevalidated {
    /// 🧾 Borrows the actor-issued receipt of the second membership query.
    pub fn membership_receipt(&self) -> &NativeRangeMembershipReceipt { &self.authorization.receipt }

    /// 🔍️ Borrows the revalidated Shell candidate; host Source and mailbox permission remain external.
    pub fn authorize_body(&self, body: &NativeRangeCompletedBody<'_>, channel: &ShellSyncChannel) -> Option<&ShellNativeRangeAuthorization> {
        let authorization = &self.authorization;
        let range = &authorization.range;
        let packet = range.packet();
        can_form_publication_candidate(
            authorization.sources.is_current(channel) && authorization.receipt.matches(range) && authorization.receipt.matches_body(body),
            packet.witness().is_live(),
            range.actor_returned(),
            range.fence().ready_for(packet.instance()),
            packet.instance() == authorization.owner.instance_id,
            authorization.identity == self.actor_identity && authorization.identity.revision == packet.revision(),
            body_matches_packet(body, range, body.identity() == self.body_identity),
        ).then_some(authorization)
    }

    /// 🪢️ Checks the bound host effect against this lease and body; this is not a guest receipt or mailbox permit.
    pub fn authorize_host_body(
        &self,
        body: &NativeRangeCompletedBody<'_>,
        witness: &NativeRangeHostSourceWitness,
        channel: &ShellSyncChannel,
        effect: &semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Option<&ShellNativeRangeAuthorization> {
        let authorization = self.authorize_body(body, channel)?;
        matches_host_lineage(witness.matches(&authorization.range, effect), body.matches_source(effect)).then_some(authorization)
    }

    /// 📏️ Quotes the response slot move and the one-shot candidate marker.
    pub fn redeem_quote() -> Result<(RetirementDemand, u64), ValueError> {
        let (transfer, transfer_work) = NativeRangeRecipient::take_quote();
        let marker = std::mem::size_of::<bool>();
        let copy_bytes = transfer.copy_bytes.checked_add(marker).ok_or_else(|| ValueError::invariant("native range redemption quote overflow"))?;
        let work = transfer_work.checked_add(marker as u64).ok_or_else(|| ValueError::invariant("native range redemption work overflow"))?;
        Ok((RetirementDemand { copy_bytes, depth: transfer.depth.max(1), ..Default::default() }, work))
    }

    /// 📦️ Moves one matched body into a vacant resident slot without sending an actor event.
    pub fn redeem_into(
        &mut self,
        recipient: &mut NativeRangeRecipient,
        handback: &NativeRangeHandback,
        witness: &NativeRangeHostSourceWitness,
        channel: &ShellSyncChannel,
        output: &mut Option<Vec<u8>>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let body = recipient.completed_body(handback).ok_or_else(|| ValueError::invariant("native range redemption body is incomplete"))?;
        let identity = body.identity();
        let authorized = self.authorize_host_body(&body, witness, channel, effect).is_some();
        if !can_redeem(self.redeemed, authorized, output.is_none(), true) {
            return Err(ValueError::invariant("native range redemption authority or destination differs"));
        }
        drop(body);
        let (demand, work) = Self::redeem_quote()?;
        let funded = effect.grant().maximum_items >= 2 && effect.funds(demand, work)?;
        if !can_redeem(self.redeemed, authorized, output.is_none(), funded) { return Ok(Default::default()); }
        let marker = std::mem::size_of::<bool>();
        if !effect.performed(marker as u64)? { return Ok(Default::default()); }
        let transferred = recipient.take_into(handback, identity, output, effect)?;
        if transferred.copied_items == 0 { return Ok(transferred); }
        self.redeemed = true;
        let marker_progress = RetainedCloneProgress { copied_items: 1, copied_bytes: marker, ..Default::default() };
        let total = transferred.checked_add(marker_progress)?;
        if output.is_none() { return Err(ValueError::invariant("native range redemption destination disappeared").with_retained_progress(total)); }
        Ok(total)
    }

    /// 🔒️ Whether this candidate already moved its response to a resident slot.
    pub fn is_redeemed(&self) -> bool { self.redeemed }
}

/// 🔁️ Holds the original authorization while the detached second query revalidates it.
pub struct ShellNativeRangeRevalidation { inner: ShellNativeRangeMembership, body_identity: NativeRangeBodyIdentity }

impl ShellNativeRangeRevalidation {
    /// 🪪️ The original owner used for dispatch and checkout exclusion.
    pub fn owner(&self) -> &ShellSyncOwner { self.inner.owner() }

    /// 🔒️ Keeps a new checkout from overtaking the second membership query.
    pub fn querying_instance(&self, instance: u32) -> bool { self.inner.querying_instance(instance) }

    /// ⏭️ Starts or observes at most one second-query action.
    pub fn advance(&mut self, channel: &ShellSyncChannel, checkout_held: bool, program: ProgramBridgeEntry) -> NativeRangeMembershipProgress {
        self.inner.advance(channel, checkout_held, program)
    }

    /// ✅️ Returns the same lease only after the query and a fresh completed-body proof both match.
    pub fn into_revalidated(self, body: &NativeRangeCompletedBody<'_>, channel: &ShellSyncChannel) -> Result<ShellNativeRangeRevalidated, Self> {
        let Some(original) = self.inner.expected else { return Err(self) };
        let Some(MembershipPhase::Authorized(range, observed)) = &self.inner.phase else { return Err(self) };
        let packet = range.packet();
        if !can_form_publication_candidate(
            self.inner.sources.is_current(channel),
            packet.witness().is_live(),
            range.actor_returned(),
            range.fence().ready_for(packet.instance()),
            packet.instance() == self.inner.owner.instance_id,
            observed.matches(range) && observed.matches_body(body) && observed.identity() == original && observed.identity().revision == packet.revision(),
            body_matches_packet(body, range, body.identity() == self.body_identity),
        ) { return Err(self); }
        match self.inner.into_authorized(channel) {
            Ok(authorization) => Ok(ShellNativeRangeRevalidated { authorization, actor_identity: original, body_identity: self.body_identity, redeemed: false }),
            Err(inner) => Err(Self { inner, body_identity: self.body_identity }),
        }
    }
}

impl ShellNativeRangeMembership {
    /// 📥️ Stages a lease and physical source handles without submitting work or reading bytes.
    pub fn stage(range: NativeRangeLease, channel: &ShellSyncChannel) -> Option<Self> {
        let owner = channel.native_range_owner()?;
        let packet = range.packet();
        if !range.actor_returned() || packet.instance() != owner.instance_id || !packet.witness().is_live() { return None; }
        let sources = Arc::new(channel.capture_native_range_sources(&owner)?);
        Some(Self { owner, sources, expected: None, challenge: None, phase: Some(MembershipPhase::Waiting(range)) })
    }

    /// 🪪️ The captured owner used for dispatch and checkout exclusion.
    pub fn owner(&self) -> &ShellSyncOwner { &self.owner }

    /// 🔒️ Keeps a new checkout from overtaking an already submitted membership query.
    pub fn querying_instance(&self, instance: u32) -> bool {
        self.owner.instance_id == instance && matches!(self.phase, Some(MembershipPhase::Querying(_)))
    }

    /// ⏭️ Starts or observes at most one asynchronous action without borrowing Shell into the worker.
    pub fn advance(&mut self, channel: &ShellSyncChannel, checkout_held: bool, program: ProgramBridgeEntry) -> NativeRangeMembershipProgress {
        use NativeRangeMembershipProgress::{Advanced, Discard, Pending, Refused};
        let current = self.sources.is_current(channel) && program.plugin_id == self.owner.plugin_id;
        if !current { return Discard; }
        match self.phase.take() {
            Some(MembershipPhase::Waiting(range)) => {
                let packet = range.packet();
                if !packet.witness().is_live() { return Discard; }
                if !can_begin_membership(range.actor_returned(), range.fence().ready_for(packet.instance()), checkout_held, current) {
                    self.phase = Some(MembershipPhase::Waiting(range));
                    return Pending;
                }
                self.phase = Some(MembershipPhase::Querying(QueryTask::start(program, self.owner.clone(), range, self.expected, self.challenge)));
                Advanced
            }
            Some(MembershipPhase::Querying(task)) => match task.answer.try_recv() {
                Ok((range, result)) => {
                    if !range.packet().witness().is_live() { return Discard; }
                    match result {
                        Ok(Some(receipt)) if receipt.matches(&range) && matches_original_identity(self.expected, receipt.identity()) => self.phase = Some(MembershipPhase::Authorized(range, receipt)),
                        Ok(Some(_)) => return Refused("native-query.document-changed".into()),
                        Ok(None) => self.phase = Some(MembershipPhase::Waiting(range)),
                        Err(error) => return Refused(error),
                    }
                    Advanced
                }
                Err(mpsc::TryRecvError::Empty) => {
                    self.phase = Some(MembershipPhase::Querying(task));
                    Pending
                }
                Err(mpsc::TryRecvError::Disconnected) => Discard,
            },
            Some(MembershipPhase::Authorized(range, identity)) => {
                if !range.packet().witness().is_live() { return Discard; }
                self.phase = Some(MembershipPhase::Authorized(range, identity));
                Pending
            }
            None => Discard,
        }
    }

    /// 📦️ Moves the exact lease and scoped sources to the I/O owner after fresh authorization.
    pub fn into_authorized(self, channel: &ShellSyncChannel) -> Result<ShellNativeRangeAuthorization, Self> {
        if self.sources.is_current(channel) && matches!(&self.phase,
            Some(MembershipPhase::Authorized(range, identity))
                if range.actor_returned() && range.fence().ready_for(range.packet().instance())
                    && range.packet().witness().is_live() && range.packet().instance() == self.owner.instance_id
                    && identity.matches(range) && matches_original_identity(self.expected, identity.identity())
        ) {
            let Some(MembershipPhase::Authorized(range, receipt)) = self.phase else { unreachable!() };
            let identity = receipt.identity();
            return Ok(ShellNativeRangeAuthorization { owner: self.owner, sources: self.sources, range, identity, receipt });
        }
        Err(self)
    }
}

#[cfg(test)]
#[path = "🧪️native-range-membership.rs"]
mod tests;
