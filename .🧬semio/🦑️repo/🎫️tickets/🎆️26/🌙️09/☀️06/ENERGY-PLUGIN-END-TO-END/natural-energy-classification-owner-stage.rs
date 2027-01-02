//! 🧭️ Source-authenticated Energy JSON classification with a checked original receipt.
use crate::classification::{EnergyJsonClassifier, EnergyJsonFormat};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_job_native_decode::{OriginalNativeDecodeIssued, OriginalNativeDecodeOutcome, OriginalNativeDecodePolicy, OriginalNativeDecodeSource, OriginalReceivingRefusal};
use semio_framework_pack_json_output_receiving::OriginalJsonStagedSource;
use semio_framework_value::{DslValue, RetainedCloneProgress, RetainedCloneStep, ValueError};

/// 🧾️ Keeps the result and the exact receiving receipt together until paid retirement.
#[derive(semio_framework_value::RetireOwned)]
#[value(crate="::semio_framework_value",send_only)]
pub struct EnergyClassificationOutcome {
    inner: OriginalNativeDecodeOutcome<Option<EnergyJsonFormat>>,
}
impl EnergyClassificationOutcome {
    /// 🎫️ Lends the format only when its own original receipt accepted it.
    pub fn format(&self) -> Option<&EnergyJsonFormat> {
        if self.inner.receiving_refusal.is_some() { return None; }
        self.inner.value.as_ref().ok()?.as_ref()
    }
    /// 🚫️ Lends any refusal held by the original decoding Source.
    pub fn receiving_refusal(&self) -> Option<&OriginalReceivingRefusal> { self.inner.receiving_refusal.as_ref() }
    /// ⚠️ Lends any classification failure.
    pub fn error(&self) -> Option<&ValueError> { self.inner.value.as_ref().err() }
}

/// 🧳️ Owns one paid decoder source and its classifier cursor.
pub struct EnergyOriginalClassification {
    source: OriginalNativeDecodeSource,
    classifier: EnergyJsonClassifier,
}
impl EnergyOriginalClassification {
    /// 🌱️ Creates an empty declaration without acquiring an original Source.
    pub fn new(maximum_owned_bytes: usize) -> Self {
        Self { source: OriginalNativeDecodeSource::empty(OriginalNativeDecodePolicy { maximum_owned_bytes }), classifier: EnergyJsonClassifier::default() }
    }
    /// 📥️ Advances only through the issuing staged Source and returns its independent receipt.
    pub fn step(&mut self, staged: &OriginalJsonStagedSource<DslValue>, cx: &mut StepContext<'_>) -> Result<Option<EnergyClassificationOutcome>, OriginalTurnFailure> {
        let classifier = &mut self.classifier;
        let outcome = self.source.receive_effect_step(cx, |control, effect| {
            let grant = effect.grant();
            let issued = match staged.with_original(effect, |original, effect| {
                let output_bytes = std::mem::size_of::<Option<EnergyJsonFormat>>();
                let mut demand = EnergyJsonClassifier::demand();
                demand.copy_bytes = demand.copy_bytes.checked_add(output_bytes).ok_or_else(|| ValueError::invariant("Energy classification output extent overflow"))?;
                if grant.maximum_items < 2 || !effect.funds(demand, 2)? { return Ok((None, RetainedCloneProgress::default())); }
                if !effect.performed(1)? { return Err(ValueError::invariant("Energy classification output exceeded its work grant")); }
                let nested_grant = semio_framework_value::RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - output_bytes, ..grant };
                let mut nested = effect.nested_within(nested_grant, 1);
                match classifier.step(original, control, &mut nested).result? {
                    RetainedCloneStep::Progress(progress) => Ok((None, progress)),
                    RetainedCloneStep::Complete(progress) => {
                        let format = classifier.result().ok_or_else(|| ValueError::invariant("Energy classification completed without a format").with_retained_progress(progress))?;
                        let published = progress.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes: output_bytes, ..Default::default() }).map_err(|error| error.with_retained_progress(progress))?;
                        Ok((Some(format), published))
                    }
                }
            }) {
                Ok(Some(value)) => value,
                Ok(None) => Err(ValueError::invariant("Energy classification requires an admitted staged Source")),
                Err(error) => Err(error),
            };
            let (value, progress) = match issued {
                Ok((format, progress)) => (Ok(format), progress),
                Err(error) => { let progress = error.retained_progress(); (Err(error), progress) },
            };
            OriginalNativeDecodeIssued { value, grant, progress, work: u64::try_from(effect.performed_work()).unwrap_or(u64::MAX) }
        })?;
        Ok(outcome.map(|inner| EnergyClassificationOutcome { inner }))
    }
    /// ♻️ Returns the original decoder Source under the caller’s retirement turn.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<RetainedCloneStep, OriginalTurnFailure> { self.source.close_step(cx) }
    /// 🏁️ Reports that the original decoder Source has settled.
    pub fn terminal_is_empty(&self) -> bool { self.source.terminal_is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_is_hidden_when_its_own_receipt_refuses() {
        let mut outcome = EnergyClassificationOutcome { inner: OriginalNativeDecodeOutcome {
            value: Ok(Some(EnergyJsonFormat::Native)), progress: Default::default(), work: 0,
            reported_work: 0, observed_native_work: 0, receiving_refusal: Some(Default::default()),
        }};
        assert_eq!(outcome.format(), None);
        outcome.inner.receiving_refusal = None;
        assert_eq!(outcome.format(), Some(&EnergyJsonFormat::Native));
    }
}
