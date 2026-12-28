//! 🎨️ Straight RGBA8 to at most 256 colours as a resumable job: the exact palette when it fits, else median cut over a 6-bit histogram with optional Floyd-Steinberg dithering; twin of `🟦️.ts`.

pub use semio_framework_pixels_gif_encoding::{GifIndexedImage, GIF_MAXIMUM_PIXELS};
use semio_framework_pixels_pages::{Pages, PAGE_BYTES};
use std::collections::HashMap;

/// 📏️ Widest and tallest image the quantiser takes, so that eight rows fit one band.
pub const GIF_MAXIMUM_SIDE: u32 = 16_384;
/// 🎞️ Most bytes one [`GifQuantizeJob::push_rows`] band holds.
pub const GIF_MAXIMUM_BAND_BYTES: usize = PAGE_BYTES;
/// ⏱️ Most pixels one [`GifQuantizeJob::advance`] call works through.
pub const GIF_MAXIMUM_TURN: usize = 65_536;

const BINS: usize = 1 << 18;
const TRANSPARENT: u32 = u32::MAX;
/// 🧮️ The largest size in bytes of every buffer a quantiser job holds; image-sized arrays are pages.
pub const GIF_QUANTIZE_BUFFERS: [(&str, usize); 8] = [
    ("page", PAGE_BYTES),
    ("band", GIF_MAXIMUM_BAND_BYTES),
    ("counts", BINS * std::mem::size_of::<u32>()),
    ("sums", BINS * std::mem::size_of::<u32>()),
    ("nearest", BINS * std::mem::size_of::<u16>()),
    ("boxBins", BINS * std::mem::size_of::<u32>()),
    ("ditherRow", (GIF_MAXIMUM_SIDE as usize + 2) * 3 * std::mem::size_of::<i32>()),
    ("palette", 256 * 3),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GifQuantizeOptions {
    /// Palette entries including the transparent one, 2 to 256.
    pub colours: u16,
    pub dither: bool,
    /// Alpha below this is transparent; other partial alpha is composited over `matte`.
    pub alpha_threshold: u8,
    pub matte: [u8; 3],
}

impl Default for GifQuantizeOptions {
    fn default() -> Self {
        Self { colours: 256, dither: false, alpha_threshold: 128, matte: [255; 3] }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GifQuantizeRefusal {
    Extent,
    Band,
    Colours,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GifQuantizeProgress {
    pub completed: usize,
    pub total: usize,
    pub done: bool,
    pub cancelled: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Receive,
    Plan,
    Split,
    Map,
    Release,
    Done,
}

struct ColourBox {
    bins: Vec<u32>,
    count: u64,
    range: u32,
    shift: u32,
}

/// 📤️ Push the rows in bands, then advance until done. Work is counted in pixels per pass. Working memory is at most 4 bytes per pixel plus 8 MiB.
/// No buffer exceeds one mebibyte ([`GIF_QUANTIZE_BUFFERS`]); one `advance` releases at most one of them, or splits one box, or works through at
/// most 65536 pixels.
pub struct GifQuantizeJob {
    phase: Phase,
    at: usize,
    rows: usize,
    completed: usize,
    total: usize,
    width: usize,
    height: usize,
    options: GifQuantizeOptions,
    flat: Pages<u32>,
    seen: Option<HashMap<u32, usize>>,
    exact: bool,
    transparent: bool,
    counts: Vec<u32>,
    sums: [Vec<u32>; 3],
    boxes: Vec<ColourBox>,
    palette: Vec<[u8; 3]>,
    indices: Pages<u8>,
    nearest: Vec<u16>,
    errors: Vec<i32>,
    below: Vec<i32>,
    trash: Vec<Vec<u32>>,
    trash_bytes: Vec<Vec<u8>>,
    output: Option<GifIndexedImage>,
    cancelled: bool,
}

impl GifQuantizeJob {
    pub fn new(width: u32, height: u32, options: GifQuantizeOptions) -> Result<Self, GifQuantizeRefusal> {
        let pixels = u64::from(width) * u64::from(height);
        if width == 0 || height == 0 || width > GIF_MAXIMUM_SIDE || height > GIF_MAXIMUM_SIDE || pixels > GIF_MAXIMUM_PIXELS {
            return Err(GifQuantizeRefusal::Extent);
        }
        if !(2..=256).contains(&options.colours) {
            return Err(GifQuantizeRefusal::Colours);
        }
        let pixels = pixels as usize;
        Ok(Self {
            phase: Phase::Receive,
            at: 0,
            rows: 0,
            completed: 0,
            total: pixels * 2 + 256,
            width: width as usize,
            height: height as usize,
            options,
            flat: Pages::zeroed(pixels),
            seen: Some(HashMap::with_capacity(512)),
            exact: false,
            transparent: false,
            counts: vec![0; BINS],
            sums: std::array::from_fn(|_| vec![0; BINS]),
            boxes: Vec::new(),
            palette: Vec::new(),
            indices: Pages::zeroed(pixels),
            nearest: Vec::new(),
            errors: Vec::new(),
            below: Vec::new(),
            trash: Vec::new(),
            trash_bytes: Vec::new(),
            output: None,
            cancelled: false,
        })
    }

    /// 🛑️ Stops the job; further `advance` calls release one buffer each until [`GifQuantizeJob::released`].
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.seen = None;
        self.flat.discard(&mut self.trash);
        self.indices.discard(&mut self.trash_bytes);
        if let Some(mut image) = self.output.take() {
            image.indices.discard(&mut self.trash_bytes);
        }
        self.drop_histogram();
        self.trash.extend(std::mem::take(&mut self.boxes).into_iter().map(|group| group.bins));
    }

    fn drop_histogram(&mut self) {
        let [reds, greens, blues] = &mut self.sums;
        for table in [&mut self.counts, reds, greens, blues] {
            if !table.is_empty() {
                self.trash.push(std::mem::take(table));
            }
        }
    }

    pub fn released(&self) -> bool {
        self.trash.is_empty() && self.trash_bytes.is_empty()
    }

    /// ⚖️ Bytes allocated for the paged arrays, the histogram, the mapping tables and what waits for release; a caller meters a step by the difference.
    pub fn held_bytes(&self) -> usize {
        let words = self.trash.iter().chain(&self.sums).chain([&self.counts]).map(|table| table.capacity() * 4).sum::<usize>();
        let rows = (self.errors.capacity() + self.below.capacity()) * 4 + self.nearest.capacity() * 2;
        let bytes = self.trash_bytes.iter().map(Vec::capacity).sum::<usize>();
        let output = self.output.as_ref().map_or(0, |image| image.indices.held_bytes());
        words + rows + bytes + output + self.flat.held_bytes() + self.indices.held_bytes()
    }

    pub fn progress(&self) -> GifQuantizeProgress {
        GifQuantizeProgress { completed: self.completed, total: self.total, done: self.phase == Phase::Done && !self.cancelled, cancelled: self.cancelled }
    }

    pub fn received_rows(&self) -> u32 {
        self.rows as u32
    }

    pub fn result(&self) -> Option<&GifIndexedImage> {
        self.output.as_ref()
    }

    /// 🤲️ Hands the finished image over once; what the job still holds is below one mebibyte.
    pub fn take_result(&mut self) -> Option<GifIndexedImage> {
        self.output.take()
    }

    /// 📥️ Copies the next packed RGBA8 rows into the job, already composited. A band holds at most 1 MiB, starts at
    /// [`GifQuantizeJob::received_rows`] and, unless it ends the image, holds a multiple of eight rows. It allocates at most one page.
    pub fn push_rows(&mut self, band: &[u8], first_row: u32) -> Result<(), GifQuantizeRefusal> {
        let stride = self.width * 4;
        let (rows, first) = (band.len() / stride, first_row as usize);
        if self.cancelled || self.phase != Phase::Receive || first != self.rows || rows == 0 || band.len() % stride != 0 || band.len() > GIF_MAXIMUM_BAND_BYTES || first + rows > self.height || (rows % 8 != 0 && first + rows != self.height) {
            return Err(GifQuantizeRefusal::Band);
        }
        for (offset, pixel) in band.chunks_exact(4).enumerate() {
            let at = first * self.width + offset;
            if at % Pages::<u32>::ITEMS == 0 {
                self.flat.grow();
            }
            let alpha = pixel[3];
            if alpha < self.options.alpha_threshold {
                self.flat.set(at, TRANSPARENT);
                self.transparent = true;
                continue;
            }
            let alpha = u32::from(alpha);
            let channel: [u32; 3] = std::array::from_fn(|c| (u32::from(pixel[c]) * alpha + u32::from(self.options.matte[c]) * (255 - alpha) + 127) / 255);
            let colour = channel.iter().fold(0, |colour, &value| (colour << 8) | value);
            let bin = channel.iter().fold(0, |bin, &value| (bin << 6) | (value >> 2)) as usize;
            self.flat.set(at, colour);
            self.counts[bin] += 1;
            for c in 0..3 {
                self.sums[c][bin] += channel[c];
            }
            if let Some(seen) = &mut self.seen {
                if !seen.contains_key(&colour) {
                    if seen.len() == usize::from(self.options.colours) {
                        self.seen = None;
                    } else {
                        let index = seen.len();
                        seen.insert(colour, index);
                    }
                }
            }
        }
        self.rows += rows;
        self.completed += rows * self.width;
        if self.rows == self.height {
            self.phase = Phase::Plan;
        }
        Ok(())
    }

    /// ▶️ Releases one buffer, splits one box, or maps about `maximum` (at most 65536) pixels.
    pub fn advance(&mut self, maximum: usize) -> GifQuantizeProgress {
        if self.trash.pop().is_some() || self.trash_bytes.pop().is_some() {
            self.complete();
            return self.progress();
        }
        let budget = maximum.min(GIF_MAXIMUM_TURN);
        if !self.cancelled && budget != 0 {
            let units = match self.phase {
                Phase::Plan => {
                    self.plan();
                    0
                }
                Phase::Split => {
                    self.split();
                    1
                }
                Phase::Map => self.map(budget),
                Phase::Receive | Phase::Release | Phase::Done => 0,
            };
            self.completed = (self.completed + units).min(self.total - 1);
        }
        self.complete();
        self.progress()
    }

    fn complete(&mut self) {
        if self.phase == Phase::Release && self.released() {
            self.phase = Phase::Done;
            self.completed = self.total;
        }
    }

    fn plan(&mut self) {
        let offset = usize::from(self.transparent);
        if let Some(seen) = &self.seen {
            if seen.len() + offset <= usize::from(self.options.colours) {
                self.palette = vec![[0; 3]; seen.len() + offset];
                for (&colour, &index) in seen {
                    let [_, red, green, blue] = colour.to_be_bytes();
                    self.palette[index + offset] = [red, green, blue];
                }
                self.exact = true;
                self.phase = Phase::Map;
                return;
            }
        }
        self.seen = None;
        let used = self.counts.iter().filter(|&&count| count != 0).count();
        let mut bins = Vec::with_capacity(used);
        bins.extend((0..BINS as u32).filter(|&bin| self.counts[bin as usize] != 0));
        let first = self.colour_box(bins);
        self.boxes = Vec::with_capacity(256);
        self.boxes.push(first);
        self.phase = Phase::Split;
    }

    fn colour_box(&self, bins: Vec<u32>) -> ColourBox {
        let count = bins.iter().map(|&bin| u64::from(self.counts[bin as usize])).sum();
        let (mut range, mut shift) = (0, 6);
        for candidate in [6, 12, 0] {
            let (low, high) = bins.iter().fold((63, 0), |(low, high), &bin| {
                let value = (bin >> candidate) & 63;
                (value.min(low), value.max(high))
            });
            if high > low && high - low > range {
                (range, shift) = (high - low, candidate);
            }
        }
        ColourBox { bins, count, range, shift }
    }

    /// ✂️ Halves the box with the most pixels times spread at its weighted median.
    fn split(&mut self) {
        let offset = usize::from(self.transparent);
        let (mut chosen, mut most) = (None, 0);
        for (index, candidate) in self.boxes.iter().enumerate() {
            let weight = candidate.count * u64::from(candidate.range);
            if weight > most {
                (chosen, most) = (Some(index), weight);
            }
        }
        let Some(chosen) = chosen.filter(|_| self.boxes.len() + offset < usize::from(self.options.colours)) else {
            self.finish_palette(offset);
            return;
        };
        let (count, shift) = (self.boxes[chosen].count, self.boxes[chosen].shift);
        let bins = std::mem::take(&mut self.boxes[chosen].bins);
        let key = |bin: u32| (bin >> shift) & 63;
        let (mut sizes, mut weights) = ([0_usize; 64], [0_u64; 64]);
        for &bin in &bins {
            sizes[key(bin) as usize] += 1;
            weights[key(bin) as usize] += u64::from(self.counts[bin as usize]);
        }
        let (mut first, mut cut, mut seen) = (None, 0, 0_u64);
        for value in (0..64).filter(|&value| sizes[value] != 0) {
            if (seen + weights[value]) * 2 < count && cut + sizes[value] < bins.len() {
                seen += weights[value];
                cut += sizes[value];
                continue;
            }
            for &bin in bins.iter().filter(|&&bin| key(bin) as usize == value) {
                if cut == bins.len() - 1 || seen * 2 >= count {
                    first = Some(bin);
                    break;
                }
                seen += u64::from(self.counts[bin as usize]);
                cut += 1;
            }
            if first.is_some() {
                break;
            }
        }
        let first = first.unwrap_or(bins[0]);
        let below = |bin: u32| (key(bin), bin) < (key(first), first);
        let size = bins.iter().filter(|&&bin| below(bin)).count();
        let (mut low, mut high) = (Vec::with_capacity(size), Vec::with_capacity(bins.len() - size));
        for &bin in &bins {
            if below(bin) {
                low.push(bin);
            } else {
                high.push(bin);
            }
        }
        let (left, right) = (self.colour_box(low), self.colour_box(high));
        self.boxes[chosen] = left;
        self.boxes.push(right);
        self.trash.push(bins);
    }

    fn finish_palette(&mut self, offset: usize) {
        self.palette = vec![[0; 3]; self.boxes.len() + offset];
        for (index, group) in std::mem::take(&mut self.boxes).into_iter().enumerate() {
            for c in 0..3 {
                let sum: u64 = group.bins.iter().map(|&bin| u64::from(self.sums[c][bin as usize])).sum();
                self.palette[index + offset][c] = ((sum + group.count / 2) / group.count) as u8;
            }
            self.trash.push(group.bins);
        }
        self.nearest = vec![u16::MAX; BINS];
        if self.options.dither {
            self.errors = vec![0; (self.width + 2) * 3];
            self.below = vec![0; (self.width + 2) * 3];
        }
        self.phase = Phase::Map;
    }

    fn closest(&mut self, bin: usize) -> usize {
        if self.nearest[bin] != u16::MAX {
            return usize::from(self.nearest[bin]);
        }
        let centre = [((bin >> 12) << 2) + 2, (((bin >> 6) & 63) << 2) + 2, ((bin & 63) << 2) + 2].map(|value| value as i32);
        let (mut found, mut least) = (0, i32::MAX);
        for (index, entry) in self.palette.iter().enumerate().skip(usize::from(self.transparent)) {
            let distance: i32 = (0..3).map(|c| (i32::from(entry[c]) - centre[c]).pow(2)).sum();
            if distance < least {
                (found, least) = (index, distance);
            }
        }
        self.nearest[bin] = found as u16;
        found
    }

    fn map(&mut self, budget: usize) -> usize {
        let (width, offset) = (self.width, usize::from(self.transparent));
        let (from, to) = (self.at, self.flat.len().min(self.at.saturating_add(budget)));
        for at in from..to {
            if at % Pages::<u8>::ITEMS == 0 {
                self.indices.grow();
            }
            let (colour, x) = (self.flat.get(at), at % width);
            if colour == TRANSPARENT {
                self.indices.set(at, 0);
            } else if let (true, Some(seen)) = (self.exact, &self.seen) {
                self.indices.set(at, (seen[&colour] + offset) as u8);
            } else {
                let [_, red, green, blue] = colour.to_be_bytes();
                let mut wanted = [i32::from(red), i32::from(green), i32::from(blue)];
                let mut bin = 0;
                for c in 0..3 {
                    if self.options.dither {
                        wanted[c] = (wanted[c] + ((self.errors[(x + 1) * 3 + c] + 8) >> 4)).clamp(0, 255);
                    }
                    bin = (bin << 6) | (wanted[c] >> 2) as usize;
                }
                let index = self.closest(bin);
                self.indices.set(at, index as u8);
                if self.options.dither {
                    for c in 0..3 {
                        let error = wanted[c] - i32::from(self.palette[index][c]);
                        self.errors[(x + 2) * 3 + c] += error * 7;
                        self.below[x * 3 + c] += error * 3;
                        self.below[(x + 1) * 3 + c] += error * 5;
                        self.below[(x + 2) * 3 + c] += error;
                    }
                }
            }
            if self.options.dither && !self.exact && x == width - 1 {
                std::mem::swap(&mut self.errors, &mut self.below);
                self.below.fill(0);
            }
            if (at + 1) % Pages::<u32>::ITEMS == 0 {
                if let Some(page) = self.flat.pop_front() {
                    self.trash.push(page);
                }
            }
        }
        self.at = to;
        if to == self.width * self.height {
            self.output = Some(GifIndexedImage {
                width: width as u32,
                height: self.height as u32,
                palette: std::mem::take(&mut self.palette),
                indices: std::mem::take(&mut self.indices),
                transparent_index: self.transparent.then_some(0),
                exact: self.exact,
            });
            self.flat.discard(&mut self.trash);
            self.drop_histogram();
            if !self.nearest.is_empty() {
                self.nearest = Vec::new();
            }
            self.seen = None;
            self.phase = Phase::Release;
        }
        to - from
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
