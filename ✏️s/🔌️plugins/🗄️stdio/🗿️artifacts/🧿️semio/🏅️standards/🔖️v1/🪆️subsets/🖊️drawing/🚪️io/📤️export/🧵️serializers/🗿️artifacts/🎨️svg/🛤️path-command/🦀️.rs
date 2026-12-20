//! 🧮️ One admitted drawing path command held for a paged XML attribute.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::PathSegment;

const CAPACITY: usize = 6 * 352 + 8;
const FORMAT_WORK: u64 = 7;

pub struct SvgPathCommandText {
    bytes: [u8; CAPACITY],
    length: usize,
}

impl Default for SvgPathCommandText {
    fn default() -> Self {
        Self { bytes: [0; CAPACITY], length: 0 }
    }
}

impl SvgPathCommandText {
    /// 📏️ Bounds the six SVG binary64 numbers, command byte and separators before formatting.
    pub fn format_demand(&self) -> (RetirementDemand, u64) {
        (RetirementDemand { copy_bytes: CAPACITY + size_of::<usize>(), depth: 1, ..Default::default() }, FORMAT_WORK)
    }

    /// 🎟️ Formats one command into its admitted resident bytes.
    pub fn format_step(&mut self, segment: &PathSegment, separated: bool, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let before = effect.performed_work();
        let result = (|| {
            if self.length != 0 { return Err(ValueError::invariant("SVG path command still has a reader")); }
            let (demand, work) = self.format_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            if !effect.performed(work)? {
                return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "SVG command format Work was refused"));
            }
            let mut sink = CommandSink { bytes: &mut self.bytes, length: 0 };
            let wrote = if separated { std::fmt::Write::write_char(&mut sink, ' ') } else { Ok(()) };
            if wrote.and_then(|_| super::write_draw_path_segment(&mut sink, segment)).is_err() {
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: sink.length, ..Default::default() };
                return Err(ValueError::invariant("SVG command exceeded its resident bytes").with_retained_progress(progress));
            }
            self.length = sink.length;
            Ok(RetainedCloneStep::Complete(self.progress()))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📖️ Borrows the command until the paged append owner releases this source. Only UTF-8 strings from the private format sink can populate its bytes.
    pub fn source(&self) -> Option<&str> {
        (self.length != 0).then(|| unsafe { std::str::from_utf8_unchecked(&self.bytes[..self.length]) })
    }

    /// 🔁️ Makes the resident command buffer available after its current reader closes.
    pub fn clear_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let before = effect.performed_work();
        let result = (|| {
            if self.length == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let demand = RetirementDemand { copy_bytes: size_of::<usize>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            if !effect.performed(1)? {
                return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "SVG command clear Work was refused"));
            }
            self.length = 0;
            Ok(RetainedCloneStep::Complete(self.progress()))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn progress(&self) -> RetainedCloneProgress {
        RetainedCloneProgress { copied_items: 1, copied_bytes: self.length + size_of::<usize>(), ..Default::default() }
    }
}

struct CommandSink<'a> { bytes: &'a mut [u8], length: usize }

impl std::fmt::Write for CommandSink<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.length.checked_add(text.len()).ok_or(std::fmt::Error)?;
        self.bytes.get_mut(self.length..end).ok_or(std::fmt::Error)?.copy_from_slice(text.as_bytes());
        self.length = end;
        Ok(())
    }
}
