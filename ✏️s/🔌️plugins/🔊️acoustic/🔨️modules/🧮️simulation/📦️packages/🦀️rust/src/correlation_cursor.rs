//! 🎧️ Bounded, resumable interaural correlation over stereo impulse frames.

use super::{BinauralCorrelationView, CorrelationBand, CorrelationPeak};
use crate::frequency_response::{analysis_buffer::AnalysisBuffer, FrequencySamples};
use crate::OCTAVE_BANDS;
use std::f64::consts::{PI, SQRT_2};

const BAND_COUNT: usize = OCTAVE_BANDS.len() + 1;

/// ⏱️ Maximum frame operations performed in a single advance.
pub const MAX_CORRELATION_WORK_PER_ADVANCE: usize = 4096;

#[derive(Clone, Copy, Default)]
struct Biquad {
    numerator: [f64; 3],
    denominator: [f64; 2],
    input: [f64; 2],
    output: [f64; 2],
}

impl Biquad {
    fn new(frequency: f64, sample_rate: f64, highpass: bool) -> Self {
        let (sin, cos) = (2.0 * PI * frequency / sample_rate).sin_cos();
        let alpha = sin / SQRT_2;
        let a0 = 1.0 + alpha;
        let b0 = if highpass { (1.0 + cos) / (2.0 * a0) } else { (1.0 - cos) / (2.0 * a0) };
        let b1 = if highpass { -2.0 * b0 } else { 2.0 * b0 };
        Self { numerator: [b0, b1, b0], denominator: [-2.0 * cos / a0, (1.0 - alpha) / a0], ..Self::default() }
    }

    fn sample(&mut self, input: f64) -> f64 {
        let [b0, b1, b2] = self.numerator;
        let [a1, a2] = self.denominator;
        let [x1, x2] = self.input;
        let [y1, y2] = self.output;
        let output = b0 * input + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2;
        self.input = [input, x1];
        self.output = [output, y1];
        output
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Stage { MeasurePeak, PrepareBand, ScanDelay, Complete, Retiring }

/// 🧮️ Computes one broadband and up to six octave results with admitted reusable scratch.
pub struct CorrelationCursor<L, R> {
    left: L,
    right: R,
    scratch: AnalysisBuffer<[f64; 2], 256>,
    sample_rate: f64,
    frames: usize,
    onset: usize,
    early_end: usize,
    max_delay: usize,
    stage: Stage,
    position: usize,
    band: usize,
    band_count: usize,
    bands: [CorrelationBand; BAND_COUNT],
    filters: [[Biquad; 2]; 2],
    peaks: [f64; 2],
    energy: [[f64; 2]; 2],
    denominators: [Option<f64>; 3],
    delay_ordinal: usize,
    dot: [f64; 3],
    completed: usize,
    total: usize,
}

impl<L: FrequencySamples, R: FrequencySamples> CorrelationCursor<L, R> {
    /// 🎚️ Validates frame bounds and sets up the measurement without allocating scratch.
    pub fn new(left: L, right: R, sample_rate: f64, onset_seconds: f64) -> Result<Self, &'static str> {
        if !(8000.0..=192000.0).contains(&sample_rate) { return Err("sample rate must be finite and between 8000 and 192000 Hz"); }
        let frames = left.frame_count();
        if !(2..=524288).contains(&frames) || frames != right.frame_count() { return Err("stereo channels must have the same length between 2 and 524288"); }
        if !onset_seconds.is_finite() || onset_seconds < 0.0 { return Err("onset must be finite and nonnegative"); }
        let onset = (onset_seconds * sample_rate).round();
        if !onset.is_finite() || onset >= frames as f64 { return Err("onset must occur within the impulse"); }
        let onset = onset as usize;
        let early_end = (onset + (0.08 * sample_rate).round() as usize).min(frames);
        let max_delay = ((sample_rate / 1000.0).floor() as usize).min(frames - onset - 1);
        let band_count = 1 + OCTAVE_BANDS.iter().take_while(|&&frequency| f64::from(frequency) * SQRT_2 < sample_rate / 2.0).count();
        let bands = std::array::from_fn(|index| CorrelationBand { frequency_hz: index.checked_sub(1).map(|band| OCTAVE_BANDS[band]), ..CorrelationBand::default() });
        let scan_work = (2 * max_delay + 1) * (frames - onset) - max_delay * (max_delay + 1);
        Ok(Self {
            left, right, scratch: AnalysisBuffer::new(frames), sample_rate, frames, onset, early_end,
            max_delay, stage: Stage::MeasurePeak, position: 0, band: 0, band_count, bands,
            filters: [[Biquad::default(); 2]; 2], peaks: [0.0; 2], energy: [[0.0; 2]; 2],
            denominators: [None; 3], delay_ordinal: 0, dot: [0.0; 3],
            completed: 0, total: frames + band_count * (frames + scan_work),
        })
    }

    /// 📊️ Reports completed and total frame operations across all supported bands.
    pub fn progress(&self) -> (usize, usize) { (self.completed, self.total) }

    /// 📏️ Quotes the next allocation required for progress.
    pub fn next_allocation_bytes(&self) -> usize {
        if self.stage == Stage::PrepareBand { self.scratch.next_allocation_bytes() } else { 0 }
    }

    /// 🧱️ Allocates at most one quoted page or directory from the available capacity.
    pub fn allocate_next(&mut self, capacity: usize) -> usize {
        let bytes = self.next_allocation_bytes();
        if bytes == 0 || bytes > capacity { return 0; }
        self.scratch.allocate_next(bytes)
    }

    /// ▶️ Advances at most the requested number of frame operations with already admitted scratch.
    pub fn advance_admitted(&mut self, maximum_work: usize) -> Result<bool, &'static str> {
        if maximum_work == 0 { return Err("correlation work limit must be positive"); }
        let mut remaining = maximum_work.min(MAX_CORRELATION_WORK_PER_ADVANCE);
        while remaining > 0 {
            let count = match self.stage {
                Stage::MeasurePeak => { self.measure_peak()?; 1 }
                Stage::PrepareBand if self.scratch.spare() > 0 => { self.prepare_band(); 1 }
                Stage::PrepareBand => break,
                Stage::ScanDelay => self.scan_delay(remaining),
                Stage::Complete => return Ok(true),
                Stage::Retiring => return Err("correlation is retiring"),
            };
            remaining -= count;
            self.completed += count;
        }
        Ok(self.stage == Stage::Complete)
    }

    /// 📋️ Borrows the completed result without allocating.
    pub fn result(&self) -> Option<BinauralCorrelationView<'_>> {
        (self.stage == Stage::Complete).then(|| BinauralCorrelationView {
            sample_rate: self.sample_rate,
            onset_seconds: self.onset as f64 / self.sample_rate,
            duration_seconds: (self.frames - self.onset) as f64 / self.sample_rate,
            bands: &self.bands[..self.band_count],
        })
    }

    /// 🛑️ Stops computation before releasing scratch in bounded steps.
    pub fn begin_retirement(&mut self) { self.stage = Stage::Retiring; }

    /// 📦️ Quotes the next retained allocation that can be retired.
    pub fn next_release_bytes(&self) -> usize {
        self.scratch.next_release_bytes()
    }

    /// ♻️ Returns one admitted allocation up to the supplied limit.
    pub fn release_next(&mut self, limit: usize) -> usize {
        if self.stage == Stage::Retiring { self.scratch.release_next(limit) } else { 0 }
    }

    pub(crate) fn samples(&self) -> (&L, &R) { (&self.left, &self.right) }

    pub(crate) fn samples_mut(&mut self) -> (&mut L, &mut R) { (&mut self.left, &mut self.right) }

    /// 🎙️ Returns the caller-owned channels after all scratch has been retired.
    pub fn into_channels(self) -> (L, R) { (self.left, self.right) }

    fn input(&self) -> [f64; 2] { [self.left.sample_at(self.position), self.right.sample_at(self.position)] }

    fn measure_peak(&mut self) -> Result<(), &'static str> {
        let input = self.input();
        if !input.iter().all(|sample| sample.is_finite()) { return Err("impulse samples must be finite"); }
        for (peak, sample) in self.peaks.iter_mut().zip(input) { *peak = peak.max(sample.abs()); }
        self.position += 1;
        if self.position == self.frames { self.begin_band(); }
        Ok(())
    }

    fn begin_band(&mut self) {
        self.position = 0;
        self.energy = [[0.0; 2]; 2];
        self.scratch.clear();
        if let Some(frequency) = self.bands[self.band].frequency_hz.map(f64::from) {
            self.filters = [[Biquad::new(frequency / SQRT_2, self.sample_rate, true), Biquad::new(frequency * SQRT_2, self.sample_rate, false)]; 2];
        }
        self.stage = Stage::PrepareBand;
    }

    fn prepare_band(&mut self) {
        let mut frame = self.input();
        for (ear, sample) in frame.iter_mut().enumerate() {
            *sample = if self.peaks[ear] == 0.0 { 0.0 } else { *sample / self.peaks[ear] };
            if self.band != 0 {
                for filter in &mut self.filters[ear] { *sample = filter.sample(*sample); }
            }
            if self.position >= self.onset {
                self.energy[usize::from(self.position >= self.early_end)][ear] += *sample * *sample;
            }
        }
        self.scratch.push(frame);
        self.position += 1;
        if self.position != self.frames { return; }
        let [early, late] = self.energy;
        let full = [early[0] + late[0], early[1] + late[1]];
        self.denominators = [early, late, full].map(|[left, right]| {
            (left > 1e-12 * full[0] && right > 1e-12 * full[1]).then(|| left.sqrt() * right.sqrt())
        });
        let [early, late, full] = self.denominators.map(|denominator| denominator.map(|_| CorrelationPeak::default()));
        self.bands[self.band].early = early;
        self.bands[self.band].late = late;
        self.bands[self.band].full = full;
        self.delay_ordinal = 0;
        self.position = self.onset;
        self.stage = Stage::ScanDelay;
    }

    fn scan_delay(&mut self, maximum_work: usize) -> usize {
        let shift = self.delay_ordinal.div_ceil(2);
        let negative = self.delay_ordinal % 2 == 1;
        let [left, right] = if negative { [shift, 0] } else { [0, shift] };
        let position = self.position;
        let stop = self.frames - shift;
        let (segment, end) = if position + shift < self.early_end {
            (0, self.early_end - shift)
        } else if position < self.early_end {
            (1, self.early_end.min(stop))
        } else {
            (2, stop)
        };
        let left = self.scratch.chunk_at(position + left);
        let right = self.scratch.chunk_at(position + right);
        let count = maximum_work.min(end - position).min(left.len()).min(right.len());
        let dot = &mut self.dot[segment];
        for (left, right) in left[..count].iter().zip(&right[..count]) { *dot += left[0] * right[1]; }
        self.position += count;
        if self.position == stop { self.finish_delay(shift, negative); }
        count
    }

    fn finish_delay(&mut self, shift: usize, negative: bool) {
        let [early, crossing, late] = self.dot;
        let values = [early, late, early + crossing + late];
        let lag_seconds = shift as f64 * if negative { -1.0 } else { 1.0 } / self.sample_rate;
        let band = &mut self.bands[self.band];
        for ((target, value), divisor) in [&mut band.early, &mut band.late, &mut band.full].into_iter().zip(values).zip(self.denominators) {
            if let (Some(peak), Some(divisor)) = (target, divisor) {
                let coefficient = (value.abs() / divisor).min(1.0);
                if coefficient > peak.coefficient + 1e-12 { *peak = CorrelationPeak { coefficient, lag_seconds }; }
            }
        }
        self.dot = [0.0; 3];
        self.delay_ordinal += 1;
        self.position = self.onset;
        if self.delay_ordinal <= 2 * self.max_delay { return; }
        self.band += 1;
        if self.band == self.band_count { self.stage = Stage::Complete; } else { self.begin_band(); }
    }
}
