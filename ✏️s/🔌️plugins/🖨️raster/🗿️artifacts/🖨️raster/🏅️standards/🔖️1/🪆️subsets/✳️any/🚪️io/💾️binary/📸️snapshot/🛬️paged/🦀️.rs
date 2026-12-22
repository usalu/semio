//! 🛬️ Original paged Raster record receiving and its funded domain transform.

use crate::io::text::snapshot::record::{RasterNativeDocument, paged_transform::RasterPagedSnapshotTransform};
use crate::snapshot::RasterSnapshot;
use semio_framework_dsl_record::receiving::owned::{self as owned, OwnedSlot};
use semio_framework_value::{NativeDecodeControl, OriginalReceivingPrimary, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use store::os_store::{serialization::{PagedSnapshotAction, PagedSnapshotReceiver}, ValidatedSnapshotRecordReceiving};
use store::RetainedWireByteSource;

pub(crate) struct RasterPagedSnapshotReceiver {
    record: ValidatedSnapshotRecordReceiving<RasterNativeDocument>,
    document: OwnedSlot<RasterNativeDocument>,
    record_taken: bool,
    transform: Option<RasterPagedSnapshotTransform>,
}

fn record_complete(_: &RasterNativeDocument, _: usize) -> Result<bool, ValueError> { Ok(true) }

fn close_progress(poll: OriginalRetirementPoll<RetainedCloneProgress>) -> OriginalRetirementPoll {
    match poll {
        RetainedWorkPoll::Pending { work } => RetainedWorkPoll::Pending { work },
        RetainedWorkPoll::Complete(turn) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(semio_framework_value::RetainedCloneStep::Progress), work: turn.work }),
    }
}


impl RasterPagedSnapshotReceiver {
    pub(crate) fn birth_demand() -> RetirementDemand {
        let mut demand = ValidatedSnapshotRecordReceiving::<RasterNativeDocument>::box_birth_demand();
        demand.copy_bytes += 2 * (std::mem::size_of::<Self>() - std::mem::size_of::<ValidatedSnapshotRecordReceiving<RasterNativeDocument>>());
        demand.capacity_bytes = std::mem::size_of::<Self>();
        demand
    }

    pub(crate) fn admit(source: &dyn RetainedWireByteSource, limits: store::PackLimits, native: &NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Box<dyn PagedSnapshotReceiver<RasterSnapshot>>, RetainedCloneProgress)>, ValueError> {
        let result = (|| {
            let demand = Self::birth_demand();
            let grant = effect.grant();
            if !owned::admits(effect, demand) { return Ok(None); }
            if effect.actual().is_some() { return Err(ValueError::invariant("Raster receiver allocation marker is occupied")); }
            owned::perform(effect)?;
            let placement = 2 * std::mem::size_of::<Self>() + 2 * std::mem::size_of::<Option<Box<Self>>>();
            let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - placement, maximum_capacity_bytes: grant.maximum_capacity_bytes - demand.capacity_bytes, ..grant };
            let Some((record, progress)) = ValidatedSnapshotRecordReceiving::<RasterNativeDocument>::admit(source, <RasterSnapshot as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, child, record_complete)? else { return Ok(None) };
            *effect.actual() = Some(0);
            let owner: Box<dyn PagedSnapshotReceiver<RasterSnapshot>> = Box::new(Self { record, document: OwnedSlot::default(), record_taken: false, transform: None });
            *effect.actual() = Some(demand.capacity_bytes);
            Ok(Some((owner, RetainedCloneProgress { copied_items: 1, copied_bytes: placement + progress.copied_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
    }
}

impl PagedSnapshotReceiver<RasterSnapshot> for RasterPagedSnapshotReceiver {
    fn demands(&self, source: &dyn RetainedWireByteSource, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.record_taken {
            let demand = self.record.demands(source, body)?;
            return if self.record.is_ready() { let mut take = self.record.take_demand()?; take.copy_bytes = take.copy_bytes.checked_add(std::mem::size_of::<bool>()).ok_or_else(|| ValueError::invariant("Raster receiver handoff demand overflow"))?; Ok(take) } else { Ok(demand) };
        }
        self.record.demands(source, body)?;
        match self.transform.as_ref() { Some(transform) => transform.demands(body), None => Ok(RasterPagedSnapshotTransform::birth_demand()) }
    }
    fn select_advance(&self, source: &dyn RetainedWireByteSource, body: usize, work: u64) -> Result<PagedSnapshotAction, ValueError> {
        if !self.record_taken {
            if !self.record.is_ready() { return <ValidatedSnapshotRecordReceiving<RasterNativeDocument> as PagedSnapshotReceiver<RasterNativeDocument>>::select_advance(&self.record, source, body, work); }
            self.record.demands(source, body)?;
            return Ok(PagedSnapshotAction::Local { work: 1 });
        }
        self.record.demands(source, body)?;
        match self.transform.as_ref() { Some(transform) => transform.select_advance(body, work), None => Ok(PagedSnapshotAction::Local { work: 1 }) }
    }
    fn step_local(&mut self, source: &dyn RetainedWireByteSource, native: &mut NativeDecodeControl<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<RetainedCloneProgress, OriginalReceivingPrimary> {
        if !self.record_taken {
            if !self.record.is_ready() { return self.record.step_poll(source, native, body, effect); }
            if let Err(error) = self.record.demands(source, body) { return owned::done(effect, Err(error.into())); }
            let demand = match self.demands(source, body) { Ok(demand) => demand, Err(error) => return owned::done(effect, Err(error.into())) };
            if !owned::admits(effect, demand) { return owned::idle(effect); }
            let grant = effect.grant();
            let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - std::mem::size_of::<bool>(), ..grant };
            let result = owned::perform(effect).and_then(|()| self.record.take_into(&mut self.document.value, child)).map(|mut progress| { if self.document.value.is_some() { self.record_taken = true; progress.copied_bytes += std::mem::size_of::<bool>(); } progress }).map_err(Into::into);
            return owned::done(effect, result);
        }
        match self.record.step_poll(source, native, body, effect) {
            RetainedWorkPoll::Complete(turn) if turn.result.is_ok() && turn.work == 0 => {},
            other => return other,
        }
        if let Some(transform) = self.transform.as_mut() { return transform.step(effect); }
        let result = RasterPagedSnapshotTransform::admit(&mut self.document.value, effect).map(|admitted| match admitted { Some((transform, progress)) => { self.transform = Some(transform); progress }, None => RetainedCloneProgress::default() }).map_err(Into::into);
        owned::done(effect, result)
    }
    fn step_nested(&mut self, source: &dyn RetainedWireByteSource, native: &mut NativeDecodeControl<'_>, body: usize, work: u64, grant: RetainedCloneGrant) -> RetainedWorkPoll<RetainedCloneProgress, OriginalReceivingPrimary> { self.record.step_nested(source, native, body, work, grant) }
    fn recovery_pending(&self) -> bool { self.record.recovery_pending() }
    fn recover_pending(&mut self, control: &mut semio_framework_value::native_decoding::NativeRetirementDecodeControl<'_, '_>) -> RetainedWorkPoll<RetainedCloneProgress, OriginalReceivingPrimary> { self.record.recover_pending(control) }
    fn is_ready(&self) -> bool { self.transform.as_ref().is_some_and(|transform| transform.is_ready()) }
    fn take_demand(&self) -> Result<RetirementDemand, ValueError> { self.transform.as_ref().ok_or_else(|| ValueError::invariant("Raster transform is absent"))?.take_demand() }
    fn take_into(&mut self, output: &mut Option<RasterSnapshot>, grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, ValueError> { self.transform.as_mut().ok_or_else(|| ValueError::invariant("Raster transform is absent"))?.take_into(output, grant) }
    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.record.terminal_is_empty() { return self.record.close_demands(body); }
        if !self.document.terminal_is_empty() { return self.document.close_demands(body); }
        match self.transform.as_ref() { Some(transform) if !transform.terminal_is_empty() => transform.close_demands(body), Some(_) => Ok(owned::payload::<Option<RasterPagedSnapshotTransform>>()), None => Ok(Default::default()) }
    }
    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.record.terminal_is_empty() { return self.record.close_poll(effect.grant().maximum_copy_bytes, effect); }
        if !self.document.terminal_is_empty() { return close_progress(self.document.close_step(effect)); }
        if let Some(transform) = self.transform.as_mut() {
            if !transform.terminal_is_empty() { return transform.close_step(effect); }
            let demand = owned::payload::<Option<RasterPagedSnapshotTransform>>();
            if !owned::admits(effect, demand) { return close_progress(owned::idle(effect)); }
            let result = owned::perform(effect).map(|()| { self.transform.take(); owned::receipt(demand) }).map_err(Into::into);
            return close_progress(owned::done(effect, result));
        }
        close_progress(owned::idle(effect))
    }
    fn terminal_is_empty(&self) -> bool { self.record.terminal_is_empty() && self.document.terminal_is_empty() && self.transform.is_none() }
}


#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_test_original_snapshot_owners::{original_grant, with_decoding};
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
    use store::os_store::serialization::PagedSnapshotAction;

    /// 🖼️ The actual paged receiver keeps an authored image and closes valid, refused and cancelled owners.
    #[test]
    fn raster_paged_snapshot_preserves_image_and_retires_each_frontier() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/🔑️content-hash/🧪️tests/🔣️.json")).unwrap();
        let image: crate::SemioImageSnapshot = semio_framework_pack_json::from_json_str(
            &fixture["image"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject,
        ).unwrap();
        let mut snapshot = crate::io::text::snapshot::snapshot_wire_codec::empty_raster_document();
        snapshot.assets.insert("asset-1".into(), crate::mint_raster_image_child("asset-1", &image)).unwrap();
        let bytes = super::super::encode(&snapshot);
        for case in 0..3 {
            let mut input = bytes.clone();
            if case == 1 { input[0] ^= 1; }
            let source = semio_framework_value::paged::PagedBytes::<{isize::MAX as usize}>::try_from_slice(&input).unwrap();
            with_decoding(|owner| {
                const BODY: usize = 4096;
                const WORK: u64 = 1 << 20;
                let grant = original_grant();
                let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
                let denied = owner.native().with_effect(denied, 1, |native, effect| RasterPagedSnapshotReceiver::admit(&source, store::PackLimits::default(), native, effect)).unwrap().unwrap();
                assert!(denied.result.unwrap().is_none());
                let turn = owner.native().with_effect(grant, 1, |native, effect| RasterPagedSnapshotReceiver::admit(&source, store::PackLimits::default(), native, effect)).unwrap().unwrap();
                let (mut receiver, progress) = turn.result.unwrap().unwrap();
                owner.record_progress(progress).unwrap();
                let mut refused = false;
                for index in 0..1_000_000 {
                    if receiver.is_ready() || (case == 2 && index == 40) { break; }
                    let action = receiver.select_advance(&source, BODY, WORK).unwrap();
                    let poll = match action {
                        PagedSnapshotAction::Local { work } => owner.native().with_effect(grant, work, |native, effect| receiver.step_local(&source, native, BODY, effect)).unwrap().unwrap(),
                        PagedSnapshotAction::Nested { work, .. } => receiver.step_nested(&source, owner.native(), BODY, work, grant),
                    };
                    if let RetainedWorkPoll::Complete(turn) = poll {
                        match turn.result {
                            Ok(progress) => owner.record_progress(progress).unwrap(),
                            Err(_) => { refused = true; break; }
                        }
                    }
                }
                assert_eq!(refused, case == 1);
                assert_eq!(receiver.is_ready(), case == 0);
                if case == 0 {
                    let mut output = None;
                    owner.record_progress(receiver.take_into(&mut output, grant).unwrap()).unwrap();
                    let decoded = output.expect("the Raster snapshot is transferred");
                    assert_eq!(crate::raster_image(&decoded.assets, "asset-1").as_ref(), Some(&image));
                    assert_eq!(decoded, snapshot);
                    crate::snapshot::retire_raster_snapshot(decoded);
                }
                for _ in 0..1_000_000 {
                    if receiver.terminal_is_empty() { break; }
                    let poll = owner.native().with_effect(grant, WORK, |_, effect| receiver.close_step(effect)).unwrap().unwrap();
                    if let RetainedWorkPoll::Complete(turn) = poll { owner.record_progress(turn.result.unwrap().progress()).unwrap(); }
                }
                assert!(receiver.terminal_is_empty());
                let released_bytes = std::mem::size_of_val(receiver.as_ref());
                let progress = owner.native().with_effect(grant, 1, |_, effect| {
                    assert!(effect.performed(1).unwrap());
                    drop(receiver);
                    RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() }
                }).unwrap().unwrap();
                owner.record_progress(progress).unwrap();
            });
        }
        crate::snapshot::retire_raster_snapshot(snapshot);
    }
}

