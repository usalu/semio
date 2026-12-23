//! 📷️ Encodes one owned selected image while retaining unfinished PNG owners for paid closure.
use semio_framework_pixels::{RasterImage, png_encoding::PngEncodeWork};
use semio_framework_value::{
    OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress,
    RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
    retained_clone::{RetainedCloneClose, retained_clone_grant_admits},
};
use std::mem::{ManuallyDrop, size_of};

pub struct ClipboardPngWork {
    encoder: ManuallyDrop<Option<PngEncodeWork<RasterImage>>>,
    output: ManuallyDrop<Option<Vec<u8>>>,
    retirement: RetainedCloneClose,
    closing: bool,
}

impl ClipboardPngWork {
    pub fn new(image: RasterImage, maximum_bytes: usize) -> Result<Self, (ValueError, RasterImage)> {
        let encoder = PngEncodeWork::new(image, maximum_bytes)?;
        Ok(Self {
            encoder: ManuallyDrop::new(Some(encoder)),
            output: ManuallyDrop::new(None),
            retirement: RetainedCloneClose::default(),
            closing: false,
        })
    }

    pub fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.closing { return Err(ValueError::invariant("clipboard PNG encoder is closing")); }
        let encoder = self.encoder.as_ref().ok_or_else(|| ValueError::invariant("clipboard PNG encoder is absent"))?;
        if self.output.is_some() { return Ok(RetirementDemand::default()); }
        if encoder.output_ready() {
            return Ok(RetirementDemand { copy_bytes: size_of::<Vec<u8>>(), depth: 1, ..Default::default() });
        }
        encoder.demands(body)
    }

    pub fn advance(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        let work = usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
        let body = body.min(work);
        if body == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let demand = self.demands(body)?;
        if !retained_clone_grant_admits(grant, demand) {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        if self.output.is_some() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let encoder = self.encoder.as_mut().expect("clipboard PNG encoder was checked");
        if encoder.output_ready() {
            if effect.remaining_work_units()? == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let turn = encoder.take_output(grant);
            if !effect.performed(u64::try_from(turn.work).map_err(|_| ValueError::invariant("clipboard PNG transfer work overflow"))?)? {
                return Err(ValueError::invariant("clipboard PNG transfer exceeded its work grant"));
            }
            if let Some((bytes, progress)) = turn.result? {
                *self.output = Some(bytes);
                return Ok(RetainedCloneStep::Complete(progress));
            }
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        if effect.remaining_work_units()? < demand.copy_bytes.max(1) as u64 {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        let turn = encoder.advance(body, grant);
        if !effect.performed(u64::try_from(turn.work).map_err(|_| ValueError::invariant("clipboard PNG work overflow"))?)? {
            return Err(ValueError::invariant("clipboard PNG encoder exceeded its work grant"));
        }
        turn.result.map(|step| RetainedCloneStep::Progress(step.progress()))
    }

    pub fn take_output(&mut self, grant: RetainedCloneGrant) -> Option<(Vec<u8>, RetainedCloneProgress)> {
        let bytes = size_of::<Vec<u8>>();
        if self.closing || self.output.is_none() || !retained_clone_grant_admits(grant, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) {
            return None;
        }
        Some((self.output.take().expect("clipboard PNG output was checked"), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

    pub fn cancel(&mut self) {
        self.closing = true;
        if let Some(encoder) = self.encoder.as_mut() { encoder.cancel(); }
    }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(encoder) = self.encoder.as_ref() { return encoder.close_demands(body); }
        self.retirement.next_owner_demands::<Vec<u8>>(self.output.is_some(), &None, body)
    }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing {
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { work: 0, result: Err(ValueError::invariant("clipboard PNG close requires cancellation").into()) });
        }
        if let Some(encoder) = self.encoder.as_mut() {
            let poll = encoder.close_step(body, effect);
            if encoder.terminal_is_empty() { self.encoder.take(); }
            return match poll {
                RetainedWorkPoll::Complete(turn) if !self.terminal_is_empty() => RetainedWorkPoll::Complete(RetainedWorkOutcome {
                    result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())),
                    work: turn.work,
                }),
                other => other,
            };
        }
        if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
        let turn = self.retirement.begin_granted(&mut self.output, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome {
            result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
            work: turn.work,
        })
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.encoder.is_none() && self.output.is_none() && self.retirement.is_empty()
    }
}

impl Drop for ClipboardPngWork {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "clipboard PNG requires funded retirement");
        if self.terminal_is_empty() {
            unsafe {
                ManuallyDrop::drop(&mut self.encoder);
                ManuallyDrop::drop(&mut self.output);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;

    #[test]
    fn png_output_is_funded_and_retires_its_source() {
        let image = RasterImage { width: 2, height: 1, pixels: vec![1, 2, 3, 255, 4, 5, 6, 128] };
        let mut work = ClipboardPngWork::new(image, 4096).unwrap();
        let grant = RetainedCloneGrant {
            maximum_items: 1024, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096,
            maximum_release_bytes: 4096, maximum_depth: 64,
        };
        let mut caller = OriginalWorkFixture::with_source(
            OperationId(702), Generation(1), OriginalWorkFixture::stock(), || Some(1), u64::MAX, 1 << 20,
        );
        let mut ready = false;
        for _ in 0..128 {
            let step = caller.turn(grant, |cx| {
                let (step, _) = cx.with_original_source_effect(grant, |_, effect| work.advance(512, effect))?.unwrap();
                let step = step?;
                cx.consume_retained(step.progress())?;
                Ok(step)
            }).unwrap();
            if matches!(step, RetainedCloneStep::Complete(_)) { ready = true; break; }
        }
        assert!(ready);
        let png = caller.turn(grant, |cx| {
            let (png, receipt) = work.take_output(grant).unwrap();
            cx.consume_retained(receipt)?;
            cx.consume_fuel(1);
            Ok(png)
        }).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        work.cancel();
        for _ in 0..128 {
            if work.terminal_is_empty() { break; }
            caller.turn(grant, |cx| {
                let demand = work.close_demands(512)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| work.close_step(512, effect))?;
                Ok(())
            }).unwrap();
        }
        assert!(work.terminal_is_empty());
        caller.finish();
    }
}
