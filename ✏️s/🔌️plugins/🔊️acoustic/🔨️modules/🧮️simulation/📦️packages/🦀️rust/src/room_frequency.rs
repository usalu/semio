//! 🎧️ Staged headphone response for a selected Acoustic source and listening point.

use crate::binaural_correlation::{BinauralCorrelationView, CorrelationCursor};
use crate::frequency_response::analysis_buffer::AnalysisBuffer;
use crate::frequency_response::{FrequencyResponse, FrequencyResponseCursor, FrequencyResponseView, FrequencySamples};
use crate::impulse::{ImpulseOptions, ImpulsePairSeed, StereoImpulseCursor, SAMPLE_RATE};
use crate::Scene;
use std::mem::size_of;

const FRAMES_PER_ADVANCE: usize = 1024;
type Channel = AnalysisBuffer<f64, 512>;

impl FrequencySamples for Channel {
    fn frame_count(&self) -> usize { self.len() }
    fn sample_at(&self, index: usize) -> f64 { self[index] }
}

/// ⏳️ Reports the current phase and its completed and total work.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoomFrequencyProgress {
    Impulse { frames: usize, total: usize },
    Spectrum { operations: usize, total: usize },
    Correlation { operations: usize, total: usize },
}

enum Work {
    Impulse { left: Channel, right: Channel },
    Spectrum(FrequencyResponseCursor<Channel, Channel>),
}

/// 📈️ Renders raw binaural frames and analyzes the response in separate bounded turns.
pub struct RoomFrequencyCursor {
    impulse: Option<Box<StereoImpulseCursor>>,
    frames: usize,
    work: Work,
    correlation: Option<CorrelationCursor<Channel, Channel>>,
    measure_correlation: bool,
    retiring: bool,
}

impl RoomFrequencyCursor {
    /// 🌱️ Returns the retained allocation for the initial modeled impulse.
    pub const fn initial_capacity_bytes() -> usize { size_of::<StereoImpulseCursor>() }

    /// 🎚️ Selects the authored source and listener after the caller admits initial capacity.
    pub fn new(scene: &Scene, source: &str, listener: &str, options: &ImpulseOptions) -> Result<Self, Vec<String>> {
        StereoImpulseCursor::new(scene, source, listener, options).map(Self::from_impulse)
    }

    /// 🎧️ Opens a paid frequency-analysis cursor from a compact pair seed.
    pub fn from_pair(seed: &ImpulsePairSeed, options: &ImpulseOptions) -> Result<Self, Vec<String>> {
        StereoImpulseCursor::from_pair(seed, options).map(Self::from_impulse)
    }

    fn from_impulse(cursor: StereoImpulseCursor) -> Self {
        let frames = cursor.total_frames();
        Self {
            impulse: Some(Box::new(cursor)),
            frames,
            work: Work::Impulse { left: Channel::new(frames), right: Channel::new(frames) },
            correlation: None,
            measure_correlation: false,
            retiring: false,
        }
    }

    /// 🎧️ Includes interaural correlation of the same stereo impulse in the run.
    pub fn with_correlation(mut self) -> Self {
        self.measure_correlation = true;
        self
    }

    /// 📋️ Borrows interaural values once the listening analysis completes.
    pub fn correlation_result(&self) -> Option<BinauralCorrelationView<'_>> {
        self.correlation.as_ref()?.result()
    }

    /// 📊️ Identifies the current phase and how much work it has completed.
    pub fn progress(&self) -> RoomFrequencyProgress {
        if let Some(cursor) = &self.correlation {
            let (operations, total) = cursor.progress();
            return RoomFrequencyProgress::Correlation { operations, total };
        }
        match &self.work {
            Work::Impulse { left, .. } => RoomFrequencyProgress::Impulse { frames: left.len(), total: self.frames },
            Work::Spectrum(cursor) => {
                let (operations, total) = cursor.progress();
                RoomFrequencyProgress::Spectrum { operations, total }
            }
        }
    }

    /// 📦️ Quotes the next scratch allocation before a phase can proceed.
    pub fn next_allocation_bytes(&self) -> usize {
        if self.retiring { return 0; }
        if let Some(cursor) = &self.correlation { return cursor.next_allocation_bytes(); }
        match &self.work {
            Work::Impulse { left, right } => {
                let bytes = left.next_allocation_bytes();
                if bytes != 0 { bytes } else { right.next_allocation_bytes() }
            }
            Work::Spectrum(cursor) => cursor.next_allocation_bytes(),
        }
    }

    /// 🧱️ Allocates at most one quoted page or directory with the supplied capacity.
    pub fn allocate_next(&mut self, capacity: usize) -> usize {
        let bytes = self.next_allocation_bytes();
        if bytes == 0 || bytes > capacity { return 0; }
        if let Some(cursor) = &mut self.correlation { return cursor.allocate_next(bytes); }
        match &mut self.work {
            Work::Impulse { left, right } => {
                if left.next_allocation_bytes() != 0 { left.allocate_next(bytes) } else { right.allocate_next(bytes) }
            }
            Work::Spectrum(cursor) => cursor.allocate_next(bytes),
        }
    }

    /// ▶️ Advances the current phase with self-managed scratch storage.
    pub fn advance(&mut self, maximum_work: usize) -> Result<bool, &'static str> {
        if maximum_work == 0 { return Err("room frequency response work limit must be positive"); }
        let bytes = self.next_allocation_bytes();
        self.allocate_next(bytes);
        self.advance_admitted(maximum_work)
    }

    /// ⏱️ Advances bounded work using admitted storage and yields when it needs another page.
    pub fn advance_admitted(&mut self, maximum_work: usize) -> Result<bool, &'static str> {
        if maximum_work == 0 { return Err("room frequency response work limit must be positive"); }
        if self.retiring { return Err("room frequency response is retiring"); }
        if let Some(cursor) = &mut self.correlation { return cursor.advance_admitted(maximum_work); }
        let (left, right) = match &mut self.work {
            Work::Impulse { left, right } => (left, right),
            Work::Spectrum(cursor) => {
                let complete = cursor.advance_admitted(maximum_work)?;
                if !complete || !self.measure_correlation { return Ok(complete); }
                let (left, right) = cursor.samples_mut();
                let (left, right) = (std::mem::replace(left, Channel::new(0)), std::mem::replace(right, Channel::new(0)));
                self.correlation = Some(CorrelationCursor::new(left, right, f64::from(SAMPLE_RATE), 0.0)?);
                return Ok(false);
            }
        };

        let limit = maximum_work.min(FRAMES_PER_ADVANCE).min(left.spare()).min(right.spare());
        if limit == 0 { return Ok(false); }
        let mut frames = [[0.0; 2]; FRAMES_PER_ADVANCE];
        let count = self.impulse.as_deref_mut().expect("active room impulse").advance(&mut frames[..limit]);
        for &[left_frame, right_frame] in &frames[..count] {
            left.push(left_frame);
            right.push(right_frame);
        }
        if left.len() == self.frames {
            let left = std::mem::replace(left, Channel::new(0));
            let right = std::mem::replace(right, Channel::new(0));
            self.work = Work::Spectrum(FrequencyResponseCursor::new(left, right, f64::from(SAMPLE_RATE))?);
        }
        Ok(false)
    }

    /// 📏️ Quotes the next retained allocation eligible for release.
    pub fn next_release_bytes(&self) -> usize {
        if self.impulse.is_some() { return Self::initial_capacity_bytes(); }
        let (left, right) = match &self.work {
            Work::Impulse { left, right } => (left, right),
            Work::Spectrum(cursor) => {
                let bytes = cursor.next_release_bytes();
                if bytes != 0 { return bytes; }
                cursor.samples()
            }
        };
        let (left, right) = if let Some(cursor) = &self.correlation {
            let bytes = cursor.next_release_bytes();
            if bytes != 0 { return bytes; }
            cursor.samples()
        } else { (left, right) };
        let bytes = right.next_release_bytes();
        if bytes != 0 { bytes } else { left.next_release_bytes() }
    }

    /// ♻️ Starts retirement and releases at most one previously quoted allocation.
    pub fn release_next(&mut self, maximum_bytes: usize) -> usize {
        self.retiring = true;
        let bytes = self.next_release_bytes();
        if bytes == 0 || bytes > maximum_bytes { return 0; }
        if self.impulse.take().is_some() { return bytes; }
        let (left, right) = match &mut self.work {
            Work::Impulse { left, right } => (left, right),
            Work::Spectrum(cursor) => {
                if cursor.next_release_bytes() != 0 { return cursor.release_next(bytes); }
                cursor.samples_mut()
            }
        };
        let (left, right) = if let Some(cursor) = &mut self.correlation {
            cursor.begin_retirement();
            if cursor.next_release_bytes() != 0 { return cursor.release_next(bytes); }
            cursor.samples_mut()
        } else { (left, right) };
        if right.next_release_bytes() != 0 { right.release_next(bytes) } else { left.release_next(bytes) }
    }

    /// 🧾️ Borrows completed bands for publication without allocating a result.
    pub fn result(&self) -> Option<FrequencyResponseView<'_>> {
        match &self.work {
            Work::Impulse { .. } => None,
            Work::Spectrum(cursor) => cursor.result(),
        }
    }

    /// 📄️ Returns the output once both phases have completed.
    pub fn finish(self) -> Option<FrequencyResponse> {
        match self.work {
            Work::Impulse { .. } => None,
            Work::Spectrum(cursor) => cursor.finish(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{default_scene, frequency_response};

    #[test]
    fn response_matches_analysis_of_the_exact_selected_impulse() {
        let scene = default_scene();
        let options = ImpulseOptions { duration_seconds: 0.1, include_late: true };
        let mut raw = StereoImpulseCursor::new(&scene, "source-1", "receiver-1", &options).unwrap();
        let mut frames = vec![[0.0; 2]; raw.total_frames()];
        assert_eq!(raw.advance(&mut frames), frames.len());
        let (left, right): (Vec<_>, Vec<_>) = frames.into_iter().map(|[left, right]| (left, right)).unzip();
        let expected = frequency_response::analyze(&left, &right, f64::from(SAMPLE_RATE)).unwrap();

        let mut cursor = RoomFrequencyCursor::new(&scene, "source-1", "receiver-1", &options).unwrap();
        assert_eq!(cursor.progress(), RoomFrequencyProgress::Impulse { frames: 0, total: 2400 });
        assert!(cursor.advance(0).is_err());
        let mut needed = RoomFrequencyCursor::initial_capacity_bytes();
        let mut saw_spectrum = false;
        for _ in 0..2048 {
            let quote = cursor.next_allocation_bytes();
            if quote > 0 {
                assert_eq!(cursor.allocate_next(quote - 1), 0);
                assert_eq!(cursor.allocate_next(quote), quote);
                needed += quote;
            }
            if cursor.advance_admitted(FRAMES_PER_ADVANCE).unwrap() { break; }
            if let RoomFrequencyProgress::Spectrum { operations, total } = cursor.progress() {
                saw_spectrum = true;
                assert!(operations <= total);
            }
        }
        assert!(saw_spectrum);
        assert!(matches!(cursor.progress(), RoomFrequencyProgress::Spectrum { operations, total } if operations == total));
        let mut released = 0;
        while cursor.next_release_bytes() > 0 {
            let quote = cursor.next_release_bytes();
            assert_eq!(cursor.release_next(quote - 1), 0);
            assert_eq!(cursor.release_next(quote), quote);
            released += quote;
        }
        assert_eq!(released, needed);
        assert!(cursor.advance(1).is_err());
        assert_eq!(cursor.finish(), Some(expected));
        assert!(RoomFrequencyCursor::new(&scene, "absent", "receiver-1", &options).is_err());
    }

    #[test]
    fn listening_analysis_uses_the_same_impulse_for_spectrum_and_correlation() {
        let scene = default_scene();
        let options = ImpulseOptions { duration_seconds: 0.1, include_late: true };
        let mut raw = StereoImpulseCursor::new(&scene, "source-1", "receiver-1", &options).unwrap();
        let mut frames = vec![[0.0; 2]; raw.total_frames()];
        assert_eq!(raw.advance(&mut frames), frames.len());
        let (left, right): (Vec<_>, Vec<_>) = frames.into_iter().map(|[left, right]| (left, right)).unzip();
        let spectrum = frequency_response::analyze(&left, &right, f64::from(SAMPLE_RATE)).unwrap();
        let correlation = crate::binaural_correlation::analyze(&left, &right, f64::from(SAMPLE_RATE), 0.0).unwrap();
        let mut cursor = RoomFrequencyCursor::new(&scene, "source-1", "receiver-1", &options).unwrap().with_correlation();
        let mut admitted = RoomFrequencyCursor::initial_capacity_bytes();
        loop {
            let quote = cursor.next_allocation_bytes();
            admitted += cursor.allocate_next(quote);
            if cursor.advance_admitted(769).unwrap() { break; }
        }
        let result = cursor.correlation_result().unwrap();
        assert_eq!(result.bands, correlation.bands);
        assert_eq!(result.onset_seconds, correlation.onset_seconds);
        assert_eq!(result.duration_seconds, correlation.duration_seconds);
        assert_eq!(cursor.result().unwrap().bands, spectrum.bands);
        assert!(matches!(cursor.progress(), RoomFrequencyProgress::Correlation { operations, total } if operations == total));
        let mut released = 0;
        while cursor.next_release_bytes() > 0 {
            let quote = cursor.next_release_bytes();
            assert_eq!(cursor.release_next(quote - 1), 0);
            released += cursor.release_next(quote);
        }
        assert_eq!(admitted, released);
        assert!(cursor.advance(1).is_err());
    }

    #[test]
    fn cancellation_releases_partial_input_and_prevents_further_work() {
        let scene = default_scene();
        let mut cursor = RoomFrequencyCursor::new(&scene, "source-1", "receiver-1", &ImpulseOptions::default()).unwrap();
        let quote = cursor.next_allocation_bytes();
        assert_eq!(cursor.allocate_next(quote), quote);
        let mut released = 0;
        while cursor.next_release_bytes() > 0 {
            let bytes = cursor.next_release_bytes();
            assert_eq!(cursor.release_next(bytes), bytes);
            released += bytes;
        }
        assert_eq!(released, RoomFrequencyCursor::initial_capacity_bytes() + quote);
        assert!(cursor.advance(1).is_err());
        assert!(cursor.finish().is_none());
    }
}
