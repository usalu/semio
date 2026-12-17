//! 📏️ The document load measured in turns, never in wall time: the deterministic driver of the native load harness. See [`super`].

use super::*;

/// 📏️ What one stepped document load did, in units that do not depend on the clock.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DocumentLoadReport {
    pub finished: bool,
    pub turns: u64,
    pub steps: u64,
    pub total: u64,
    pub drive_steps: u64,
    pub fuel: u64,
    pub completed_by_turn: Vec<u64>,
}

#[cfg(not(target_arch = "wasm32"))]
impl PluginArtifactChannel {
    /// 📏️ Loads `pack`/`spr` into `instance` through the same stepped archive load [`Self::load_session_document`] drives, stopped by `turn_limit` polled turns instead of a wall budget; an unfinished load discards its instance and reports how far it got.
    pub fn load_document_measured(&mut self, instance: u32, pack: &[u8], spr: &[u8], turn_limit: u64) -> Result<DocumentLoadReport, Fault> {
        self.ensure_instance_scoped(instance, &ActivationScope::detached())?;
        let mut load = store::DocumentArchiveLoadHost::new(store::DocumentArchivePack { parent_pack: pack.to_vec(), parent_spr: spr.to_vec(), members: Vec::new() });
        let drive_before = super::native_poll::drive_steps_taken();
        let fuel_before = self.instances.get(&instance).and_then(|poll| poll.execution_fuel_spent()).unwrap_or_default();
        let mut report = DocumentLoadReport::default();
        loop {
            report.drive_steps = super::native_poll::drive_steps_taken() - drive_before;
            let (seq, command) = match load.step(|| self.take_seq()) {
                store::DocumentArchiveLoadStep::Send { seq, command } => (seq, command),
                store::DocumentArchiveLoadStep::Finished(store::DocumentArchiveLoadOutcome::Ready) => {
                    report.finished = true;
                    return Ok(report);
                }
                store::DocumentArchiveLoadStep::Finished(store::DocumentArchiveLoadOutcome::Cancelled) => {
                    return Err(Fault { code: ACTIVATION_CANCELLED_FAULT_CODE.to_string(), message: "the guest cancelled the document load".to_string() });
                }
                store::DocumentArchiveLoadStep::Finished(store::DocumentArchiveLoadOutcome::Fault(fault)) => return Err(decode_guest_fault(&fault)),
            };
            if report.turns >= turn_limit {
                self.discard_instance(instance);
                return Ok(report);
            }
            let frame = self.exchange_sequenced(instance, &command, seq)?;
            match load.answer(seq, &frame) {
                Ok(Some(status)) => {
                    report.turns += 1;
                    report.steps = status.completed;
                    report.total = status.total;
                    report.completed_by_turn.push(status.completed);
                    report.fuel = self.instances.get(&instance).and_then(|poll| poll.execution_fuel_spent()).map(|fuel| fuel.saturating_sub(fuel_before)).unwrap_or(report.fuel);
                }
                Ok(None) => {}
                Err(store::DocumentArchiveLoadRefusal::Refused(fault)) => return Err(decode_guest_fault(&fault)),
                Err(store::DocumentArchiveLoadRefusal::Unanswered) => return Err(Self::not_wired("document archive load", format!("the guest answered seq {seq} with {}", app_frame_tag(&frame)))),
            }
        }
    }
}
