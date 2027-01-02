//! 🎧️ Bounded stereo approximation of a modeled room impulse response.

use crate::{validate_scene, Scene};

pub const SAMPLE_RATE: u32 = 24_000;
const HEAD_RADIUS: f64 = 0.0875;
const MAX_DURATION: f64 = 4.0;
const DIFFUSE_FADE_FRAMES: usize = SAMPLE_RATE as usize / 50;
const DIFFUSE_RANDOM_STRIDE: usize = 2 * (MAX_DURATION * SAMPLE_RATE as f64) as usize;

/// 🎚️ Sets the bounded preview length and diffuse-tail inclusion.
#[derive(Clone, Copy, Debug)]
pub struct ImpulseOptions { pub duration_seconds: f64, pub include_late: bool }
impl Default for ImpulseOptions {
    fn default() -> Self { Self { duration_seconds:2.0, include_late:true } }
}

/// 🎛️ Selects room acoustics, the direct arrival, or an unfiltered centered signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpulseMode { Room, Direct, Dry }

/// 🌱️ A compact, snapshot-independent source and listener for the impulse engine.
pub struct ImpulsePairSeed {
    pub room: crate::Room,
    pub source_position: crate::Position,
    pub source_power: f64,
    pub source_heading: f64,
    pub source_directivity: crate::Directivity,
    pub receiver_position: crate::Position,
    pub receiver_heading: f64,
}

/// 🎧️ Renders an approximate head-shadow stereo impulse response as PCM16 WAV.
/// The result uses 24 kHz samples and relative arrival times, with ear offsets from
/// a simple head model. Duration must be 0.1–4 seconds.
pub fn render_wav(scene: &Scene, source_id: &str, receiver_id: &str, options: &ImpulseOptions) -> Result<Vec<u8>, Vec<String>> {
    let mut cursor = ImpulseCursor::new(scene, source_id, receiver_id, options)?;
    let mut wav = Vec::with_capacity(cursor.total_bytes());
    let mut buffer = [0_u8; MAX_STEP_BYTES];
    loop {
        let progress = cursor.step_into(MAX_STEP_FRAMES, &mut buffer).expect("positive limits");
        wav.extend_from_slice(&buffer[..progress.bytes_written]);
        if progress.finished { return Ok(wav); }
    }
}

const MAX_STEP_FRAMES: usize = 4096;
const MAX_STEP_BYTES: usize = 16384;
const MAX_EVENTS: usize = 4*(1+6+30);

#[derive(Clone, Copy)]
struct Event { frame: usize, channel: usize, bands: [f64;6] }
#[derive(Clone, Copy)]
struct TailCursor { start: usize, random: u32, amplitude: f64, decay: f64, filters: [OctaveFilter;2] }
#[derive(Clone, Copy)]
struct OctaveFilter { b: f64, a1: f64, a2: f64, x2: f64, x1: f64, y1: f64, y2: f64 }
impl OctaveFilter {
    fn new(band: usize) -> Self {
        let omega = 2.0 * std::f64::consts::PI * crate::OCTAVE_BANDS[band] as f64 / SAMPLE_RATE as f64;
        let alpha = omega.sin() / (2.0 * 2.0_f64.sqrt());
        let b = alpha / (1.0 + alpha);
        Self { b, a1:-2.0 * omega.cos() / (1.0 + alpha), a2:(1.0 - alpha) / (1.0 + alpha), x2:0.0, x1:0.0, y1:0.0, y2:0.0 }
    }
    fn process(&mut self, input: f64) -> f64 {
        let output = self.b * (input-self.x2) - self.a1*self.y1 - self.a2*self.y2;
        self.x2 = self.x1; self.x1 = input; self.y2 = self.y1; self.y1 = output; output
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Phase { Peak, Output, Finished }

/// 📦️ A bounded piece of WAV output and the frame work performed to produce it.
pub struct ImpulseChunk { pub bytes: Vec<u8>, pub frames_processed: usize, pub finished: bool }

/// 📏️ Work and bytes completed by a caller-buffer rendering step.
pub struct ImpulseProgress { pub bytes_written: usize, pub frames_processed: usize, pub finished: bool }

/// ⏱️ Incrementally renders the same WAV as render_wav without full-length sample buffers.
pub struct ImpulseCursor {
    mode: ImpulseMode, frames: usize, events: [Event;MAX_EVENTS], event_count: usize, initial_tails: [Option<TailCursor>;6], tails: [Option<TailCursor>;6],
    phase: Phase, frame: usize, event_index: usize, peak: f64, scale: f64, filters: [[OctaveFilter;6];2],
    header: [u8;44], header_index: usize, pending: [u8;4], pending_index: usize,
}

fn next_random(mut value: u32) -> u32 { value ^= value << 13; value ^= value >> 17; value ^= value << 5; value }
fn apply_transform(matrix: &[u32;32], mut value: u32) -> u32 {
    let mut result = 0;
    while value != 0 { let bit = value.trailing_zeros() as usize; result ^= matrix[bit]; value &= value-1; }
    result
}
fn skip_random(mut value: u32, mut count: usize) -> u32 {
    let mut matrix = std::array::from_fn(|i| next_random(1_u32 << i));
    while count != 0 {
        if count & 1 != 0 { value = apply_transform(&matrix,value); }
        matrix = std::array::from_fn(|i| apply_transform(&matrix,matrix[i]));
        count >>= 1;
    }
    value
}

impl ImpulseCursor {
    /// 🌱️ Validates the scene and prepares bounded geometry for the selected pair.
    pub fn new(scene: &Scene, source_id: &str, receiver_id: &str, options: &ImpulseOptions) -> Result<Self, Vec<String>> {
        Self::new_mode(scene, source_id, receiver_id, options, ImpulseMode::Room)
    }

    /// 🎛️ Validates the scene and prepares the selected listening mode.
    pub fn new_mode(scene: &Scene, source_id: &str, receiver_id: &str, options: &ImpulseOptions, mode: ImpulseMode) -> Result<Self, Vec<String>> {
        if !(0.1..=MAX_DURATION).contains(&options.duration_seconds) { return Err(vec!["invalid impulse duration".into()]); }
        let errors = validate_scene(scene); if !errors.is_empty() { return Err(errors); }
        let source = scene.sources.iter().find(|source| source.id == source_id).ok_or_else(|| vec!["source not found".to_string()])?;
        let receiver = scene.receivers.iter().find(|receiver| receiver.id == receiver_id).ok_or_else(|| vec!["receiver not found".to_string()])?;
        let seed = ImpulsePairSeed { room: scene.room.clone(), source_position: source.position, source_power: source.power, source_heading: source.heading, source_directivity: source.directivity, receiver_position: receiver.position, receiver_heading: receiver.heading };
        Self::from_pair_mode(&seed, options, mode).map_err(|error| vec![error.into()])
    }

    /// 🎚️ Builds a WAV impulse cursor directly from a bounded source and listener.
    pub fn from_pair_mode(seed: &ImpulsePairSeed, options: &ImpulseOptions, mode: ImpulseMode) -> Result<Self, &'static str> {
        if !(0.1..=MAX_DURATION).contains(&options.duration_seconds) { return Err("invalid impulse duration"); }
        let room = &seed.room;
        let mut error = None; super::room_errors(room, |message| { if error.is_none() { error = Some(message); } });
        if let Some(error) = error { return Err(error); }
        let acoustics = super::room_acoustics(room).expect("validated room");
        let dimensions = [room.width, room.depth, room.height];
        if !super::position_inside(seed.source_position, dimensions) || !(0.01..=100.0).contains(&seed.source_power) || !(-180.0..=180.0).contains(&seed.source_heading) { return Err("invalid source"); }
        if !super::position_inside(seed.receiver_position, dimensions) || !(-180.0..=180.0).contains(&seed.receiver_heading) { return Err("invalid receiver"); }
        if seed.source_position == seed.receiver_position { return Err("source and receiver must occupy different positions"); }
        let frames = (options.duration_seconds*SAMPLE_RATE as f64).round() as usize;
        let mut events = [Event { frame:0, channel:0, bands:[0.0;6] };MAX_EVENTS];
        if mode == ImpulseMode::Dry { return Ok(Self::prepared(mode, frames, events, 0, [None;6])); }
        let speed = acoustics.speed_of_sound;
        let attenuation = std::array::from_fn(|i| acoustics.bands[i].air_attenuation_db_per_meter);
        let radiator = super::Radiator { position: seed.source_position, power: seed.source_power, aim: super::heading_aim(seed.source_heading), pattern: seed.source_directivity };
        let direct = super::path(radiator, seed.receiver_position, seed.source_position, seed.receiver_position, [1.0;6], speed, attenuation).expect("distinct positions");
        let direct_delay = direct.delay;
        let mut reflections: [Option<(super::Path, [&str;2], usize)>;36] = std::array::from_fn(|_| None);
        let mut reflection_count = 0;
        if mode == ImpulseMode::Room {
            super::for_each_reflection(room, radiator, seed.receiver_position, speed, attenuation, true, |path, _, boundaries| {
                let mut names = ["";2]; names[..boundaries.len()].copy_from_slice(boundaries);
                let mut index = reflection_count; reflection_count += 1;
                while index > 0 {
                    let (previous, previous_names, length) = reflections[index-1].as_ref().unwrap();
                    if previous.delay.total_cmp(&path.delay).then_with(|| previous_names[..*length].cmp(boundaries)).is_le() { break; }
                    reflections.swap(index-1, index); index -= 1;
                }
                reflections[index] = Some((path, names, boundaries.len()));
            });
        }
        let (sin,cos) = seed.receiver_heading.to_radians().sin_cos();
        let mut event_count = 0;
        let mut add = |time: f64, bands: [f64;6], channel: usize| {
            if !time.is_finite() || time < 0.0 { return; }
            let at = time*SAMPLE_RATE as f64; let frame = at.floor() as usize;
            if frame >= frames { return; }
            let fraction = at-frame as f64;
            events[event_count] = Event { frame, channel, bands:bands.map(|v| v*(1.0-fraction)) }; event_count += 1;
            if frame+1 < frames { events[event_count] = Event { frame:frame+1, channel, bands:bands.map(|v| v*fraction) }; event_count += 1; }
        };
        for path in std::iter::once(&direct).chain(reflections[..reflection_count].iter().map(|p| &p.as_ref().unwrap().0)) {
            if !path.energy.is_finite() || path.energy <= 0.0 { continue; }
            let lateral = (path.direction.x*cos-path.direction.y*sin).clamp(-1.0,1.0);
            let base = (path.delay-direct_delay).max(0.0); let bands = path.bands.map(|v| v.max(0.0).sqrt());
            add(base+HEAD_RADIUS*(1.0+lateral)/speed,bands.map(|v| v*(1.0-0.5*lateral.max(0.0))),0);
            add(base+HEAD_RADIUS*(1.0-lateral)/speed,bands.map(|v| v*(1.0-0.5*(-lateral).max(0.0))),1);
        }
        for i in 1..event_count {
            let event = events[i]; let mut j = i;
            while j > 0 && events[j-1].frame > event.frame { events[j] = events[j-1]; j -= 1; }
            events[j] = event;
        }
        let mut tails = [None;6];
        if options.include_late && mode == ImpulseMode::Room {
            for (i,band) in acoustics.bands.iter().enumerate() {
                let Some(rt60) = band.rt60 else { continue };
                let energy = super::diffuse_energy(band, acoustics.volume, acoustics.surface_area, seed.source_power);
                if !(rt60.is_finite() && rt60 > 0.0 && energy.is_finite() && energy > 0.0) { continue; }
                let start = ((direct_delay+0.08-direct_delay+HEAD_RADIUS/speed).max(0.0)*SAMPLE_RATE as f64).ceil() as usize;
                if start >= frames { continue; }
                let lambda = 1e6_f64.ln()/rt60; let decay = (-lambda/(2.0*SAMPLE_RATE as f64)).exp();
                let amplitude = (energy*(-(-lambda/SAMPLE_RATE as f64).exp_m1())/6.0).sqrt();
                let filter = OctaveFilter::new(i);
                let random = skip_random(0x9e3779b9, i * DIFFUSE_RANDOM_STRIDE);
                tails[i] = Some(TailCursor { start, random, amplitude:amplitude/filter.b.sqrt(), decay, filters:[filter;2] });
            }
        }
        Ok(Self::prepared(mode, frames, events, event_count, tails))
    }

    fn prepared(mode: ImpulseMode, frames: usize, events: [Event; MAX_EVENTS], event_count: usize, tails: [Option<TailCursor>; 6]) -> Self {
        let bytes = frames*4; let mut header = [0_u8;44];
        header[0..4].copy_from_slice(b"RIFF"); header[4..8].copy_from_slice(&((36+bytes) as u32).to_le_bytes());
        header[8..16].copy_from_slice(b"WAVEfmt "); header[16..20].copy_from_slice(&16_u32.to_le_bytes());
        header[20..22].copy_from_slice(&1_u16.to_le_bytes()); header[22..24].copy_from_slice(&2_u16.to_le_bytes());
        header[24..28].copy_from_slice(&SAMPLE_RATE.to_le_bytes()); header[28..32].copy_from_slice(&(SAMPLE_RATE*4).to_le_bytes());
        header[32..34].copy_from_slice(&4_u16.to_le_bytes()); header[34..36].copy_from_slice(&16_u16.to_le_bytes());
        header[36..40].copy_from_slice(b"data"); header[40..44].copy_from_slice(&(bytes as u32).to_le_bytes());
        let (phase, scale) = if mode == ImpulseMode::Dry { (Phase::Output, 0.98) } else { (Phase::Peak, 1.0) };
        Self { mode, frames, events, event_count, initial_tails:tails, tails, phase, frame:0, event_index:0, peak:0.0, scale, filters:std::array::from_fn(|_| std::array::from_fn(OctaveFilter::new)), header, header_index:0, pending:[0;4], pending_index:4 }
    }

    fn sample(&mut self) -> [f64;2] {
        if self.mode == ImpulseMode::Dry {
            let value = if self.frame == 0 { 1.0 } else { 0.0 };
            self.frame += 1;
            return [value;2];
        }
        let mut result = [0.0,0.0]; let mut inputs = [[0.0;6];2];
        while self.event_index < self.event_count && self.events[self.event_index].frame == self.frame {
            let event = self.events[self.event_index]; for i in 0..6 { inputs[event.channel][i] += event.bands[i]; } self.event_index += 1;
        }
        for channel in 0..2 { for band in 0..6 { result[channel] += self.filters[channel][band].process(inputs[channel][band]); } }
        let remaining = ((self.frames - self.frame - 1) as f64 / DIFFUSE_FADE_FRAMES as f64).min(1.0);
        let fade = remaining * remaining * (3.0 - 2.0 * remaining);
        for tail in self.tails.iter_mut().flatten() {
            if self.frame < tail.start { continue; }
            for channel in 0..2 { tail.random = next_random(tail.random); let noise = if tail.random & 1 == 0 { 1.0 } else { -1.0 }; result[channel] += tail.filters[channel].process(noise)*tail.amplitude*fade; }
            tail.amplitude *= tail.decay;
        }
        self.frame += 1; result
    }

    /// 📊️ Returns the frame work required by the render, including a peak pass when needed.
    pub fn total_work_frames(&self) -> usize { self.frames * if self.mode == ImpulseMode::Dry { 1 } else { 2 } }
    /// 📏️ Returns the exact final WAV size in bytes.
    pub fn total_bytes(&self) -> usize { 44+4*self.frames }

    fn scan_peak(&mut self, limit: usize) -> usize {
        let mut work = 0;
        while self.phase == Phase::Peak && work < limit {
            let sample = self.sample(); self.peak = self.peak.max(sample[0].abs()).max(sample[1].abs()); work += 1;
            if self.frame == self.frames {
                self.scale = if self.peak > 0.98 { 0.98/self.peak } else { 1.0 };
                self.phase = Phase::Output; self.frame = 0; self.event_index = 0; self.tails = self.initial_tails; self.filters = std::array::from_fn(|_| std::array::from_fn(OctaveFilter::new));
            }
        }
        work
    }

    fn pcm16_frame(&mut self) -> [i16; 2] {
        self.sample().map(|value| (value * self.scale * 32767.0).round().clamp(-32767.0, 32767.0) as i16)
    }

    /// ➡️ Advances at most the requested frames and writes into the supplied buffer.
    /// Work and output are capped at 4096 frames and 16384 bytes per call; both limits
    /// must be nonzero. Empty output with positive work indicates peak scanning.
    pub fn step_into(&mut self, max_frames: usize, output: &mut [u8]) -> Result<ImpulseProgress, &'static str> {
        if max_frames == 0 || output.is_empty() { return Err("step limits must be positive"); }
        let work_limit = max_frames.min(MAX_STEP_FRAMES); let byte_limit = output.len().min(MAX_STEP_BYTES);
        let mut work = self.scan_peak(work_limit); let mut written = 0;
        while self.phase == Phase::Output && written < byte_limit {
            if self.header_index < self.header.len() {
                let count = (self.header.len()-self.header_index).min(byte_limit-written);
                output[written..written+count].copy_from_slice(&self.header[self.header_index..self.header_index+count]); self.header_index += count; written += count;
            } else if self.pending_index < 4 {
                let count = (4-self.pending_index).min(byte_limit-written);
                output[written..written+count].copy_from_slice(&self.pending[self.pending_index..self.pending_index+count]); self.pending_index += count; written += count;
            } else if self.frame == self.frames { self.phase = Phase::Finished; }
            else if work == work_limit { break; }
            else {
                let [left, right] = self.pcm16_frame(); work += 1;
                self.pending[..2].copy_from_slice(&left.to_le_bytes()); self.pending[2..].copy_from_slice(&right.to_le_bytes()); self.pending_index = 0;
            }
        }
        if self.phase == Phase::Output && self.header_index == 44 && self.frame == self.frames && self.pending_index == 4 { self.phase = Phase::Finished; }
        Ok(ImpulseProgress { bytes_written:written, frames_processed:work, finished:self.phase == Phase::Finished })
    }

    /// 📦️ Returns a bounded owned chunk for callers without an output buffer.
    pub fn step(&mut self, max_frames: usize, max_bytes: usize) -> Result<ImpulseChunk, &'static str> {
        if max_frames == 0 || max_bytes == 0 { return Err("step limits must be positive"); }
        if self.phase == Phase::Finished { return Ok(ImpulseChunk { bytes:Vec::new(), frames_processed:0, finished:true }); }
        if self.phase == Phase::Peak && self.frames-self.frame > max_frames.min(MAX_STEP_FRAMES) {
            let result = self.step_into(max_frames,&mut [0_u8;1])?;
            return Ok(ImpulseChunk { bytes:Vec::new(), frames_processed:result.frames_processed, finished:result.finished });
        }
        let mut bytes = vec![0;max_bytes.min(MAX_STEP_BYTES)];
        let result = self.step_into(max_frames,&mut bytes)?;
        bytes.truncate(result.bytes_written);
        Ok(ImpulseChunk { bytes, frames_processed:result.frames_processed, finished:result.finished })
    }
}

/// 🧮️ Counts stereo PCM frames written and total frames processed in one bounded step.
pub struct Pcm16ImpulseProgress { pub frames_written: usize, pub frames_processed: usize, pub finished: bool }

/// 🔉️ Renders the same peak-scaled stereo frames as WAV for typed artifact consumers.
pub struct Pcm16ImpulseCursor(ImpulseCursor);

impl Pcm16ImpulseCursor {
    /// 🌿️ Prepares a PCM response from a compact room and pair.
    pub fn from_pair(seed: &ImpulsePairSeed, options: &ImpulseOptions) -> Result<Self, &'static str> {
        ImpulseCursor::from_pair_mode(seed, options, ImpulseMode::Room).map(Self)
    }

    /// ↔️ Returns the full stereo frame count at the impulse sample rate.
    pub fn total_frames(&self) -> usize { self.0.frames }

    /// ⏭️ Uses up to the supplied frame count or 4096 frames for peak scanning and stereo output.
    pub fn step_into(&mut self, output: &mut [[i16; 2]]) -> Result<Pcm16ImpulseProgress, &'static str> {
        if output.is_empty() { return Err("step limits must be positive"); }
        let limit = output.len().min(MAX_STEP_FRAMES);
        let scanned = self.0.scan_peak(limit);
        let mut written = 0;
        if self.0.phase == Phase::Output {
            written = (limit - scanned).min(self.0.frames - self.0.frame);
            for frame in &mut output[..written] { *frame = self.0.pcm16_frame(); }
            if self.0.frame == self.0.frames { self.0.phase = Phase::Finished; }
        }
        Ok(Pcm16ImpulseProgress { frames_written: written, frames_processed: scanned + written, finished: self.0.phase == Phase::Finished })
    }
}

/// 🎚️ Streams the modeled stereo impulse before WAV peak scaling and quantization.
pub struct StereoImpulseCursor(ImpulseCursor);

impl StereoImpulseCursor {
    /// 🎧️ Prepares the room impulse for exactly one source and listener.
    pub fn new(scene: &Scene, source_id: &str, receiver_id: &str, options: &ImpulseOptions) -> Result<Self, Vec<String>> {
        Self::new_mode(scene, source_id, receiver_id, options, ImpulseMode::Room)
    }

    /// 🛤️ Prepares the unscaled stereo response for the selected listening mode.
    pub fn new_mode(scene: &Scene, source_id: &str, receiver_id: &str, options: &ImpulseOptions, mode: ImpulseMode) -> Result<Self, Vec<String>> {
        ImpulseCursor::new_mode(scene, source_id, receiver_id, options, mode).map(Self)
    }

    /// 🔊️ Prepares the snapshot-independent pair with the same headphone model.
    pub fn from_pair(seed: &ImpulsePairSeed, options: &ImpulseOptions) -> Result<Self, Vec<String>> {
        Self::from_pair_mode(seed, options, ImpulseMode::Room).map_err(|error| vec![error.into()])
    }

    /// 🎛️ Prepares a compact pair in the selected listening mode without allocating.
    pub fn from_pair_mode(seed: &ImpulsePairSeed, options: &ImpulseOptions, mode: ImpulseMode) -> Result<Self, &'static str> {
        ImpulseCursor::from_pair_mode(seed, options, mode).map(Self)
    }

    /// 📏️ Returns the full frame count at the impulse sample rate.
    pub fn total_frames(&self) -> usize { self.0.frames }

    /// 🔁️ Returns the filter length, with a single unity frame for Dry.
    pub fn convolution_frames(&self) -> usize { if self.0.mode == ImpulseMode::Dry { 1 } else { self.total_frames() } }

    /// 📊️ Returns the number of frames emitted so far.
    pub fn completed_frames(&self) -> usize { self.0.frame }

    /// ➡️ Writes up to 4096 frames and returns the initialized prefix length.
    pub fn advance(&mut self, output: &mut [[f64; 2]]) -> usize {
        let count = output.len().min(MAX_STEP_FRAMES).min(self.total_frames() - self.completed_frames());
        for frame in &mut output[..count] {
            *frame = self.0.sample();
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{default_scene, Position};

    fn samples(bytes: &[u8]) -> Vec<(i16,i16)> {
        bytes[44..].chunks_exact(4).map(|p| (i16::from_le_bytes([p[0],p[1]]), i16::from_le_bytes([p[2],p[3]]))).collect()
    }

    #[test]
    fn octave_filters_concentrate_energy_near_their_centres() {
        let power = |samples: &[f64], frequency: f64| {
            let (mut real, mut imaginary) = (0.0, 0.0);
            for (i, sample) in samples.iter().enumerate() {
                let phase = 2.0 * std::f64::consts::PI * frequency * i as f64 / SAMPLE_RATE as f64;
                real += sample * phase.cos(); imaginary -= sample * phase.sin();
            }
            real * real + imaginary * imaginary
        };
        for band in 0..6 {
            let mut filter = OctaveFilter::new(band);
            let impulse: Vec<_> = (0..4096).map(|i| filter.process(if i == 0 { 1.0 } else { 0.0 })).collect();
            let centre = crate::OCTAVE_BANDS[band] as f64;
            assert!(power(&impulse, centre) > 4.0 * power(&impulse, centre / 4.0));
            assert!(power(&impulse, centre) > 4.0 * power(&impulse, (centre * 4.0).min(11000.0)));
        }
    }

    #[test]
    fn absorption_changes_early_and_late_spectra() {
        let mut scene = default_scene();
        let options = ImpulseOptions { duration_seconds:1.0, include_late:true };
        let render = |scene: &Scene| samples(&render_wav(scene,"source-1","receiver-1",&options).unwrap());
        scene.room.boundaries = [[1.0;6];6];
        let dry = render(&scene);
        let mut render_band = |band: usize| {
            for boundary in &mut scene.room.boundaries { boundary[band] = 0.05; }
            let output = render(&scene);
            for boundary in &mut scene.room.boundaries { boundary[band] = 1.0; }
            output
        };
        let low = render_band(0); let high = render_band(5);
        let power = |wet: &[(i16,i16)], start: usize, end: usize, frequency: f64| {
            let (mut real, mut imaginary) = (0.0, 0.0);
            for i in start..end {
                let sample = wet[i].0 as f64 - dry[i].0 as f64;
                let phase = 2.0 * std::f64::consts::PI * frequency * i as f64 / SAMPLE_RATE as f64;
                real += sample * phase.cos(); imaginary -= sample * phase.sin();
            }
            real * real + imaginary * imaginary
        };
        for (start,end) in [(100,1800),(4800,12000)] {
            let low_ratio = power(&low,start,end,125.0) / power(&low,start,end,4000.0).max(1.0);
            let high_ratio = power(&high,start,end,125.0) / power(&high,start,end,4000.0).max(1.0);
            assert!(low_ratio > 10.0 * high_ratio, "{start}: {low_ratio} vs {high_ratio}");
        }
    }

    #[test]
    fn incremental_output_matches_whole_render_at_arbitrary_limits() {
        assert!(!std::mem::needs_drop::<ImpulseCursor>());
        let mut scene = default_scene();
        for (include_late,power,heading) in [(false,1.0,0.0),(true,1.0,90.0),(true,100.0,-37.0)] {
            scene.sources[0].power = power; scene.receivers[0].heading = heading;
            let options = ImpulseOptions { duration_seconds:0.1, include_late };
            let expected = render_wav(&scene,"source-1","receiver-1",&options).unwrap();
            let mut cursor = ImpulseCursor::new(&scene,"source-1","receiver-1",&options).unwrap();
            assert_eq!(cursor.total_bytes(),expected.len());
            let mut actual = Vec::new(); let mut work = 0; let mut buffer = [0_u8;113];
            loop { let progress = cursor.step_into(37,&mut buffer).unwrap(); actual.extend_from_slice(&buffer[..progress.bytes_written]); work += progress.frames_processed; if progress.finished { break; } }
            assert_eq!(work,cursor.total_work_frames()); assert_eq!(actual,expected);
            for (work,bytes) in [(1,1),(3,7),(64,127),(4096,16384)] {
                let mut cursor = ImpulseCursor::new(&scene,"source-1","receiver-1",&options).unwrap();
                assert!(cursor.step(0,bytes).is_err()); assert!(cursor.step(work,0).is_err());
                let mut actual = Vec::new();
                loop {
                    let chunk = cursor.step(work,bytes).unwrap();
                    assert!(chunk.frames_processed <= work.min(4096)); assert!(chunk.bytes.len() <= bytes.min(16384));
                    actual.extend_from_slice(&chunk.bytes);
                    if chunk.finished { break; }
                    assert!(chunk.frames_processed > 0 || !chunk.bytes.is_empty());
                }
                assert_eq!(actual,expected);
                assert!(cursor.step(work,bytes).unwrap().finished);
            }
        }
        assert!(ImpulseCursor::new(&scene,"bad","receiver-1",&ImpulseOptions::default()).is_err());
    }


    #[test]
    fn raw_impulse_is_bounded_and_matches_wav_before_quantization() {
        let options = ImpulseOptions { duration_seconds: 0.25, include_late: true };
        let mut scene = default_scene();
        scene.sources[0].power = 100.0;
        let mut cursor = StereoImpulseCursor::new(&scene, "source-1", "receiver-1", &options).unwrap();
        let wav = samples(&render_wav(&scene, "source-1", "receiver-1", &options).unwrap());
        assert_eq!(cursor.total_frames(), wav.len());
        assert_eq!(cursor.advance(&mut []), 0);
        let mut rendered = Vec::new();
        let mut buffer = [[f64::NAN; 2]; MAX_STEP_FRAMES + 1];
        for limit in [1, 23, MAX_STEP_FRAMES + 1, MAX_STEP_FRAMES + 1] {
            let count = cursor.advance(&mut buffer[..limit]);
            assert_eq!(count, (wav.len() - rendered.len()).min(limit).min(MAX_STEP_FRAMES));
            rendered.extend_from_slice(&buffer[..count]);
            assert_eq!(cursor.completed_frames(), rendered.len());
        }
        assert_eq!(rendered.len(), wav.len());
        buffer.fill([f64::NAN; 2]);
        assert_eq!(cursor.advance(&mut buffer), 0);
        assert!(buffer.iter().flatten().all(|sample| sample.is_nan()));

        let peak = rendered.iter().flatten().fold(0.0_f64, |peak, sample| peak.max(sample.abs()));
        assert!(peak > 0.0);
        let scale = if peak > 0.98 { 0.98 / peak } else { 1.0 };
        let quantize = |sample: f64| (sample * scale * 32767.0).round().clamp(-32767.0, 32767.0) as i16;
        assert!(rendered.iter().zip(wav).all(|(&[left, right], expected)| (quantize(left), quantize(right)) == expected));
    }

    #[test]
    fn wav_is_bounded_stereo_and_deterministic() {
        let scene = default_scene();
        let options = ImpulseOptions { duration_seconds:0.1, include_late:true };
        let wav = render_wav(&scene,"source-1","receiver-1",&options).unwrap();
        assert_eq!(&wav[..4],b"RIFF"); assert_eq!(&wav[8..12],b"WAVE");
        assert_eq!(u32::from_le_bytes(wav[4..8].try_into().unwrap()) as usize,wav.len()-8);
        assert_eq!(u16::from_le_bytes(wav[22..24].try_into().unwrap()),2);
        assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()),SAMPLE_RATE);
        assert_eq!(u16::from_le_bytes(wav[34..36].try_into().unwrap()),16);
        assert_eq!(u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize,wav.len()-44);
        assert_eq!(wav.len(),44+2400*4);
        assert_eq!(wav,render_wav(&scene,"source-1","receiver-1",&options).unwrap());
        let maximum = render_wav(&scene,"source-1","receiver-1",&ImpulseOptions { duration_seconds:4.0, include_late:true }).unwrap();
        assert_eq!(maximum.len(),384_044);
        assert!(samples(&maximum).iter().skip(4800).any(|p| *p != (0,0)));
        assert!(render_wav(&scene,"missing","receiver-1",&options).is_err());
        for duration in [0.0,4.01,f64::NAN] { assert!(render_wav(&scene,"source-1","receiver-1",&ImpulseOptions { duration_seconds:duration, include_late:false }).is_err()); }
    }

    #[test]
    fn heading_reverses_direct_ear_order_and_shadow() {
        let mut scene = default_scene();
        scene.room.boundaries = [[1.0;6];6];
        scene.sources[0].position = Position { x:7.0,y:4.0,z:1.5 };
        let options = ImpulseOptions { duration_seconds:0.1, include_late:false };
        let right = samples(&render_wav(&scene,"source-1","receiver-1",&options).unwrap());
        let (left_peak,right_peak) = (right.iter().map(|p| p.0.abs() as i32).max().unwrap(),right.iter().map(|p| p.1.abs() as i32).max().unwrap());
        let first_left = right.iter().position(|p| p.0 != 0).unwrap(); let first_right = right.iter().position(|p| p.1 != 0).unwrap();
        assert!(right_peak > left_peak && first_right < first_left);
        scene.receivers[0].heading = 180.0;
        let left = samples(&render_wav(&scene,"source-1","receiver-1",&options).unwrap());
        assert!(left.iter().position(|p| p.0 != 0).unwrap() < left.iter().position(|p| p.1 != 0).unwrap());
        assert!(left.iter().map(|p| p.0.abs() as i32).max().unwrap() > left.iter().map(|p| p.1.abs() as i32).max().unwrap());
    }

    #[test]
    fn reflected_paths_add_later_energy() {
        let mut scene = default_scene(); scene.room.boundaries = [[1.0;6];6];
        let options = ImpulseOptions { duration_seconds:0.25, include_late:false };
        let dry = samples(&render_wav(&scene,"source-1","receiver-1",&options).unwrap());
        scene.room.boundaries = [[0.2;6];6];
        let wet = samples(&render_wav(&scene,"source-1","receiver-1",&options).unwrap());
        assert_ne!(dry,wet);
        assert!(wet.iter().skip(100).any(|p| *p != (0,0)));
        let floor_lag = (((5.0_f64-4.0)/343.0 + HEAD_RADIUS/343.0) * SAMPLE_RATE as f64).round() as usize;
        assert!(wet[floor_lag-8..=floor_lag+8].iter().any(|p| *p != (0,0)));
    }
}
