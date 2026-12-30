//! 📦️ Original queue and Pack custody while a selected BRep carrier is prepared.

use super::{carrier::{self, CadBrepCarrierRetirement}, download::CadBrepDownload, CadBrepPackWork};
use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, retirement::controlled::ControlledRetirement};
use semio_os_kernel::os_store::serialization::OriginalSnapshotPackOutput;
use semio_plugin::{app::ArtifactOutputChunks, ChildContentView, Fault};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use std::mem::size_of;

#[derive(Default, semio_framework_value::RetireOwned)]
struct Stage { queue: Option<ArtifactOutputChunks>, pack: Option<OriginalSnapshotPackOutput>, prefix: Option<Vec<u8>> }

/// 🧺️ Keeps original backing until its validated carrier is transferred or paid close finishes.
pub struct CadBrepStaging {
    source: OriginalSourceBinding,
    child: Option<(usize, usize)>,
    pack: CadBrepPackWork,
    stage: ControlledRetirement<Stage>,
    carrier: Option<CadBrepCarrierRetirement>,
    transferred: bool,
    closing: bool,
}

impl CadBrepStaging {
    /// 📥️ Creates the fixed owner under the original operation after its caller pays the frame birth.
    pub fn new(cx: &StepContext<'_>) -> Self {
        Self { source: OriginalSourceBinding::borrow(cx), child: None, pack: CadBrepPackWork::default(), stage: ControlledRetirement::retain(Stage::default()), carrier: None, transferred: false, closing: false }
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(Fault::from("cad.export.brep-staging-source").into()); }
        if self.closing { return Err(Fault::from("cad.export.brep-staging-closed").into()); }
        Ok(())
    }

    fn claim(&mut self, child_id: &str, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let identity = (child_id.as_ptr() as usize, child_id.len());
        if self.child.is_some_and(|held| held != identity) { return Err(Fault::from("cad.export.brep-child-changed").into()); }
        if self.child.is_none() {
            if !cx.charge_retained_item(size_of::<Option<(usize, usize)>>(), 0, 0)? { return Ok(false); }
            self.child = Some(identity);
            return Ok(false);
        }
        Ok(true)
    }

    /// 📥️ Receives the job's actual queue without taking it on a bounded refusal.
    pub fn receive(&mut self, queue: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        let stage = self.stage.original_mut().ok_or_else(|| ValueError::invariant("the BRep staging owner is retiring"))?;
        if stage.queue.is_some() { return if queue.is_none() { Ok(true) } else { Err(ValueError::invariant("the BRep output queue was replaced").into()) }; }
        if queue.is_none() { return Err(ValueError::invariant("the BRep output queue is absent").into()); }
        if !cx.charge_retained_item(2 * size_of::<Option<ArtifactOutputChunks>>(), 0, 0)? { return Ok(false); }
        stage.queue = queue.take();
        Ok(true)
    }

    /// 📏️ Quotes the next selected Pack, prefix or carrier transfer action.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.child.is_none() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<(usize, usize)>>(), depth: 1, ..Default::default() }); }
        let stage = self.stage.original().ok_or_else(|| ValueError::invariant("the BRep staging owner is retiring"))?;
        if self.carrier.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<CadBrepCarrierRetirement>>() + size_of::<Option<CadBrepDownload>>() + size_of::<bool>(), depth: 1, ..Default::default() }); }
        if stage.pack.is_none() { return self.pack.advance_demand(); }
        if stage.prefix.is_none() {
            let bytes = semio_s_artifact_stdio_semio_brep_schema::carrier::SOURCE_CARRIER_HEADER_BYTES.checked_add(self.child.expect("child checked").1).ok_or_else(|| ValueError::invariant("the BRep carrier prefix is too large"))?;
            return Ok(RetirementDemand { copy_bytes: bytes + size_of::<Option<Vec<u8>>>(), capacity_bytes: bytes, depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<Vec<u8>>>() + size_of::<Option<OriginalSnapshotPackOutput>>() + size_of::<Option<CadBrepCarrierRetirement>>(), depth: 1, ..Default::default() })
    }

    /// ⏭️ Advances one original Pack or prefix action and returns its validated download owner.
    pub fn advance(&mut self, snapshot: &CadSnapshot, children: &ChildContentView, child_id: &str, output: &mut Option<CadBrepDownload>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if self.transferred || output.is_some() { return Err(ValueError::invariant("the BRep carrier was already transferred").into()); }
        if !self.claim(child_id, cx)? { return Ok(false); }
        if self.carrier.is_some() {
            let demand = self.demand()?;
            if !cx.retained_work_can_enter(demand) || !cx.charge_retained_item(demand.copy_bytes, 0, 0)? { return Ok(false); }
            let carrier = self.carrier.take().expect("carrier checked");
            match CadBrepDownload::new(carrier, cx) {
                Ok(download) => { *output = Some(download); self.transferred = true; return Ok(true); }
                Err((fault, carrier)) => {
                    self.carrier = Some(carrier);
                    let mut failure = OriginalTurnFailure::from(fault);
                    failure.effects = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                    return Err(failure);
                }
            }
        }
        let stage = self.stage.original_mut().ok_or_else(|| ValueError::invariant("the BRep staging owner is retiring"))?;
        if stage.queue.is_none() { return Err(ValueError::invariant("the BRep output queue is absent").into()); }
        if stage.pack.is_none() {
            self.pack.advance(snapshot, children, child_id, semio_s_artifact_stdio_semio_brep_schema::carrier::MAX_SOURCE_PACK_BYTES, cx, &mut stage.pack)?;
            return Ok(false);
        }
        if stage.prefix.is_none() {
            let bytes = semio_s_artifact_stdio_semio_brep_schema::carrier::SOURCE_CARRIER_HEADER_BYTES.checked_add(child_id.len()).ok_or_else(|| ValueError::invariant("the BRep carrier prefix is too large"))?;
            let demand = RetirementDemand { copy_bytes: bytes + size_of::<Option<Vec<u8>>>(), capacity_bytes: bytes, depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(false); }
            let prefix = carrier::prefix(child_id, stage.pack.as_ref().expect("Pack checked")).map_err(|_| Fault::from("cad.export.brep-carrier-invalid"))?;
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: prefix.len() + size_of::<Option<Vec<u8>>>(), retained_capacity_bytes: prefix.capacity(), ..Default::default() };
            stage.prefix = Some(prefix);
            if let Err(error) = cx.consume_retained(progress) { let mut failure = OriginalTurnFailure::from(error); failure.effects = progress; return Err(failure); }
            return Ok(false);
        }
        let demand = RetirementDemand { copy_bytes: size_of::<Option<Vec<u8>>>() + size_of::<Option<OriginalSnapshotPackOutput>>() + size_of::<Option<CadBrepCarrierRetirement>>(), depth: 1, ..Default::default() };
        if !cx.retained_work_can_enter(demand) || !cx.charge_retained_item(demand.copy_bytes, 0, 0)? { return Ok(false); }
        let prefix = stage.prefix.take().expect("prefix checked");
        let pack = stage.pack.take().expect("Pack checked");
        match CadBrepCarrierRetirement::new(child_id, prefix, pack, cx) {
            Ok(carrier) => { self.carrier = Some(carrier); Ok(false) }
            Err((_, prefix, pack)) => {
                stage.prefix = Some(prefix); stage.pack = Some(pack);
                let mut failure = OriginalTurnFailure::from(Fault::from("cad.export.brep-carrier-invalid"));
                failure.effects = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                Err(failure)
            }
        }
    }

    /// 📤️ Reports whether the original output queue still awaits donation.
    pub fn queue_pending(&self) -> bool { self.stage.original().is_some_and(|stage| stage.queue.is_some()) }

    /// 📤️ Donates the original queue only to the same Source-bound carrier.
    pub fn deliver_queue(&mut self, download: &mut CadBrepDownload, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.transferred { return Err(ValueError::invariant("the BRep carrier has not transferred").into()); }
        let stage = self.stage.original_mut().ok_or_else(|| ValueError::invariant("the BRep staging owner is retiring"))?;
        download.receive(&mut stage.queue, cx)
    }

    /// 🛑 Begins bounded retirement of any unfinished queue, Pack or carrier.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 📏️ Quotes the next still-owned retirement action.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.pack.terminal_is_empty() { return self.pack.close_demand(); }
        if let Some(carrier) = self.carrier.as_ref() {
            if !carrier.terminal_is_empty() { return carrier.close_demand(body); }
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<CadBrepCarrierRetirement>>(), depth: 1, ..Default::default() });
        }
        if self.stage.terminal_is_empty() { Ok(RetirementDemand::default()) } else { self.stage.selected_demand(body) }
    }

    /// ♻️ Returns one original owner without declaring completion while another remains.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(Fault::from("cad.export.brep-staging-source").into()); }
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        let step = if !self.pack.terminal_is_empty() { self.pack.close(cx)? } else if let Some(carrier) = self.carrier.as_mut() {
            if !carrier.terminal_is_empty() { carrier.close(cx.retained_grant().maximum_copy_bytes, cx)? } else {
                if !cx.charge_retirement_retained_item(size_of::<Option<CadBrepCarrierRetirement>>(), 0, 0)? { return Ok(InteractiveJobCloseStep::Blocked); }
                self.carrier = None;
                InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<CadBrepCarrierRetirement>>(), ..Default::default() } }
            }
        } else if !self.stage.terminal_is_empty() {
            let demand = self.stage.selected_demand(cx.retained_grant().maximum_copy_bytes)?;
            close_original_effect_step(cx, demand, |effect| self.stage.step(effect.grant().maximum_copy_bytes, effect))?
        } else { InteractiveJobCloseStep::Complete { progress: Default::default() } };
        Ok(match step { InteractiveJobCloseStep::Complete { progress } if !self.terminal_is_empty() => InteractiveJobCloseStep::Pending { progress }, other => other })
    }

    /// 📭️ Reports that no staged original backing remains.
    pub fn terminal_is_empty(&self) -> bool { self.pack.terminal_is_empty() && self.carrier.is_none() && self.stage.terminal_is_empty() }
}
