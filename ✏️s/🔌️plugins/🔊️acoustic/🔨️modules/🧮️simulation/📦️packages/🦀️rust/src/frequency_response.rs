//! 📈️ One-sixth-octave frequency-response estimates from stereo impulse samples.

#[path = "analysis_buffer.rs"]
pub(crate) mod analysis_buffer;

use self::analysis_buffer::AnalysisBuffer;

use std::f64::consts::PI;

/// 📊️ One sixth-octave band's mean positive-bin power in decibels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrequencyBand {
    pub frequency_hz: f64,
    pub left_db: Option<f64>,
    pub right_db: Option<f64>,
}

/// 📈️ Stereo response relative to an impulse of unit amplitude.
#[derive(Clone, Debug, PartialEq)]
pub struct FrequencyResponse {
    pub sample_rate: f64,
    pub resolution_hz: f64,
    pub bands: Vec<FrequencyBand>,
}

/// 📉️ A borrowed frequency-response result for bounded publication.
#[derive(Clone, Copy)]
pub struct FrequencyResponseView<'a> {
    pub sample_rate: f64,
    pub resolution_hz: f64,
    pub bands: &'a [FrequencyBand],
}

impl FrequencyResponse {
    /// 📑️ Borrows the modeled levels without copying the bands.
    pub fn view(&self) -> FrequencyResponseView<'_> {
        FrequencyResponseView { sample_rate: self.sample_rate, resolution_hz: self.resolution_hz, bands: &self.bands }
    }
}

const MAX_SAMPLES: usize = 524_288;
const BAND_COUNT: usize = 55;
const SPECTRUM_PAGE: usize = 256;

/// 🎙️ A stable, ordinal-addressable impulse channel.
pub trait FrequencySamples {
    fn frame_count(&self) -> usize;
    fn sample_at(&self, index: usize) -> f64;
}

impl<T: AsRef<[f64]>> FrequencySamples for T {
    fn frame_count(&self) -> usize { self.as_ref().len() }
    fn sample_at(&self, index: usize) -> f64 { self.as_ref()[index] }
}

/// 📐️ Maximum work units performed by one frequency-response advance.
pub const MAX_RESPONSE_WORK_PER_ADVANCE: usize = 4096;

#[derive(Clone, Copy, Default)]
struct Complex { real: f64, imaginary: f64 }

#[derive(Clone, Copy)]
struct Butterfly {
    width: usize,
    start: usize,
    offset: usize,
    step_real: f64,
    step_imaginary: f64,
    real: f64,
    imaginary: f64,
}

impl Butterfly {
    fn new(width: usize) -> Self {
        let (step_imaginary, step_real) = (-2.0 * PI / width as f64).sin_cos();
        Self { width, start: 0, offset: 0, step_real, step_imaginary, real: 1.0, imaginary: 0.0 }
    }

    fn advance(&mut self, values: &mut AnalysisBuffer<Complex, SPECTRUM_PAGE>) {
        let left_index = self.start + self.offset;
        let right_index = left_index + self.width / 2;
        let left = values[left_index];
        let right = values[right_index];
        let real = right.real * self.real - right.imaginary * self.imaginary;
        let imaginary = right.real * self.imaginary + right.imaginary * self.real;
        values[left_index] = Complex { real: left.real + real, imaginary: left.imaginary + imaginary };
        values[right_index] = Complex { real: left.real - real, imaginary: left.imaginary - imaginary };

        self.offset += 1;
        if self.offset == self.width / 2 {
            self.start += self.width;
            self.offset = 0;
            self.real = 1.0;
            self.imaginary = 0.0;
        } else {
            let real = self.real * self.step_real - self.imaginary * self.step_imaginary;
            self.imaginary = self.real * self.step_imaginary + self.imaginary * self.step_real;
            self.real = real;
        }
    }
}

fn first_bin_at_or_above(frequency: f64, resolution: f64, end: usize) -> usize {
    let (mut low, mut high) = (1, end);
    while low < high {
        let middle = low + (high - low) / 2;
        if middle as f64 * resolution < frequency { low = middle + 1; } else { high = middle; }
    }
    low
}

#[derive(Clone, Copy)]
enum Phase {
    Scan(usize),
    Seed(usize),
    Reorder { index: usize, reversed: usize },
    Transform(Butterfly),
    BandPeak { band: usize, bin: usize, scale: f64 },
    BandPower { band: usize, bin: usize, scale: f64, sum: f64 },
    Finished,
}

/// ⏱️ Drives a stereo FFT in bounded work units with one reused spectrum buffer.
pub struct FrequencyResponseCursor<L, R> {
    left: L,
    right: R,
    size: usize,
    side: usize,
    peak: [f64; 2],
    phase: Phase,
    completed: usize,
    channel_work: usize,
    total: usize,
    values: AnalysisBuffer<Complex, SPECTRUM_PAGE>,
    ranges: [(usize, usize); BAND_COUNT],
    bands: [FrequencyBand; BAND_COUNT],
    band_count: usize,
    sample_rate: f64,
    resolution_hz: f64,
}

impl<L: FrequencySamples, R: FrequencySamples> FrequencyResponseCursor<L, R> {
    /// 🔎️ Checks shape and rate before any per-sample work.
    pub fn new(left: L, right: R, sample_rate: f64) -> Result<Self, &'static str> {
        if !(8000.0..=192000.0).contains(&sample_rate) { return Err("sample rate must be finite and between 8000 and 192000 Hz"); }
        let frames = left.frame_count();
        if !(2..=MAX_SAMPLES).contains(&frames) || frames != right.frame_count() { return Err("stereo channels must have the same length between 2 and 524288"); }
        let size = frames.next_power_of_two();
        let resolution = sample_rate / size as f64;
        let half_band = 2.0_f64.powf(1.0 / 12.0);
        let mut bands = [FrequencyBand::default(); BAND_COUNT];
        let mut ranges = [(0, 0); BAND_COUNT];
        let mut band_count = 0;
        for exponent in -30..=24 {
            let frequency = 1000.0 * 2.0_f64.powf(exponent as f64 / 6.0);
            let lower = frequency / half_band;
            if lower > sample_rate / 2.0 { continue; }
            let end = size / 2 + 1;
            let start = first_bin_at_or_above(lower, resolution, end);
            let stop = first_bin_at_or_above(frequency * half_band, resolution, end);
            ranges[band_count] = (start, stop);
            bands[band_count].frequency_hz = frequency;
            band_count += 1;
        }
        let band_work: usize = ranges[..band_count].iter().map(|&(start, stop)| 1 + 2 * (stop - start)).sum();
        let channel_work = size + size - 1 + size / 2 * size.ilog2() as usize + band_work;
        Ok(Self {
            left, right, size, side: 0, peak: [0.0; 2], phase: Phase::Scan(0), completed: 0, channel_work,
            total: frames + 2 * channel_work, values: AnalysisBuffer::new(size), ranges, bands, band_count,
            sample_rate, resolution_hz: resolution,
        })
    }

    /// 📊️ Returns completed and total work estimates. Silent inputs skip unnecessary work.
    pub fn progress(&self) -> (usize, usize) { (self.completed, self.total) }

    /// ▶️ Advances the response with self-managed scratch storage.
    pub fn advance(&mut self, maximum_work: usize) -> Result<bool, &'static str> {
        self.run(maximum_work, true)
    }

    pub(crate) fn advance_admitted(&mut self, maximum_work: usize) -> Result<bool, &'static str> {
        self.run(maximum_work, false)
    }

    pub(crate) fn next_allocation_bytes(&self) -> usize {
        if matches!(self.phase, Phase::Seed(_)) { self.values.next_allocation_bytes() } else { 0 }
    }

    pub(crate) fn allocate_next(&mut self, maximum_bytes: usize) -> usize {
        if self.next_allocation_bytes() == 0 { return 0; }
        self.values.allocate_next(maximum_bytes)
    }

    pub(crate) fn next_release_bytes(&self) -> usize { self.values.next_release_bytes() }

    pub(crate) fn release_next(&mut self, maximum_bytes: usize) -> usize { self.values.release_next(maximum_bytes) }

    pub(crate) fn samples(&self) -> (&L, &R) { (&self.left, &self.right) }

    pub(crate) fn samples_mut(&mut self) -> (&mut L, &mut R) { (&mut self.left, &mut self.right) }

    fn run(&mut self, maximum_work: usize, allow_growth: bool) -> Result<bool, &'static str> {
        if maximum_work == 0 { return Err("frequency response work limit must be positive"); }
        for _ in 0..maximum_work.min(MAX_RESPONSE_WORK_PER_ADVANCE) {
            if matches!(self.phase, Phase::Finished) { break; }
            while self.next_allocation_bytes() != 0 {
                if !allow_growth { return Ok(false); }
                self.allocate_next(self.next_allocation_bytes());
            }
            self.completed += 1;
            if let Err(error) = self.step() {
                self.completed -= 1;
                return Err(error);
            }
        }
        Ok(matches!(self.phase, Phase::Finished))
    }

    pub(crate) fn result(&self) -> Option<FrequencyResponseView<'_>> {
        matches!(self.phase, Phase::Finished).then_some(FrequencyResponseView {
            sample_rate: self.sample_rate, resolution_hz: self.resolution_hz, bands: &self.bands[..self.band_count],
        })
    }

    /// 📈️ Returns the full result only after both channels are complete.
    pub fn finish(self) -> Option<FrequencyResponse> {
        matches!(self.phase, Phase::Finished).then(|| FrequencyResponse {
            sample_rate: self.sample_rate,
            resolution_hz: self.resolution_hz,
            bands: self.bands[..self.band_count].to_vec(),
        })
    }

    fn start_channel(&mut self) {
        self.values.clear();
        while self.side < 2 && self.peak[self.side] == 0.0 { self.side += 1; }
        self.completed = self.left.frame_count() + self.side * self.channel_work;
        self.phase = if self.side == 2 { Phase::Finished } else { Phase::Seed(0) };
    }

    fn start_band(&mut self, band: usize) {
        if band < self.band_count {
            self.phase = Phase::BandPeak { band, bin: self.ranges[band].0, scale: 0.0 };
        } else {
            self.side += 1;
            self.start_channel();
        }
    }

    fn step(&mut self) -> Result<(), &'static str> {
        match self.phase {
            Phase::Scan(index) => {
                let samples = [self.left.sample_at(index), self.right.sample_at(index)];
                if samples.iter().any(|value| !value.is_finite()) { return Err("impulse samples must be finite"); }
                for (peak, sample) in self.peak.iter_mut().zip(samples) { *peak = peak.max(sample.abs()); }
                if index + 1 == self.left.frame_count() {
                    self.start_channel();
                } else {
                    self.phase = Phase::Scan(index + 1);
                }
            }
            Phase::Seed(index) => {
                let sample = if index >= self.left.frame_count() { 0.0 } else if self.side == 0 { self.left.sample_at(index) } else { self.right.sample_at(index) };
                let real = sample / self.peak[self.side];
                self.values.push(Complex { real, imaginary: 0.0 });
                self.phase = if index + 1 == self.size { Phase::Reorder { index: 1, reversed: 0 } } else { Phase::Seed(index + 1) };
            }
            Phase::Reorder { index, mut reversed } => {
                let mut bit = self.size >> 1;
                while reversed & bit != 0 { reversed ^= bit; bit >>= 1; }
                reversed ^= bit;
                if index < reversed { self.values.swap(index, reversed); }
                self.phase = if index + 1 == self.size { Phase::Transform(Butterfly::new(2)) } else { Phase::Reorder { index: index + 1, reversed } };
            }
            Phase::Transform(mut pass) => {
                pass.advance(&mut self.values);
                if pass.start < self.size {
                    self.phase = Phase::Transform(pass);
                } else if pass.width < self.size {
                    self.phase = Phase::Transform(Butterfly::new(pass.width * 2));
                } else {
                    self.start_band(0);
                }
            }
            Phase::BandPeak { band, bin, scale } => {
                let (start, stop) = self.ranges[band];
                if bin < stop {
                    let value = self.values[bin];
                    self.phase = Phase::BandPeak { band, bin: bin + 1, scale: scale.max(value.real.hypot(value.imaginary)) };
                } else if scale > 0.0 {
                    self.phase = Phase::BandPower { band, bin: start, scale, sum: 0.0 };
                } else {
                    self.start_band(band + 1);
                }
            }
            Phase::BandPower { band, bin, scale, sum } => {
                let (start, stop) = self.ranges[band];
                let value = self.values[bin];
                let magnitude = value.real.hypot(value.imaginary) / scale;
                let sum = sum + magnitude * magnitude;
                if bin + 1 < stop {
                    self.phase = Phase::BandPower { band, bin: bin + 1, scale, sum };
                } else {
                    let level = 10.0 * (sum.log10() - ((stop - start) as f64).log10()) + 20.0 * scale.log10() + 20.0 * self.peak[self.side].log10();
                    let row = &mut self.bands[band];
                    if self.side == 0 { row.left_db = Some(level); } else { row.right_db = Some(level); }
                    self.start_band(band + 1);
                }
            }
            Phase::Finished => {}
        }
        Ok(())
    }
}

/// 🎛️ Analyzes equal stereo channels at 8–192 kHz using an unnormalized, zero-padded FFT.
/// Empty or zero-power bands are absent values; DC is excluded and Nyquist is included.
pub fn analyze(left: &[f64], right: &[f64], sample_rate: f64) -> Result<FrequencyResponse, &'static str> {
    let mut cursor = FrequencyResponseCursor::new(left, right, sample_rate)?;
    while !cursor.advance(MAX_RESPONSE_WORK_PER_ADVANCE)? {}
    Ok(cursor.finish().expect("completed response"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn close(actual:f64, expected:f64, tolerance:f64) {
        assert!((actual-expected).abs() <= tolerance, "{actual} != {expected}");
    }

    #[test]
    fn unit_impulses_are_flat_at_zero_db_and_silence_is_null() {
        let response=analyze(&[1.0,0.0], &[0.5,0.0], 8000.0).unwrap();
        assert_eq!(response.sample_rate,8000.0);
        assert_eq!(response.resolution_hz,4000.0);
        assert!(response.bands.iter().all(|band| band.frequency_hz/2_f64.powf(1.0/12.0)<=4000.0));
        let present:Vec<_>=response.bands.iter().filter(|band| band.left_db.is_some()).collect();
        assert_eq!(present.len(),1);
        close(present[0].left_db.unwrap(),0.0,1e-12);
        close(present[0].right_db.unwrap(),20.0*0.5_f64.log10(),1e-12);
        assert!(response.bands.iter().any(|band| band.left_db.is_none()));
        let silent=analyze(&[0.0,0.0], &[0.0,0.0], 48000.0).unwrap();
        assert!(silent.bands.iter().all(|band| band.left_db.is_none() && band.right_db.is_none()));
    }

    #[test]
    fn bins_match_an_independent_direct_dft_with_zero_padding() {
        let left=[0.7,-0.2,0.4,0.1,-0.6,0.25,0.05];
        let right=[-0.1,0.3,0.0,0.2,0.6,-0.4,0.5];
        let sample_rate=8000.0;
        let response=analyze(&left,&right,sample_rate).unwrap();
        let size=8;
        let resolution=sample_rate/size as f64;
        for band in &response.bands {
            let low=band.frequency_hz/2_f64.powf(1.0/12.0);
            let high=band.frequency_hz*2_f64.powf(1.0/12.0);
            let expected=|samples:&[f64]| {
                let powers:Vec<f64>=(1..=size/2).filter(|&k| {
                    let hz=k as f64*resolution; hz>=low && hz<high
                }).map(|k| {
                    let (mut real,mut imaginary)=(0.0,0.0);
                    for (n,&sample) in samples.iter().enumerate() {
                        let phase=-2.0*PI*(k*n) as f64/size as f64;
                        real+=sample*phase.cos(); imaginary+=sample*phase.sin();
                    }
                    real*real+imaginary*imaginary
                }).collect();
                if powers.is_empty() { None } else {
                    let power=powers.iter().sum::<f64>()/powers.len() as f64;
                    (power>0.0).then(||10.0*power.log10())
                }
            };
            for (actual,reference) in [(band.left_db,expected(&left)),(band.right_db,expected(&right))] {
                match (actual,reference) {
                    (Some(a),Some(b)) => close(a,b,1e-10),
                    (None,None) => {},
                    other => panic!("band mismatch {other:?}"),
                }
            }
        }
        close(response.resolution_hz,1000.0,0.0);
    }

    #[test]
    fn faint_bins_do_not_underflow_when_power_is_squared() {
        let response = analyze(&[1.0, 1e-200, 1.0, -1e-200], &[1.0, 1e-200, 1.0, -1e-200], 8000.0).unwrap();
        let band = response.bands.iter().find(|band| band.frequency_hz / 2_f64.powf(1.0 / 12.0) <= 2000.0 && 2000.0 < band.frequency_hz * 2_f64.powf(1.0 / 12.0)).unwrap();
        close(band.left_db.unwrap(), 20.0 * 2e-200_f64.log10(), 1e-9);
    }

    #[test]
    fn extreme_finite_samples_and_invalid_inputs_are_handled() {
        for scale in [f64::MAX, f64::MIN_POSITIVE, f64::from_bits(1)] {
            let response=analyze(&[scale,0.0], &[scale,0.0], 8000.0).unwrap();
            let band=response.bands.iter().find(|band| band.left_db.is_some()).unwrap();
            close(band.left_db.unwrap(),20.0*scale.log10(),1e-10);
        }
        assert!(analyze(&[],&[],48000.0).is_err());
        assert!(analyze(&[1.0],&[1.0],48000.0).is_err());
        assert!(analyze(&[1.0,0.0],&[1.0],48000.0).is_err());
        assert!(analyze(&[f64::NAN,0.0],&[0.0,0.0],48000.0).is_err());
        assert!(analyze(&[0.0,0.0],&[f64::INFINITY,0.0],48000.0).is_err());
        for rate in [f64::NAN,f64::INFINITY,7999.0,192001.0] { assert!(analyze(&[0.0,0.0],&[0.0,0.0],rate).is_err()); }
        let oversized=vec![0.0;524289];
        assert!(analyze(&oversized,&oversized,48000.0).is_err());
    }

    #[test]
    fn allocation_boundaries_and_silent_channels_preserve_progress() {
        let silent = [0.0, 0.0];
        let impulse = [1.0, 0.0];
        for (left, right) in [(&silent, &silent), (&silent, &impulse), (&impulse, &silent)] {
            let mut cursor = FrequencyResponseCursor::new(left, right, 8000.0).unwrap();
            let mut previous = 0;
            loop {
                let done = cursor.advance(1).unwrap();
                let (completed, total) = cursor.progress();
                assert!(completed > previous && completed <= total);
                previous = completed;
                if done { assert_eq!(completed, total); break; }
            }
        }
        let mut cursor = FrequencyResponseCursor::new(&impulse, &impulse, 8000.0).unwrap();
        assert!(!cursor.advance_admitted(2).unwrap());
        let scanned = cursor.progress();
        for _ in 0..2 {
            assert!(!cursor.advance_admitted(1).unwrap());
            assert_eq!(cursor.progress(), scanned);
            let bytes = cursor.next_allocation_bytes();
            assert!(bytes > 0);
            assert_eq!(cursor.allocate_next(bytes), bytes);
        }
        assert!(!cursor.advance_admitted(1).unwrap());
        assert_eq!(cursor.progress().0, scanned.0 + 1);
    }

    #[test]
    fn bounded_cursor_checks_samples_and_works_with_owned_and_borrowed_channels() {
        let left = (0..1000).map(|i| ((i * 37 % 101) as f64 - 50.0) / 53.0).collect::<Vec<_>>();
        let right = (0..1000).map(|i| ((i * 29 % 97) as f64 - 48.0) / 51.0).collect::<Vec<_>>();
        let expected = analyze(&left, &right, 48000.0).unwrap();
        for limit in [1, 23, usize::MAX] {
            let mut cursor = FrequencyResponseCursor::new(left.clone(), right.clone(), 48000.0).unwrap();
            let mut completed = 0;
            assert!(cursor.advance(0).is_err());
            loop {
                let done = cursor.advance(limit).unwrap();
                let (current, total) = cursor.progress();
                assert!(current > completed && current <= total);
                completed = current;
                if done { assert_eq!(current, total); break; }
            }
            assert!(cursor.advance(limit).unwrap());
            assert_eq!(cursor.finish(), Some(expected.clone()));
        }
        let silent = [0.0, 0.0];
        let mut refused = FrequencyResponseCursor::new(&silent, &[1.0, f64::NAN], 8000.0).unwrap();
        assert_eq!(refused.advance(1), Ok(false));
        assert_eq!(refused.advance(1), Err("impulse samples must be finite"));
        let last = refused.progress();
        assert_eq!(refused.advance(5), Err("impulse samples must be finite"));
        assert_eq!(refused.progress(), last);
        assert!(refused.finish().is_none());
        let right_only = analyze(&silent, &[1.0, -1.0], 8000.0).unwrap();
        assert!(right_only.bands.iter().all(|band| band.left_db.is_none()));
        assert!((right_only.bands.last().unwrap().right_db.unwrap() - 20.0 * 2.0_f64.log10()).abs() < 1e-12);
        let mut cancelled = FrequencyResponseCursor::new(&left, &right, 48000.0).unwrap();
        assert!(!cancelled.advance(3).unwrap());
        assert!(cancelled.finish().is_none());
    }
}
