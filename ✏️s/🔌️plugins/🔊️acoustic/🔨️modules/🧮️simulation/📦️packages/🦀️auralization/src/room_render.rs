//! 🎧️ Renders a point-source audio signal through a modeled room response.

use crate::AuralizationCursor;
use semio_acoustic_simulation::{impulse::{ImpulseMode, ImpulseOptions, StereoImpulseCursor}, Scene};

const RESPONSE_PAGE: usize = 256;
const OPERATIONS_PER_STEP: usize = 32;

/// 📊️ Reports cumulative response and output frames for a listening render.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoomRenderProgress {
    pub response_frames_ready: usize,
    pub response_frames_total: usize,
    pub output_frames_ready: usize,
    pub output_frames_total: usize,
    pub frames_written: usize,
    pub finished: bool,
}

struct Preparation {
    impulse: StereoImpulseCursor,
    source: Vec<f32>,
    response: Vec<[f32; 2]>,
}

enum Phase {
    Preparing(Preparation),
    Convolving(AuralizationCursor),
    Failed,
}

/// 🔊️ Bounded rendering of a mono source through the selected stereo room response.
pub struct RoomRenderCursor {
    phase: Phase,
    response_frames: usize,
    output_frames: usize,
    emitted: usize,
}

impl RoomRenderCursor {
    /// 🌱️ Selects a source and listener and reserves space for the modeled filter.
    pub fn new(
        scene: &Scene,
        source_id: &str,
        listener_id: &str,
        options: &ImpulseOptions,
        mode: ImpulseMode,
        source: Vec<f32>,
    ) -> Result<Self, String> {
        let impulse = StereoImpulseCursor::new_mode(scene, source_id, listener_id, options, mode)
            .map_err(|errors| errors.join("; "))?;
        Self::from_response(impulse, source).map_err(str::to_owned)
    }

    /// 🔗️ Joins a prepared response with a materialized mono recording.
    pub fn from_response(impulse: StereoImpulseCursor, source: Vec<f32>) -> Result<Self, &'static str> {
        if source.is_empty() { return Err("The listening source is empty."); }
        if impulse.completed_frames() != 0 { return Err("The room response has already advanced."); }
        let response_frames = impulse.convolution_frames();
        let output_frames = source.len().checked_add(response_frames - 1).ok_or("Listening render frame count exceeds the supported range.")?;
        let mut response = Vec::new();
        response.try_reserve_exact(response_frames).map_err(|_| "Could not reserve the room response.")?;
        Ok(Self {
            phase: Phase::Preparing(Preparation { impulse, source, response }),
            response_frames,
            output_frames,
            emitted: 0,
        })
    }

    /// 📐️ Quotes the capacity of an uninitialized stereo frame buffer.
    pub fn stereo_reservation_bytes(frames: usize) -> Option<usize> { frames.checked_mul(std::mem::size_of::<[f32; 2]>()) }

    pub(crate) fn next_heap_reservation(&self, work_limit: usize) -> Option<usize> {
        if let Phase::Preparing(state) = &self.phase {
            let remaining = self.response_frames - state.response.len();
            if remaining <= work_limit.min(RESPONSE_PAGE) {
                return AuralizationCursor::workspace_reservation_bytes(self.response_frames);
            }
        }
        if let Phase::Convolving(state) = &self.phase { return state.next_heap_reservation(); }
        Some(0)
    }

    /// 📤️ Quotes the next FFT workspace release when convolution has started.
    pub fn next_workspace_release(&self) -> usize {
        match &self.phase { Phase::Convolving(cursor) => cursor.next_workspace_release(), _ => 0 }
    }

    /// ♻️ Releases one FFT workspace allocation under the caller grant.
    pub fn retire_workspace_step(&mut self, maximum_release: usize) -> usize {
        match &mut self.phase { Phase::Convolving(cursor) => cursor.retire_workspace_step(maximum_release), _ => 0 }
    }

    /// 📏️ Returns the full output length including the filter tail.
    pub fn total_frames(&self) -> usize { self.output_frames }

    /// 🧮️ Returns the owned heap capacity in the current render phase.
    pub fn retained_heap_bytes(&self) -> Option<usize> {
        match &self.phase {
            Phase::Preparing(state) => state.source.capacity().checked_mul(std::mem::size_of::<f32>())?
                .checked_add(state.response.capacity().checked_mul(std::mem::size_of::<[f32; 2]>())?),
            Phase::Convolving(state) => state.retained_heap_bytes(),
            Phase::Failed => Some(0),
        }
    }

    /// ⏭️ Computes one short response page or convolution slice and writes a stereo prefix.
    pub fn step(&mut self, work_limit: usize, output: &mut [[f32; 2]]) -> Result<RoomRenderProgress, &'static str> {
        if work_limit == 0 || output.is_empty() { return Err("Listening render limits must be positive."); }
        let (response_frames_ready, frames_written, finished) = match &mut self.phase {
            Phase::Preparing(preparation) => {
                let remaining = self.response_frames - preparation.response.len();
                let count = remaining.min(RESPONSE_PAGE).min(work_limit);
                let mut page = [[0.0; 2]; RESPONSE_PAGE];
                let count = preparation.impulse.advance(&mut page[..count]);
                preparation.response.extend(page[..count].iter().map(|&[left, right]| [left as f32, right as f32]));
                let ready = preparation.response.len();
                if ready == self.response_frames {
                    let source = std::mem::take(&mut preparation.source);
                    let response = std::mem::take(&mut preparation.response);
                    self.phase = Phase::Failed;
                    self.phase = Phase::Convolving(AuralizationCursor::new(source, response)?);
                }
                (ready, 0, false)
            }
            Phase::Convolving(convolution) => {
                let progress = convolution.step(work_limit.min(OPERATIONS_PER_STEP), output)?;
                (self.response_frames, progress.frames_written, progress.finished)
            }
            Phase::Failed => return Err("Could not start the listening render."),
        };
        self.emitted += frames_written;
        Ok(RoomRenderProgress {
            response_frames_ready,
            response_frames_total: self.response_frames,
            output_frames_ready: self.emitted,
            output_frames_total: self.output_frames,
            frames_written,
            finished,
        })
    }
}
