//! 🛬️ Receives the bounded Block carrier through Semio's original Pack decoder.

use super::{INLINE_SOURCE_MAX_DECODED_BYTES, OriginalBrepReceiving, PreparedSourceCarrier, SemioBrepSnapshot};
use semio_framework_job::{InteractiveJobCloseStep, OriginalConstructionAdmission, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError};

/// 🧵️ Holds the decoder and its construction receipt for one prepared carrier.
#[derive(Default)]
pub struct InlineBrepReceiving {
    admission: OriginalConstructionAdmission,
    receiver: Option<OriginalBrepReceiving>,
    admitted: bool,
}

impl InlineBrepReceiving {
    /// ⏭️ Advances the same immutable Pack under the mounted turn's original Source.
    pub fn step(&mut self, carrier: &PreparedSourceCarrier, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.admitted {
            cx.set_stage("brep-decode-admission");
            let limits = crate::pack::PackLimits {
                max_file_len: INLINE_SOURCE_MAX_DECODED_BYTES as u64,
                max_segment_len: INLINE_SOURCE_MAX_DECODED_BYTES as u64,
                max_symbols: 4096,
                max_items: 4096,
                ..Default::default()
            };
            self.admitted = OriginalBrepReceiving::admit(carrier.pack(), limits, &mut self.admission, &mut self.receiver, cx)?;
            return Ok(false);
        }
        if !self.admission.terminal_is_empty() {
            self.admission.close_step(cx)?;
            return Ok(false);
        }
        let receiver = self.receiver.as_mut().expect("BRep receiver settled before decode");
        cx.set_stage("brep-decode");
        receiver.advance(carrier.pack(), cx)?;
        Ok(receiver.is_ready())
    }

    /// 📤️ Transfers the typed snapshot while the original carrier stays resident with its caller.
    pub fn take(&mut self, carrier: &PreparedSourceCarrier, output: &mut Option<SemioBrepSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.admission.terminal_is_empty() { return Ok(false); }
        match self.receiver.as_mut() {
            Some(receiver) => {
                receiver.validate_pack(carrier.pack())?;
                receiver.take(output, cx)
            }
            None => Ok(false),
        }
    }

    /// 📏️ Quotes the next close action before opening the original retirement turn.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.admission.terminal_is_empty() { return Ok(self.admission.close_demand()); }
        match self.receiver.as_ref() {
            Some(receiver) => receiver.close_demand(body),
            None => Ok(Default::default()),
        }
    }

    /// ♻️ Returns decoder state before the caller can retire the original Pack.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.admission.terminal_is_empty() {
            self.admission.close_step(cx)?;
            return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() });
        }
        match self.receiver.as_mut() {
            Some(receiver) if !receiver.terminal_is_empty() => receiver.close_step(cx),
            _ => Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }),
        }
    }

    /// ✅️ Whether the original input can now be released.
    pub fn terminal_is_empty(&self) -> bool {
        self.admission.terminal_is_empty()
            && self.receiver.as_ref().is_none_or(OriginalBrepReceiving::terminal_is_empty)
    }
}
