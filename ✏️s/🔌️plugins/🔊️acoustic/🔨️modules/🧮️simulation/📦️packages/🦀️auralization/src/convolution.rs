//! 🔊 Incremental partitioned convolution for stereo impulse responses.

pub(crate) const BLOCK: usize = 256;
pub(crate) const FFT: usize = BLOCK * 2;
const MAX_OPERATIONS: usize = 4096;

#[derive(Clone, Copy, Default)]
pub(crate) struct Complex { pub(crate) re: f64, pub(crate) im: f64 }
impl Complex {
    pub(crate) fn add(self, other: Self) -> Self { Self { re: self.re + other.re, im: self.im + other.im } }
    fn sub(self, other: Self) -> Self { Self { re: self.re - other.re, im: self.im - other.im } }
    pub(crate) fn mul(self, other: Self) -> Self { Self { re: self.re * other.re - self.im * other.im, im: self.re * other.im + self.im * other.re } }
}

pub(crate) fn transform(data: &mut [Complex; FFT], inverse: bool) {
    let mut reversed = 0;
    for index in 1..FFT {
        let mut bit = FFT >> 1;
        while reversed & bit != 0 { reversed ^= bit; bit >>= 1; }
        reversed ^= bit;
        if index < reversed { data.swap(index, reversed); }
    }
    let mut width = 2;
    while width <= FFT {
        let angle = (if inverse { 2.0 } else { -2.0 }) * std::f64::consts::PI / width as f64;
        let root = Complex { re: angle.cos(), im: angle.sin() };
        for start in (0..FFT).step_by(width) {
            let mut weight = Complex { re: 1.0, im: 0.0 };
            for index in start..start + width / 2 {
                let left = data[index];
                let right = data[index + width / 2].mul(weight);
                data[index] = left.add(right);
                data[index + width / 2] = left.sub(right);
                weight = weight.mul(root);
            }
        }
        width *= 2;
    }
    if inverse { for value in data { value.re /= FFT as f64; value.im /= FFT as f64; } }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Prepare, Input, Accumulate, Output, Finished, Failed }

/// 📊 Work completed and output frames made available by one step.
pub struct AuralizationProgress { pub operations: usize, pub frames_written: usize, pub finished: bool }

/// 🎚️ Cancellable, bounded-work mono-to-stereo partitioned convolution.
pub struct AuralizationCursor {
    source: Vec<f32>,
    response: Vec<[f32; 2]>,
    total: usize,
    partitions: usize,
    completed_operations: u128,
    spectra: Vec<Vec<[[Complex; FFT]; 2]>>,
    history: Vec<Vec<[Complex; FFT]>>,
    phase: Phase,
    partition: usize,
    block: usize,
    sum: [[Complex; FFT]; 2],
    overlap: [[f64; BLOCK]; 2],
    pending: [[f32; 2]; BLOCK],
    pending_index: usize,
    pending_count: usize,
}

impl AuralizationCursor {
    /// 🌱 Validates dimensions and reserves storage for incremental response transforms.
    pub fn new(source: Vec<f32>, response: Vec<[f32; 2]>) -> Result<Self, &'static str> {
        if source.is_empty() || response.is_empty() { return Err("source and response must not be empty"); }
        let total = source.len().checked_add(response.len()).and_then(|n| n.checked_sub(1)).ok_or("sample count overflow")?;
        let partitions = response.len().div_ceil(BLOCK);
        let mut spectra = Vec::new();
        let mut history = Vec::new();
        spectra.try_reserve_exact(partitions).map_err(|_| "response allocation failed")?;
        history.try_reserve_exact(partitions).map_err(|_| "history allocation failed")?;
        if spectra.capacity() != partitions || history.capacity() != partitions { return Err("partition allocation capacity differs from its quote"); }
        let cursor = Self {
            source, response, total, partitions, completed_operations: 0,
            spectra, history,
            phase: Phase::Prepare, partition: 0, block: 0, sum: [[Complex::default(); FFT]; 2],
            overlap: [[0.0; BLOCK]; 2], pending: [[0.0; 2]; BLOCK], pending_index: 0, pending_count: 0,
        };
        cursor.retained_heap_bytes().ok_or("allocation size overflow")?;
        Ok(cursor)
    }

    pub(crate) fn workspace_reservation_bytes(response_frames: usize) -> Option<usize> {
        let partition_bytes = std::mem::size_of::<Vec<[[Complex; FFT]; 2]>>() + std::mem::size_of::<Vec<[Complex; FFT]>>();
        response_frames.div_ceil(BLOCK).checked_mul(partition_bytes)
    }

    /// 📏 Returns the output length including the complete convolution tail.
    pub fn total_frames(&self) -> usize { self.total }

    /// 🧮 Returns the exact byte capacity of heap buffers retained by this cursor.
    pub fn retained_heap_bytes(&self) -> Option<usize> {
        use std::mem::size_of;
        self.source.capacity().checked_mul(size_of::<f32>())?
            .checked_add(self.response.capacity().checked_mul(size_of::<[f32; 2]>())?)?
            .checked_add(self.spectra.capacity().checked_mul(size_of::<Vec<[[Complex; FFT]; 2]>>())?)?
            .checked_add(self.history.capacity().checked_mul(size_of::<Vec<[Complex; FFT]>>())?)?
            .checked_add(self.spectra.iter().try_fold(0usize, |n, page| n.checked_add(page.capacity().checked_mul(size_of::<[[Complex; FFT]; 2]>())?))?)?
            .checked_add(self.history.iter().try_fold(0usize, |n, page| n.checked_add(page.capacity().checked_mul(size_of::<[Complex; FFT]>())?))?)
    }

    /// 🎟️ Quotes the next response and history partition allocation.
    pub fn next_heap_reservation(&self) -> Option<usize> {
        if self.phase == Phase::Prepare {
            std::mem::size_of::<[[Complex; FFT]; 2]>().checked_add(std::mem::size_of::<[Complex; FFT]>())
        } else { Some(0) }
    }

    /// 📤️ Quotes the next FFT workspace allocation that can be retired.
    pub fn next_workspace_release(&self) -> usize {
        use std::mem::size_of;
        if let Some(page) = self.spectra.last() { return page.capacity() * size_of::<[[Complex; FFT]; 2]>(); }
        if let Some(page) = self.history.last() { return page.capacity() * size_of::<[Complex; FFT]>(); }
        if self.spectra.capacity() != 0 { return self.spectra.capacity() * size_of::<Vec<[[Complex; FFT]; 2]>>(); }
        self.history.capacity() * size_of::<Vec<[Complex; FFT]>>()
    }

    /// ♻️ Releases at most one quoted workspace allocation when the caller grants it.
    pub fn retire_workspace_step(&mut self, maximum_release: usize) -> usize {
        let bytes = self.next_workspace_release();
        if bytes == 0 || bytes > maximum_release { return 0; }
        self.phase = Phase::Failed;
        if !self.spectra.is_empty() { self.spectra.pop(); }
        else if !self.history.is_empty() { self.history.pop(); }
        else if self.spectra.capacity() != 0 { self.spectra = Vec::new(); }
        else { self.history = Vec::new(); }
        bytes
    }

    /// 📊 Returns total FFT and multiply operations, including response preparation.
    pub fn total_operations(&self) -> u128 {
        let partitions = self.partitions as u128;
        let blocks = self.total.div_ceil(BLOCK) as u128;
        let growing = blocks.min(partitions);
        partitions + 2 * blocks + growing * (growing + 1) / 2 + (blocks - growing) * partitions
    }

    /// 📈 Returns completed FFT and multiply operations.
    pub fn completed_operations(&self) -> u128 { self.completed_operations }

    /// ➡️ Advances at most the requested operations and writes the initialized output prefix.
    /// Each operation performs at most two 512-point FFTs or one 512-bin stereo multiply.
    /// Calls cap work at 4096 operations. Dropping the cursor cancels the operation.
    pub fn step(&mut self, max_operations: usize, output: &mut [[f32; 2]]) -> Result<AuralizationProgress, &'static str> {
        if max_operations == 0 || output.is_empty() { return Err("step limits must be positive"); }
        let limit = max_operations.min(MAX_OPERATIONS);
        let mut operations = 0;
        let mut written = 0;
        while written < output.len() {
            if self.pending_index < self.pending_count {
                let count = (self.pending_count - self.pending_index).min(output.len() - written);
                output[written..written + count].copy_from_slice(&self.pending[self.pending_index..self.pending_index + count]);
                self.pending_index += count; written += count;
                continue;
            }
            if self.phase == Phase::Finished || operations == limit { break; }
            match self.phase {
                Phase::Prepare => {
                    let mut spectrum = Vec::new();
                    spectrum.try_reserve_exact(1).map_err(|_| "response allocation failed")?;
                    let mut history = Vec::new();
                    history.try_reserve_exact(1).map_err(|_| "history allocation failed")?;
                    if spectrum.capacity() != 1 || history.capacity() != 1 { return Err("partition allocation capacity differs from its quote"); }
                    spectrum.push([[Complex::default(); FFT]; 2]);
                    history.push([Complex::default(); FFT]);
                    self.spectra.push(spectrum);
                    self.history.push(history);
                    let start = self.partition * BLOCK;
                    for (offset, frame) in self.response[start..(start + BLOCK).min(self.response.len())].iter().enumerate() {
                        if frame.iter().any(|sample| !sample.is_finite()) { self.phase = Phase::Failed; return Err("samples must be finite"); }
                        for channel in 0..2 { self.spectra[self.partition][0][channel][offset].re = frame[channel] as f64; }
                    }
                    for channel in 0..2 { transform(&mut self.spectra[self.partition][0][channel], false); }
                    self.partition += 1;
                    if self.partition == self.partitions { self.phase = Phase::Input; }
                    operations += 1; self.completed_operations += 1;
                    break;
                }
                Phase::Input => {
                    let start = self.block * BLOCK;
                    let slot = self.block % self.history.len();
                    self.history[slot][0] = [Complex::default(); FFT];
                    if start < self.source.len() {
                        for (offset, sample) in self.source[start..(start + BLOCK).min(self.source.len())].iter().enumerate() {
                            if !sample.is_finite() { self.phase = Phase::Failed; return Err("samples must be finite"); }
                            self.history[slot][0][offset].re = *sample as f64;
                        }
                    }
                    transform(&mut self.history[slot][0], false);
                    self.sum = [[Complex::default(); FFT]; 2];
                    self.partition = 0;
                    self.phase = Phase::Accumulate;
                }
                Phase::Accumulate => {
                    let slot = (self.block - self.partition) % self.history.len();
                    for channel in 0..2 {
                        for bin in 0..FFT {
                            self.sum[channel][bin] = self.sum[channel][bin].add(self.history[slot][0][bin].mul(self.spectra[self.partition][0][channel][bin]));
                        }
                    }
                    self.partition += 1;
                    if self.partition == self.spectra.len() || self.partition > self.block { self.phase = Phase::Output; }
                }
                Phase::Output => {
                    for channel in 0..2 { transform(&mut self.sum[channel], true); }
                    self.pending_count = (self.total - self.block * BLOCK).min(BLOCK);
                    self.pending_index = 0;
                    for index in 0..BLOCK {
                        for channel in 0..2 {
                            let sample = self.sum[channel][index].re + self.overlap[channel][index];
                            let value = sample as f32;
                            if !value.is_finite() { self.phase = Phase::Failed; return Err("convolution output is not finite"); }
                            self.pending[index][channel] = value;
                            self.overlap[channel][index] = self.sum[channel][index + BLOCK].re;
                        }
                    }
                    self.block += 1;
                    self.phase = if self.block >= self.total.div_ceil(BLOCK) { Phase::Finished } else { Phase::Input };
                }
                Phase::Finished => break,
                Phase::Failed => return Err("convolution has failed"),
            }
            operations += 1; self.completed_operations += 1;
        }
        Ok(AuralizationProgress { operations, frames_written: written, finished: self.phase == Phase::Finished && self.pending_index == self.pending_count })
    }
}
