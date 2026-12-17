//! 🖼️ Copies a layer-local rectangle of immutable pixels into the clipboard image under the caller's grants.

use semio_framework_pixels::{RasterImage, editing::{PixelRect, validate_extent}};
use semio_framework_value::{
    OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress,
    RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
    ValueRefusalKind, retained_clone::{RetainedCloneClose, retained_clone_grant_admits},
};
use std::mem::{ManuallyDrop, size_of};

const MAX_COPY_PIXELS: usize = 1024;

pub struct SelectedImageWork {
    source: Option<usize>,
    source_width: usize,
    source_bytes: usize,
    bounds: PixelRect,
    output: ManuallyDrop<Option<RasterImage>>,
    retirement: RetainedCloneClose,
    reserved: bool,
    closing: bool,
}

fn refusal(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

impl SelectedImageWork {
    pub fn new(
        source: Option<&[u8]>,
        source_width: u32,
        source_height: u32,
        bounds: PixelRect,
    ) -> Result<Self, ValueError> {
        let source_bytes = validate_extent(source_width, source_height)
            .map_err(|_| refusal("clipboard source extent exceeds the raster limit"))? * 4;
        validate_extent(bounds.width, bounds.height)
            .map_err(|_| refusal("clipboard selection extent exceeds the raster limit"))?;
        if source.is_some_and(|pixels| pixels.len() != source_bytes)
            || u64::from(bounds.x) + u64::from(bounds.width) > u64::from(source_width)
            || u64::from(bounds.y) + u64::from(bounds.height) > u64::from(source_height)
        {
            return Err(refusal("clipboard selection exceeds its original image"));
        }
        Ok(Self {
            source: source.map(|pixels| pixels.as_ptr() as usize),
            source_width: source_width as usize,
            source_bytes,
            bounds,
            output: ManuallyDrop::new(Some(RasterImage {
                width: bounds.width,
                height: bounds.height,
                pixels: Vec::new(),
            })),
            retirement: RetainedCloneClose::default(),
            reserved: false,
            closing: false,
        })
    }

    fn output_bytes(&self) -> usize {
        self.bounds.width as usize * self.bounds.height as usize * 4
    }

    fn row_remaining(&self, bytes: usize) -> usize {
        let width = self.bounds.width as usize;
        width - (bytes / 4) % width
    }

    pub fn next_source_index(&self) -> Option<usize> {
        let output = self.output.as_ref()?;
        if self.closing || output.pixels.len() == self.output_bytes() {
            return None;
        }
        let index = output.pixels.len() / 4;
        let width = self.bounds.width as usize;
        Some((self.bounds.y as usize + index / width) * self.source_width
            + self.bounds.x as usize + index % width)
    }

    pub fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let output = self.output.as_ref().filter(|_| !self.closing)
            .ok_or_else(|| refusal("clipboard image is no longer writable"))?;
        if !self.reserved {
            return Ok(RetirementDemand { capacity_bytes: self.output_bytes(), depth: 1, ..Default::default() });
        }
        if output.pixels.len() == self.output_bytes() {
            return Ok(Default::default());
        }
        let pixels = self.row_remaining(output.pixels.len()).min(body / 4).min(MAX_COPY_PIXELS);
        Ok(RetirementDemand { copy_bytes: pixels.max(1) * 4, depth: 1, ..Default::default() })
    }

    pub fn advance(
        &mut self,
        source: Option<&[u8]>,
        coverage: u8,
        run_pixels: usize,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if source.map(|pixels| pixels.as_ptr() as usize) != self.source
            || source.is_some_and(|pixels| pixels.len() != self.source_bytes)
        {
            return Err(refusal("clipboard source changed during selection copy"));
        }
        let grant = effect.grant();
        let demand = self.demands(grant.maximum_copy_bytes)?;
        if !retained_clone_grant_admits(grant, demand) {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }

        let source_index = self.next_source_index();
        let output_bytes = self.output_bytes();
        let output = self.output.as_mut().expect("clipboard image has been checked");
        if !self.reserved {
            if !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            output.pixels.try_reserve_exact(output_bytes)
                .map_err(|_| refusal("clipboard image allocation failed"))?;
            let receipt = RetainedCloneProgress {
                copied_items: 1,
                retained_capacity_bytes: output.pixels.capacity(),
                ..Default::default()
            };
            self.reserved = true;
            if !receipt.fits(grant) {
                return Err(refusal("clipboard image exceeded its allocation grant").with_retained_progress(receipt));
            }
            return Ok(RetainedCloneStep::Progress(receipt));
        }

        let Some(source_index) = source_index else {
            return Ok(RetainedCloneStep::Complete(Default::default()));
        };
        let work = usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
        let count = run_pixels.min(work).min(demand.copy_bytes / 4);
        if count == 0 || !effect.performed(count as u64)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        let bytes = count * 4;
        match source.filter(|_| coverage != 0) {
            Some(source) => {
                let start = source_index * 4;
                for pixel in source[start..start + bytes].chunks_exact(4) {
                    let alpha = ((u16::from(pixel[3]) * u16::from(coverage) + 127) / 255) as u8;
                    output.pixels.extend_from_slice(&[pixel[0], pixel[1], pixel[2], alpha]);
                }
            }
            None => output.pixels.resize(output.pixels.len() + bytes, 0),
        }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
        Ok(if output.pixels.len() == output_bytes {
            RetainedCloneStep::Complete(receipt)
        } else {
            RetainedCloneStep::Progress(receipt)
        })
    }

    pub fn take_result(
        &mut self,
        grant: RetainedCloneGrant,
    ) -> Result<Option<(RasterImage, RetainedCloneProgress)>, ValueError> {
        let bytes = size_of::<RasterImage>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        if self.closing
            || self.output.as_ref().is_none_or(|output| output.pixels.len() != self.output_bytes())
            || !retained_clone_grant_admits(grant, demand)
        {
            return Ok(None);
        }
        let output = self.output.take().expect("completed clipboard image is retained");
        Ok(Some((output, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }

    pub fn cancel(&mut self) {
        self.closing = true;
    }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.retirement.next_owner_demands::<RasterImage>(self.output.is_some(), &None, body)
    }

    pub fn close_step(
        &mut self,
        body: usize,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> OriginalRetirementPoll {
        if !self.closing {
            return RetainedWorkPoll::Complete(RetainedWorkOutcome {
                work: 0,
                result: Err(refusal("clipboard image close requires cancellation").into()),
            });
        }
        if !self.retirement.is_empty() {
            return self.retirement.step_granted(body, effect);
        }
        let turn = self.retirement.begin_granted(&mut self.output, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome {
            result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
            work: turn.work,
        })
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.output.is_none() && self.retirement.is_empty()
    }
}

impl Drop for SelectedImageWork {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "clipboard image requires funded retirement");
        if self.terminal_is_empty() {
            unsafe { ManuallyDrop::drop(&mut self.output) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;

    fn grant(copy: usize, capacity: usize) -> RetainedCloneGrant {
        RetainedCloneGrant {
            maximum_items: 1,
            maximum_copy_bytes: copy,
            maximum_capacity_bytes: capacity,
            maximum_release_bytes: 4096,
            maximum_depth: 64,
        }
    }

    fn rgba(value: &serde_json::Value) -> Vec<u8> {
        serde_json::from_value::<Vec<[u8; 4]>>(value.clone()).unwrap().into_iter().flatten().collect()
    }

    #[test]
    fn funded_rectangle_copies_coverage_and_retires_owned_pixels() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../🧪️tests/🧫️fixtures/📋️clipboard/🔣️.json"
        )).unwrap();
        let source = rgba(&fixture["rgba"]);
        let full = rgba(&fixture["copiedRgba"]);
        let coverage: Vec<u8> = serde_json::from_value(fixture["coverage"].clone()).unwrap();
        let expected = [1, 2, 4, 5].into_iter()
            .flat_map(|index| full[index * 4..index * 4 + 4].iter().copied())
            .collect::<Vec<_>>();
        let mut work = SelectedImageWork::new(Some(&source), 3, 2, PixelRect {
            x: 1, y: 0, width: 2, height: 2,
        }).unwrap();
        let stock = RetainedCloneGrant {
            maximum_items: 1024,
            maximum_copy_bytes: 65536,
            maximum_capacity_bytes: 65536,
            maximum_release_bytes: 65536,
            maximum_depth: 64,
        };
        let mut caller = OriginalWorkFixture::with_source(
            OperationId(701), Generation(1), stock, || Some(1), u64::MAX, 1 << 20,
        );

        let short = grant(4, 15);
        caller.turn(short, |cx| {
            let (step, units) = cx.with_original_source_effect(short, |_, effect| {
                work.advance(Some(&source), 255, 1, effect)
            })?.unwrap();
            assert_eq!(step?.progress(), RetainedCloneProgress::default());
            assert_eq!(units, 0);
            Ok(())
        }).unwrap();

        let loan = grant(4, 16);
        let mut source_indices = Vec::new();
        for _ in 0..5 {
            let index = work.next_source_index().unwrap();
            let previously_reserved = work.reserved;
            let step = caller.turn(loan, |cx| {
                let (step, units) = cx.with_original_source_effect(loan, |_, effect| {
                    work.advance(Some(&source), coverage[index], 4, effect)
                })?.unwrap();
                let step = step?;
                let receipt = step.progress();
                assert_eq!(units, 1);
                assert_eq!(receipt.copied_bytes, if previously_reserved { 4 } else { 0 });
                assert_eq!(receipt.retained_capacity_bytes, if previously_reserved { 0 } else { 16 });
                cx.consume_retained(receipt)?;
                Ok(step)
            }).unwrap();
            if previously_reserved {
                source_indices.push(index);
            }
            if matches!(step, RetainedCloneStep::Complete(_)) {
                break;
            }
        }
        assert_eq!(source_indices, [1, 2, 4, 5]);
        assert_eq!(work.output.as_ref().unwrap().pixels, expected);
        assert!(work.next_source_index().is_none());

        work.cancel();
        for _ in 0..64 {
            if work.terminal_is_empty() { break; }
            let close = grant(256, 4096);
            caller.turn(close, |cx| {
                let demand = work.close_demands(256)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| work.close_step(256, effect))?;
                Ok(())
            }).unwrap();
        }
        assert!(work.terminal_is_empty());
    }
}
