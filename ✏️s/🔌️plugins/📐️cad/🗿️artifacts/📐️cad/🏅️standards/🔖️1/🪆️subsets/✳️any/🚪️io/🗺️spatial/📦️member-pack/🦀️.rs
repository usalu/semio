//! 📦️ Funded canonical Pack preparation for one retained spatial member.
use semio_framework_job::{close_original_retained_step, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, ValueError, ValueRefusalKind};
use semio_os_kernel::os_store::serialization::{ArtifactStoreSnapshot, OriginalSnapshotPackExport, OriginalSnapshotPackOutput};

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }

/// 🧳️ Binds one exact captured member until its Pack and exporter have transferred or closed.
pub struct SpatialMemberPackPreparation {
    pointer: usize,
    epoch: u64,
    maximum_bytes: usize,
    exporter: Option<Box<OriginalSnapshotPackExport>>,
}

impl SpatialMemberPackPreparation {
    /// 🪫️ Reports whether the exporter box has returned.
    pub fn terminal_is_empty(&self) -> bool { self.exporter.is_none() }
    /// 🌱️ Binds the exact typed member, generation and maximum output extent without allocation.
    pub fn new<T: ArtifactStoreSnapshot>(snapshot: &T, epoch: u64, maximum_bytes: usize) -> Self { Self { pointer: std::ptr::from_ref(snapshot) as usize, epoch, maximum_bytes, exporter: None } }

    /// ⏯️ Admits, advances or transfers the unique canonical Pack under the original decoder.
    pub fn advance<T: ArtifactStoreSnapshot>(&mut self, snapshot: &T, output: &mut Option<OriginalSnapshotPackOutput>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if std::ptr::from_ref(snapshot) as usize != self.pointer || cx.generation().0 != self.epoch || output.is_some() { return Err(invalid("spatial member Pack changed its source, generation or destination").into()); }
        let view = snapshot.native_pack_source().ok_or_else(|| invalid("spatial member has no native Pack source"))?;
        if self.exporter.is_none() {
            OriginalSnapshotPackExport::admit(view, self.epoch, self.maximum_bytes, cx, &mut self.exporter)?;
            return Ok(false);
        }
        let exporter = self.exporter.as_mut().expect("admitted spatial member Pack exporter");
        if exporter.terminal_is_empty() { return Err(invalid("spatial member Pack was already transferred or closed").into()); }
        if exporter.ready() { exporter.take(cx, output) } else { exporter.advance(view, self.epoch, cx)?; Ok(false) }
    }

    /// 📏️ Quotes the selected exporter or its terminal box return.
    pub fn close_demands(&self, _body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        match self.exporter.as_ref() {
            Some(exporter) if !exporter.terminal_is_empty() => exporter.close_demands(),
            Some(_) => Ok(OriginalSnapshotPackExport::boxed_release_demands()),
            None => Ok(Default::default()),
        }
    }

    /// ♻️ Closes partial Pack output and releases the exporter under original retirement turns.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(exporter) = self.exporter.as_mut() else { return Ok(true); };
        if !exporter.terminal_is_empty() { exporter.close(cx)?; return Ok(false); }
        let demand = OriginalSnapshotPackExport::boxed_release_demands();
        close_original_retained_step(cx, demand, |_| {
            self.exporter = None;
            RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(self.exporter.is_none())
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
