//! 📋️ Bounded building blocks for an original Raster clipboard job.
#[path = "📐️crop/🦀️.rs"]
pub mod crop;
#[path = "🖼️selected/🦀️.rs"]
pub mod selected;
#[path = "🎯️coverage/🦀️.rs"]
pub mod coverage;
#[path = "📷️encode/🦀️.rs"]
pub mod encode;
#[path = "🗜️compressed/🦀️.rs"]
pub mod compressed;
#[path = "📦️paged-output/🦀️.rs"]
pub mod pages;
#[path = "📐️scanline/🦀️.rs"]
pub mod scanline;
#[path = "🗜️projected/🦀️.rs"]
pub mod projected;
#[path = "📏️wire/🦀️.rs"]
pub mod wire;
#[path = "🧱️metadata/🦀️.rs"]
pub mod metadata;
#[path = "🧩️fragment/🦀️.rs"]
pub mod fragment;
#[path = "📤️publication/🦀️.rs"]
pub mod publication;
#[path = "📐️layer/🦀️.rs"]
pub mod layer;
#[path = "✂️spans/🦀️.rs"]
pub mod spans;
#[path = "✂️mutation/🦀️.rs"]
pub mod mutation;
#[path = "🖼️source/🦀️.rs"]
pub mod source;
#[path = "🖼️system-png/🦀️.rs"]
pub mod system_png;
#[path = "📐️geometry/🦀️.rs"]
pub mod geometry;
#[path = "📌️placement/🦀️.rs"]
pub mod placement;
#[path = "✂️copy/🦀️.rs"]
pub mod copy;
#[path = "📌️paste/🦀️.rs"]
pub mod paste;

/// 📋️ An app whose clipboard jobs read and edit one Raster document under the Raster session configuration.
pub trait RasterClipboardApp: semio_plugin_decl_app::ArtifactApp<Snapshot = semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot, Config = semio_s_artifact_raster_raster_editor_session::config::RasterConfig, Mutation = semio_s_artifact_raster_raster_mutations::RasterMutation> {}
impl<A: semio_plugin_decl_app::ArtifactApp<Snapshot = semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot, Config = semio_s_artifact_raster_raster_editor_session::config::RasterConfig, Mutation = semio_s_artifact_raster_raster_mutations::RasterMutation>> RasterClipboardApp for A {}

/// 📋️ Admits or resumes the retained job of `copy`, `cut` or `paste`; `None` leaves the request to the editor's other routes.
pub fn admit<A: RasterClipboardApp, const TURN_RELEASE: usize>(
    request: &mut Option<ArtifactReservedToolJobRequest<A>>,
    output: &mut Option<Box<dyn ArtifactReservedJob + Send>>,
    construction: &mut OriginalConstructionAdmission,
    cx: &mut StepContext<'_>,
) -> Result<Option<bool>, OriginalTurnFailure> {
    let resumed = output.as_ref().map(|job| {
        let job = &**job as &dyn std::any::Any;
        (job.is::<ArtifactReservedRequestJob<A, copy::CopyCutWork<A, TURN_RELEASE>>>(), job.is::<ArtifactReservedRequestJob<A, paste::PasteWork<A, TURN_RELEASE>>>())
    });
    let action = request.as_ref().filter(|original| matches!(original.input, Some(ArtifactReservedToolInput::Action { .. }))).map(|original| original.tool_id.as_str());
    let (copies, pastes) = resumed.unwrap_or_else(|| (matches!(action, Some("copy" | "cut")), action == Some("paste")));
    if copies { return admit_reserved_work::<A, copy::CopyCutWork<A, TURN_RELEASE>>(request, output, construction, cx).map(Some); }
    if pastes { return admit_reserved_work::<A, paste::PasteWork<A, TURN_RELEASE>>(request, output, construction, cx).map(Some); }
    Ok(None)
}

use coverage::{CoverageAdvance, CoverageCursor};
use encode::ClipboardPngWork;
use selected::SelectedImageWork;
use semio_framework_job::{OriginalConstructionAdmission, OriginalTurnFailure, StepContext};
use semio_plugin_decl_app::tool_contract::{ArtifactReservedJob, ArtifactReservedRequestJob, ArtifactReservedToolInput, ArtifactReservedToolJobRequest, admit_reserved_work};
use semio_framework_pixels::{RasterImage, editing::PixelRect};
use semio_framework_value::{
    OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress,
    RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
    retained_clone::{RetainedCloneClose, retained_clone_grant_admits},
};
use semio_s_artifact_raster_raster_model::RasterSelectionSpans;
use std::mem::{ManuallyDrop, size_of};

const STORED_PNG_THRESHOLD: usize = 512 * 1024;

/// 🖼️ Encodes the selection within the original mounted clipboard ownership.
pub enum CopyImageWork {
    Stored(StoredImageWork),
    Compressed(projected::ProjectedClipboardPng),
}

impl CopyImageWork {
    pub fn new(source: Option<&[u8]>, width: u32, height: u32, bounds: PixelRect, spans: Option<&RasterSelectionSpans>, maximum_wire: usize, metadata_wire: usize, owner_release: usize) -> Result<Self, ValueError> {
        let wire_ceiling = wire::maximum_png_bytes(maximum_wire, metadata_wire);
        let release_ceiling = wire::mounted_png_ceiling(wire_ceiling, owner_release);
        let raw = (bounds.width as usize).checked_mul(4).and_then(|row| row.checked_add(1))
            .and_then(|row| row.checked_mul(bounds.height as usize));
        let stored = raw.and_then(|raw| raw.checked_add(raw.div_ceil(4096) * 5 + 63));
        if stored.is_some_and(|bytes| bytes <= release_ceiling.min(STORED_PNG_THRESHOLD)) {
            return StoredImageWork::new(source, width, height, bounds, spans, release_ceiling).map(Self::Stored);
        }
        projected::ProjectedClipboardPng::new(source, width, height, bounds, spans, wire_ceiling, release_ceiling).map(Self::Compressed)
    }

    pub fn advance(&mut self, source: Option<&[u8]>, spans: Option<&RasterSelectionSpans>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        match self {
            Self::Stored(work) => work.advance(source, spans, body, effect),
            Self::Compressed(work) => work.advance(source, spans, effect),
        }
    }

    pub fn take_output(&mut self, grant: RetainedCloneGrant) -> Option<(Vec<u8>, RetainedCloneProgress)> {
        match self { Self::Stored(work) => work.take_output(grant), Self::Compressed(work) => work.take_output(grant) }
    }

    pub fn cancel(&mut self) {
        match self { Self::Stored(work) => work.cancel(), Self::Compressed(work) => work.cancel() }
    }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        match self { Self::Stored(work) => work.close_demands(body), Self::Compressed(work) => work.close_demands(body) }
    }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        match self { Self::Stored(work) => work.close_step(body, effect), Self::Compressed(work) => work.close_step(body, effect) }
    }

    pub fn terminal_is_empty(&self) -> bool {
        match self { Self::Stored(work) => work.terminal_is_empty(), Self::Compressed(work) => work.terminal_is_empty() }
    }
}

/// 🧮️ The stored encoder uses the compact path when the exact image and PNG fit one release.
pub struct StoredImageWork {
    selected: Option<SelectedImageWork>,
    coverage: CoverageCursor,
    image: ManuallyDrop<Option<RasterImage>>,
    png: Option<ClipboardPngWork>,
    retirement: RetainedCloneClose,
    maximum_png: usize,
    selection: Option<usize>,
    phase: u8,
    closing: bool,
}

impl StoredImageWork {
    fn new(source: Option<&[u8]>, width: u32, height: u32, bounds: PixelRect, spans: Option<&RasterSelectionSpans>, maximum_png: usize) -> Result<Self, ValueError> {
        Ok(Self {
            selected: Some(SelectedImageWork::new(source, width, height, bounds)?),
            coverage: CoverageCursor::default(),
            image: ManuallyDrop::new(None),
            png: None,
            retirement: RetainedCloneClose::default(),
            maximum_png,
            selection: spans.map(|spans| spans as *const RasterSelectionSpans as usize),
            phase: 0,
            closing: false,
        })
    }

    pub fn demands(&self, spans: Option<&RasterSelectionSpans>, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.closing { return Err(ValueError::invariant("clipboard copy is closing")); }
        if spans.map(|spans| spans as *const RasterSelectionSpans as usize) != self.selection { return Err(ValueError::invariant("raster.clipboard.source-changed")); }
        match self.phase {
            0 => {
                let selection = self.coverage.demands(spans)?;
                let pixels = self.selected.as_ref().ok_or_else(|| ValueError::invariant("clipboard image owner is absent"))?.demands(body)?;
                Ok(RetirementDemand {
                    copy_bytes: selection.copy_bytes.max(pixels.copy_bytes),
                    capacity_bytes: selection.capacity_bytes.max(pixels.capacity_bytes),
                    release_bytes: selection.release_bytes.max(pixels.release_bytes),
                    depth: selection.depth.max(pixels.depth),
                })
            }
            1 => Ok(RetirementDemand { copy_bytes: size_of::<RasterImage>(), depth: 1, ..Default::default() }),
            2 => Ok(RetirementDemand { copy_bytes: size_of::<RasterImage>() + size_of::<ClipboardPngWork>(), depth: 1, ..Default::default() }),
            3 => self.png.as_ref().ok_or_else(|| ValueError::invariant("clipboard PNG owner is absent"))?.demands(body),
            _ => Ok(RetirementDemand::default()),
        }
    }

    pub fn advance(&mut self, source: Option<&[u8]>, spans: Option<&RasterSelectionSpans>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.demands(spans, body)?;
        let grant = effect.grant();
        if !retained_clone_grant_admits(grant, demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        match self.phase {
            0 => {
                let selected = self.selected.as_mut().ok_or_else(|| ValueError::invariant("clipboard image owner is absent"))?;
                let index = selected.next_source_index().ok_or_else(|| ValueError::invariant("clipboard image ended before its handoff"))?;
                match self.coverage.advance(spans, index, usize::MAX - index, effect)? {
                    CoverageAdvance::Pending => Ok(RetainedCloneStep::Progress(Default::default())),
                    CoverageAdvance::Progress(progress) => Ok(RetainedCloneStep::Progress(progress)),
                    CoverageAdvance::Run { coverage, length } => {
                        let step = selected.advance(source, coverage, length, effect)?;
                        if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = 1; }
                        Ok(RetainedCloneStep::Progress(step.progress()))
                    }
                }
            }
            1 => {
                if effect.remaining_work_units()? == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let selected = self.selected.as_mut().expect("clipboard image owner was checked");
                let Some((image, progress)) = selected.take_result(grant)? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
                if !effect.performed(1)? { *self.image = Some(image); return Err(ValueError::invariant("clipboard image handoff exceeded its work grant")); }
                *self.image = Some(image);
                selected.cancel();
                self.phase = 2;
                Ok(RetainedCloneStep::Progress(progress))
            }
            2 => {
                if effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let image = self.image.take().ok_or_else(|| ValueError::invariant("clipboard image handoff is absent"))?;
                match ClipboardPngWork::new(image, self.maximum_png) {
                    Ok(png) => { self.png = Some(png); self.phase = 3; }
                    Err((error, image)) => { *self.image = Some(image); return Err(error); }
                }
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
            }
            3 => {
                let step = self.png.as_mut().expect("clipboard PNG owner was checked").advance(body, effect)?;
                if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = 4; }
                Ok(step)
            }
            _ => Ok(RetainedCloneStep::Complete(Default::default())),
        }
    }

    pub fn take_output(&mut self, grant: RetainedCloneGrant) -> Option<(Vec<u8>, RetainedCloneProgress)> {
        if self.closing || self.phase != 4 { return None; }
        self.png.as_mut()?.take_output(grant)
    }

    pub fn cancel(&mut self) {
        self.closing = true;
        if let Some(selected) = self.selected.as_mut() { selected.cancel(); }
        if let Some(png) = self.png.as_mut() { png.cancel(); }
    }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(selected) = self.selected.as_ref() { return selected.close_demands(body); }
        if let Some(png) = self.png.as_ref() { return png.close_demands(body); }
        self.retirement.next_owner_demands::<RasterImage>(self.image.is_some(), &None, body)
    }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing { return RetainedWorkPoll::Complete(RetainedWorkOutcome { work: 0, result: Err(ValueError::invariant("clipboard copy close requires cancellation").into()) }); }
        let poll = if let Some(selected) = self.selected.as_mut() {
            let poll = selected.close_step(body, effect);
            if selected.terminal_is_empty() { self.selected.take(); }
            poll
        } else if let Some(png) = self.png.as_mut() {
            let poll = png.close_step(body, effect);
            if png.terminal_is_empty() { self.png.take(); }
            poll
        } else if !self.retirement.is_empty() {
            self.retirement.step_granted(body, effect)
        } else {
            let turn = self.retirement.begin_granted(&mut self.image, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                work: turn.work,
            })
        };
        match poll {
            RetainedWorkPoll::Complete(turn) if !self.terminal_is_empty() => RetainedWorkPoll::Complete(RetainedWorkOutcome {
                result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())),
                work: turn.work,
            }),
            other => other,
        }
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.selected.is_none() && self.png.is_none() && self.image.is_none() && self.retirement.is_empty()
    }
}

impl Drop for StoredImageWork {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "clipboard copy requires funded retirement");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.image); } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;

    #[test]
    fn full_layer_copy_encodes_and_closes_all_original_owners() {
        let source = [1, 2, 3, 255, 4, 5, 6, 128, 7, 8, 9, 0, 10, 11, 12, 255];
        let bounds = PixelRect { x: 0, y: 0, width: 2, height: 2 };
        let mut work = CopyImageWork::new(Some(&source), 2, 2, bounds, None, 6 * 1_048_576 + 16_384, 16_384, 1 << 24).unwrap();
        let grant = RetainedCloneGrant {
            maximum_items: 1024, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096,
            maximum_release_bytes: 4096, maximum_depth: 64,
        };
        let mut caller = OriginalWorkFixture::with_source(
            OperationId(703), Generation(1), OriginalWorkFixture::stock(), || Some(1), u64::MAX, 1 << 20,
        );
        let mut ready = false;
        for _ in 0..256 {
            let step = caller.turn(grant, |cx| {
                let (step, _) = cx.with_original_source_effect(grant, |_, effect| work.advance(Some(&source), None, 512, effect))?.unwrap();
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
        for _ in 0..256 {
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

#[cfg(test)]
#[path = "🧪️tests/🚫️size-refusals/🦀️.rs"]
mod size_refusal_laws;
