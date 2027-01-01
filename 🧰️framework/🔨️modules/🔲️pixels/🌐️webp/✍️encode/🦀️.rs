//! 🌐️ Lossless WebP (VP8L in RIFF) writer for straight RGBA8 as a resumable job: colour indexing with pixel bundling or subtract-green with a block predictor, LZ77, colour cache and canonical prefix codes; twin of `🟦️.ts`. Rows arrive in bands; every image-sized array and the file are paged, so no buffer exceeds one mebibyte.
//! <https://www.rfc-editor.org/rfc/rfc9649.html>

use semio_framework_pixels_pages::{Pages, PAGE_BYTES};
use semio_framework_pixels_vp8l::entropy::backref::PLANE;
use std::collections::{HashMap, HashSet, VecDeque};

pub const WEBP_MAXIMUM_SIDE: u32 = 16_384;
pub const WEBP_MAXIMUM_PIXELS: u64 = 16_777_216;
/// 🎞️ Most bytes one [`WebpEncodeJob::push_rows`] band holds.
pub const WEBP_MAXIMUM_BAND_BYTES: usize = PAGE_BYTES;
/// ⏱️ Most pixels one [`WebpEncodeJob::advance`] call works through.
pub const WEBP_MAXIMUM_TURN: usize = 65_536;

const BLOCK_BITS: usize = 4;
const HASH_BITS: u32 = 16;
const WINDOW: usize = 1 << 18;
const CHAIN: usize = 64;
const MINIMUM_MATCH: usize = 4;
const MAXIMUM_MATCH: usize = 4096;
const CACHE_CHOICES: [u32; 4] = [0, 4, 7, 10];
const LINE: usize = (1 << BLOCK_BITS) + 2;
const MAXIMUM_BLOCKS: usize = (WEBP_MAXIMUM_PIXELS as usize >> (2 * BLOCK_BITS)) + 2 * (WEBP_MAXIMUM_SIDE as usize >> BLOCK_BITS);
/// 🧮️ The largest size in bytes of every buffer a job holds; image-sized arrays are pages.
pub const WEBP_BUFFERS: [(&str, usize); 9] = [
    ("page", PAGE_BYTES),
    ("band", WEBP_MAXIMUM_BAND_BYTES),
    ("matchRing", WINDOW * std::mem::size_of::<u32>()),
    ("matchHeads", (1 << HASH_BITS) * std::mem::size_of::<u32>()),
    ("predictorModes", MAXIMUM_BLOCKS),
    ("modeImage", MAXIMUM_BLOCKS * std::mem::size_of::<u32>()),
    ("greenHistogram", (280 + (1 << CACHE_CHOICES[3])) * std::mem::size_of::<u32>()),
    ("colourCache", (1 << CACHE_CHOICES[3]) * std::mem::size_of::<u32>()),
    ("palette", 256 * std::mem::size_of::<u32>()),
];
const LENGTH_ORDER: [usize; 19] = [17, 18, 0, 1, 2, 3, 4, 5, 16, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
/// 🎚️ `Auto` keeps the smallest of the three pipelines; `Palette` falls back to `None` above 256 colours.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WebpTransform {
    #[default]
    Auto,
    Palette,
    Predictor,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebpRefusal {
    Extent,
    Band,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WebpEncodeProgress {
    pub completed: usize,
    pub total: usize,
    pub done: bool,
    pub cancelled: bool,
}

/// 🚰️ Where bits go: a file in pages, or a mere count.
trait BitSink {
    fn put(&mut self, value: u32, bits: u32);
}

/// 🗃️ Least-significant-bit-first output into pages.
#[derive(Default)]
struct BitWriter {
    bytes: Pages<u8>,
    held: u64,
    count: u32,
}

impl BitSink for BitWriter {
    fn put(&mut self, value: u32, bits: u32) {
        self.held |= u64::from(value) << self.count;
        self.count += bits;
        while self.count >= 8 {
            self.bytes.push(self.held as u8);
            self.held >>= 8;
            self.count -= 8;
        }
    }
}

impl BitWriter {
    fn finish(&mut self) {
        if self.count > 0 {
            self.bytes.push(self.held as u8);
        }
        self.held = 0;
        self.count = 0;
    }
}

/// 🧮️ Counts the bits a writer would have taken.
#[derive(Default)]
struct BitCounter(u64);

impl BitSink for BitCounter {
    fn put(&mut self, _: u32, bits: u32) {
        self.0 += u64::from(bits);
    }
}

/// 🌳️ Huffman code lengths no longer than `limit`: frequencies are halved until the tree is shallow enough.
fn code_lengths(frequencies: &[u32], limit: u32) -> Vec<u8> {
    let mut lengths = vec![0_u8; frequencies.len()];
    let used: Vec<usize> = (0..frequencies.len()).filter(|&symbol| frequencies[symbol] > 0).collect();
    if used.len() == 1 {
        lengths[used[0]] = 1;
    }
    if used.len() < 2 {
        return lengths;
    }
    let mut weights: Vec<u64> = used.iter().map(|&symbol| u64::from(frequencies[symbol])).collect();
    loop {
        let count = used.len();
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_by_key(|&index| (weights[index], index));
        let mut node = vec![0_u64; count * 2 - 1];
        let mut parent = vec![0_usize; count * 2 - 1];
        for (at, &index) in order.iter().enumerate() {
            node[at] = weights[index];
        }
        let (mut leaf, mut inner) = (0, count);
        for next in count..count * 2 - 1 {
            let mut pair = [0_usize; 2];
            for chosen in &mut pair {
                if leaf < count && (inner >= next || node[leaf] <= node[inner]) {
                    *chosen = leaf;
                    leaf += 1;
                } else {
                    *chosen = inner;
                    inner += 1;
                }
            }
            node[next] = node[pair[0]] + node[pair[1]];
            parent[pair[0]] = next;
            parent[pair[1]] = next;
        }
        let mut depth = vec![0_u32; count * 2 - 1];
        for at in (0..count * 2 - 2).rev() {
            depth[at] = depth[parent[at]] + 1;
        }
        let mut deepest = 0;
        for at in 0..count {
            lengths[used[order[at]]] = depth[at] as u8;
            deepest = deepest.max(depth[at]);
        }
        if deepest <= limit {
            return lengths;
        }
        for weight in &mut weights {
            *weight = (*weight + 1) >> 1;
        }
    }
}

struct Code {
    bits: Vec<u16>,
    lengths: Vec<u8>,
}

impl Code {
    fn canonical(lengths: Vec<u8>) -> Self {
        let mut counts = [0_u32; 16];
        for &length in &lengths {
            if length != 0 {
                counts[usize::from(length)] += 1;
            }
        }
        let mut next = [0_u32; 16];
        let mut code = 0;
        for length in 1..16 {
            code = (code + counts[length - 1]) << 1;
            next[length] = code;
        }
        let mut bits = vec![0_u16; lengths.len()];
        for (symbol, &length) in lengths.iter().enumerate() {
            if length == 0 {
                continue;
            }
            let code = next[usize::from(length)];
            next[usize::from(length)] += 1;
            bits[symbol] = ((code as u16).reverse_bits()) >> (16 - u32::from(length));
        }
        Self { bits, lengths }
    }

    fn write(&self, writer: &mut impl BitSink, symbol: usize) {
        writer.put(u32::from(self.bits[symbol]), u32::from(self.lengths[symbol]));
    }
}

/// ✉️ Writes one prefix code description and returns the code the data uses; a lone symbol costs no data bits.
fn write_code(writer: &mut impl BitSink, frequencies: &[u32]) -> Code {
    let mut used: Vec<usize> = (0..frequencies.len()).filter(|&symbol| frequencies[symbol] > 0).collect();
    if used.is_empty() {
        used.push(0);
    }
    let size = frequencies.len();
    if used.len() <= 2 && used[used.len() - 1] < 256 {
        writer.put(1, 1);
        writer.put(used.len() as u32 - 1, 1);
        let wide = u32::from(used[0] > 1);
        writer.put(wide, 1);
        writer.put(used[0] as u32, if wide == 1 { 8 } else { 1 });
        let mut lengths = vec![0_u8; size];
        if used.len() == 2 {
            writer.put(used[1] as u32, 8);
            lengths[used[0]] = 1;
            lengths[used[1]] = 1;
        }
        return Code::canonical(lengths);
    }
    let lengths = code_lengths(frequencies, 15);
    let mut tokens: Vec<(usize, u32, u32)> = Vec::new();
    let (mut at, mut previous) = (0, 8_u8);
    while at < size {
        let value = lengths[at];
        let mut run = 1_usize;
        while at + run < size && lengths[at + run] == value {
            run += 1;
        }
        at += run;
        if value == 0 {
            while run >= 11 {
                let step = run.min(138);
                tokens.push((18, step as u32 - 11, 7));
                run -= step;
            }
            if run >= 3 {
                tokens.push((17, run as u32 - 3, 3));
                run = 0;
            }
        } else {
            if value != previous {
                tokens.push((usize::from(value), 0, 0));
                previous = value;
                run -= 1;
            }
            while run >= 3 {
                let step = run.min(6);
                tokens.push((16, step as u32 - 3, 2));
                run -= step;
            }
        }
        for _ in 0..run {
            tokens.push((usize::from(value), 0, 0));
        }
    }
    let mut symbols = [0_u32; 19];
    for &(symbol, _, _) in &tokens {
        symbols[symbol] += 1;
    }
    let header = code_lengths(&symbols, 7);
    let mut count = 19;
    while count > 4 && header[LENGTH_ORDER[count - 1]] == 0 {
        count -= 1;
    }
    writer.put(0, 1);
    writer.put(count as u32 - 4, 4);
    for &symbol in &LENGTH_ORDER[..count] {
        writer.put(u32::from(header[symbol]), 3);
    }
    writer.put(0, 1);
    let lone = symbols.iter().filter(|&&frequency| frequency > 0).count() == 1;
    let code = Code::canonical(header);
    for (symbol, extra, bits) in tokens {
        if !lone {
            code.write(writer, symbol);
        }
        writer.put(extra, bits);
    }
    Code::canonical(if used.len() == 1 { vec![0; size] } else { lengths })
}

/// 🔢️ The prefix symbol of a length or distance code, its extra bit count and the extra value.
fn prefix(value: usize) -> (usize, u32, u32) {
    if value <= 4 {
        return (value - 1, 0, 0);
    }
    let rest = value - 1;
    let high = usize::BITS - 1 - rest.leading_zeros();
    let extra = high - 1;
    (2 * high as usize + ((rest >> extra) & 1), extra, (rest & ((1 << extra) - 1)) as u32)
}

struct Histogram {
    cache_bits: u32,
    cache: Vec<u32>,
    tables: [Vec<u32>; 5],
    extra: u64,
}

fn slot(pixel: u32, cache_bits: u32) -> usize {
    (0x1e35_a7bd_u32.wrapping_mul(pixel) >> (32 - cache_bits)) as usize
}

impl Histogram {
    fn new(cache_bits: u32) -> Self {
        let cache = if cache_bits == 0 { 0 } else { 1 << cache_bits };
        Self { cache_bits, cache: vec![0; cache], tables: [vec![0; 280 + cache], vec![0; 256], vec![0; 256], vec![0; 256], vec![0; 40]], extra: 0 }
    }

    fn literal(&mut self, pixel: u32) {
        if self.cache_bits != 0 {
            let index = slot(pixel, self.cache_bits);
            if self.cache[index] == pixel {
                self.tables[0][280 + index] += 1;
                return;
            }
            self.cache[index] = pixel;
        }
        let [blue, green, red, alpha] = pixel.to_le_bytes();
        self.tables[0][usize::from(green)] += 1;
        self.tables[1][usize::from(red)] += 1;
        self.tables[2][usize::from(blue)] += 1;
        self.tables[3][usize::from(alpha)] += 1;
    }
}

/// 🧱️ An image without cache or back references, as transform data is stored.
fn literal_image(writer: &mut impl BitSink, pixels: &[u32]) {
    writer.put(0, 1);
    let mut counts = Histogram::new(0);
    for &pixel in pixels {
        counts.literal(pixel);
    }
    let codes: Vec<Code> = counts.tables.iter().map(|table| write_code(writer, table)).collect();
    for &pixel in pixels {
        let [blue, green, red, alpha] = pixel.to_le_bytes();
        for (code, symbol) in codes.iter().zip([green, red, blue, alpha]) {
            code.write(writer, usize::from(symbol));
        }
    }
}

/// 🔭️ One lazy LZ77 pass with hash chains over paged pixels, repeatable: the same pixels and width give the same tokens.
#[derive(Default)]
struct Matcher {
    head: Vec<u32>,
    previous: Vec<u32>,
    width: usize,
    at: usize,
    distance: usize,
}

const NOWHERE: u32 = u32::MAX;

impl Matcher {
    /// 🔁️ Starts a pass; the chain ring is allocated by the first one and reused, being sized for the largest pass.
    fn start(&mut self, width: usize, window: usize) {
        if self.previous.is_empty() {
            self.previous = vec![NOWHERE; window];
            self.head = vec![NOWHERE; 1 << HASH_BITS];
        }
        self.head.fill(NOWHERE);
        self.width = width;
        self.at = 0;
    }

    fn discard(&mut self, trash: &mut Vec<Vec<u32>>) {
        trash.extend([std::mem::take(&mut self.previous), std::mem::take(&mut self.head)].into_iter().filter(|table| !table.is_empty()));
    }

    fn hash(pixels: &Pages<u32>, at: usize) -> usize {
        let next = if at + 1 < pixels.len() { pixels.get(at + 1) } else { 0 };
        ((pixels.get(at).wrapping_mul(0x9e37_79b1) ^ next.wrapping_mul(0x85eb_ca6b)) >> (32 - HASH_BITS)) as usize
    }

    fn insert(&mut self, pixels: &Pages<u32>, at: usize) {
        let key = Self::hash(pixels, at);
        let slot = at % self.previous.len();
        self.previous[slot] = self.head[key];
        self.head[key] = at as u32;
    }

    fn length(pixels: &Pages<u32>, from: usize, at: usize, limit: usize) -> usize {
        if pixels.get(from) != pixels.get(at) {
            return 0;
        }
        let mut length = 0;
        while length < limit {
            let (left, right) = (pixels.run(from + length), pixels.run(at + length));
            let count = left.len().min(right.len()).min(limit - length);
            let same = left[..count].iter().zip(&right[..count]).take_while(|(a, b)| a == b).count();
            length += same;
            if same < count {
                break;
            }
        }
        length
    }

    fn find(&self, pixels: &Pages<u32>, at: usize) -> (usize, usize) {
        let limit = MAXIMUM_MATCH.min(pixels.len() - at);
        let (mut best, mut distance) = (0, 0);
        for near in [1, self.width] {
            if near > at {
                continue;
            }
            let length = Self::length(pixels, at - near, at, limit);
            if length > best {
                (best, distance) = (length, near);
            }
        }
        let mut from = self.head[Self::hash(pixels, at)];
        let mut tries = 0;
        while from != NOWHERE && at - (from as usize) < self.previous.len() && tries < CHAIN && best < limit {
            let start = from as usize;
            if pixels.get(start + best) == pixels.get(at + best) {
                let length = Self::length(pixels, start, at, limit);
                if length > best {
                    (best, distance) = (length, at - start);
                }
            }
            let before = self.previous[start % self.previous.len()];
            if before == NOWHERE || before >= from {
                break;
            }
            from = before;
            tries += 1;
        }
        (best, distance)
    }

    /// ▶️ The pixels the next token covers: 1 for a literal, else a copy at `distance`.
    fn step(&mut self, pixels: &Pages<u32>) -> usize {
        let at = self.at;
        let (mut best, distance) = self.find(pixels, at);
        self.insert(pixels, at);
        if best >= MINIMUM_MATCH && at + 1 < pixels.len() && self.find(pixels, at + 1).0 > best + 1 {
            best = 0;
        }
        let taken = if best >= MINIMUM_MATCH { best } else { 1 };
        for next in at + 1..at + taken {
            self.insert(pixels, next);
        }
        self.distance = distance;
        self.at += taken;
        taken
    }
}

/// 🧭️ The smallest of the 120 two-dimensional distance codes standing for each nearby pixel distance.
fn plane_codes(width: usize) -> HashMap<usize, usize> {
    let mut map = HashMap::new();
    for (index, &(x, y)) in PLANE.iter().enumerate() {
        let distance = (i64::from(x) + i64::from(y) * width as i64).max(1) as usize;
        map.entry(distance).or_insert(index + 1);
    }
    map
}

fn distance_code(plane: &HashMap<usize, usize>, distance: usize) -> usize {
    plane.get(&distance).copied().unwrap_or(distance + 120)
}

fn channels(pixel: u32) -> [u8; 4] {
    pixel.to_le_bytes()
}

fn combine(a: u32, b: u32, each: impl Fn(u8, u8) -> u8) -> u32 {
    let (a, b) = (channels(a), channels(b));
    u32::from_le_bytes(std::array::from_fn(|at| each(a[at], b[at])))
}

fn average(a: u32, b: u32) -> u32 {
    (a & b) + (((a ^ b) & 0xfefe_fefe) >> 1)
}

fn distance_to(a: u32, b: u32) -> u32 {
    channels(a).iter().zip(channels(b)).map(|(&left, right)| u32::from(left.abs_diff(right))).sum()
}

fn difference(a: u32, b: u32) -> u32 {
    combine(a, b, u8::wrapping_sub)
}

/// 🔮️ The fourteen VP8L predictors over the pixel's left, top, top-right and top-left neighbours.
fn predict(mode: u8, left: u32, top: u32, right: u32, corner: u32) -> u32 {
    let clamp = |value: i32| value.clamp(0, 255) as u8;
    match mode {
        0 => 0xff00_0000,
        1 => left,
        2 => top,
        3 => right,
        4 => corner,
        5 => average(average(left, right), top),
        6 => average(left, corner),
        7 => average(left, top),
        8 => average(corner, top),
        9 => average(top, right),
        10 => average(average(left, corner), average(top, right)),
        11 => {
            if distance_to(top, corner) < distance_to(left, corner) {
                left
            } else {
                top
            }
        }
        12 => {
            let (l, t, c) = (channels(left), channels(top), channels(corner));
            u32::from_le_bytes(std::array::from_fn(|channel| clamp(i32::from(l[channel]) + i32::from(t[channel]) - i32::from(c[channel]))))
        }
        _ => combine(average(left, top), corner, |a, b| clamp(i32::from(a) + (i32::from(a) - i32::from(b)) / 2)),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Palette,
    Predictor,
    None,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Receive,
    Plan,
    Index,
    Birth,
    Predict,
    Match,
    Weigh,
    Head,
    Emit,
    Release,
    Done,
}

struct Choice {
    kind: Kind,
    width: usize,
    counts: Histogram,
    bits: u64,
}

fn pixels_of<'a>(kind: Kind, indexed: &'a Pages<u32>, residual: &'a Pages<u32>, green: &'a Pages<u32>) -> &'a Pages<u32> {
    match kind {
        Kind::Palette => indexed,
        Kind::Predictor => residual,
        Kind::None => green,
    }
}

/// 📤️ Resumable encoder of one `width` x `height` RGBA8 image: push the rows in bands, then advance until done and take the file page by page.
/// Work is counted in pixels per pass. Working memory is at most 12 bytes per pixel plus 2 MiB plus the file. No buffer exceeds one mebibyte
/// ([`WEBP_BUFFERS`]); one `advance` releases at most one of them and works through at most 65536 pixels.
pub struct WebpEncodeJob {
    phase: Phase,
    at: usize,
    token: usize,
    rows: usize,
    completed: usize,
    total: usize,
    width: usize,
    height: usize,
    transform: WebpTransform,
    queue: VecDeque<Kind>,
    kind: Kind,
    colours: Option<HashSet<u32>>,
    palette: Vec<u32>,
    green: Pages<u32>,
    residual: Pages<u32>,
    indexed: Pages<u32>,
    /// 🧾️ The tokens of the last pipeline's pass, kept so that writing it needs no second match when it wins.
    tokens: Option<Pages<u32>>,
    modes: Vec<u8>,
    opaque: bool,
    matcher: Matcher,
    plane: HashMap<usize, usize>,
    trials: Vec<Histogram>,
    winner: Option<(u64, Histogram)>,
    best: Option<Choice>,
    writer: BitWriter,
    codes: Vec<Code>,
    cache: Vec<u32>,
    trash: Vec<Vec<u32>>,
    trash_bytes: Vec<Vec<u8>>,
    finished: bool,
    cancelled: bool,
}

impl WebpEncodeJob {
    pub fn new(width: u32, height: u32, transform: WebpTransform) -> Result<Self, WebpRefusal> {
        let pixels = u64::from(width) * u64::from(height);
        if width == 0 || height == 0 || width > WEBP_MAXIMUM_SIDE || height > WEBP_MAXIMUM_SIDE || pixels > WEBP_MAXIMUM_PIXELS {
            return Err(WebpRefusal::Extent);
        }
        let pixels = pixels as usize;
        let passes = match transform {
            WebpTransform::Auto => 7,
            WebpTransform::Palette => 5,
            WebpTransform::Predictor => 4,
            WebpTransform::None => 3,
        };
        Ok(Self {
            phase: Phase::Receive,
            at: 0,
            token: 0,
            rows: 0,
            completed: 0,
            total: pixels * passes,
            width: width as usize,
            height: height as usize,
            transform,
            queue: VecDeque::new(),
            kind: Kind::None,
            colours: matches!(transform, WebpTransform::Auto | WebpTransform::Palette).then(HashSet::new),
            palette: Vec::new(),
            green: Pages::zeroed(pixels),
            residual: Pages::new(),
            indexed: Pages::new(),
            tokens: None,
            modes: Vec::new(),
            opaque: true,
            matcher: Matcher::default(),
            plane: HashMap::new(),
            trials: Vec::new(),
            winner: None,
            best: None,
            writer: BitWriter::default(),
            codes: Vec::new(),
            cache: Vec::new(),
            trash: Vec::new(),
            trash_bytes: Vec::new(),
            finished: false,
            cancelled: false,
        })
    }

    /// 🛑️ Stops the job; further `advance` calls release one buffer each until [`WebpEncodeJob::released`].
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.colours = None;
        self.green.discard(&mut self.trash);
        self.residual.discard(&mut self.trash);
        self.indexed.discard(&mut self.trash);
        if let Some(mut tokens) = self.tokens.take() {
            tokens.discard(&mut self.trash);
        }
        self.matcher.discard(&mut self.trash);
        self.writer.bytes.discard(&mut self.trash_bytes);
        self.best = None;
        self.winner = None;
        self.trials = Vec::new();
    }

    pub fn released(&self) -> bool {
        self.trash.is_empty() && self.trash_bytes.is_empty()
    }

    /// ⚖️ Bytes allocated for the paged arrays, the match tables, the file and what waits for release; a caller meters a step by the difference.
    pub fn held_bytes(&self) -> usize {
        let words = self.trash.iter().chain([&self.matcher.head, &self.matcher.previous]).map(|table| table.capacity() * 4).sum::<usize>();
        let bytes = self.trash_bytes.iter().map(Vec::capacity).sum::<usize>();
        words + bytes + self.green.held_bytes() + self.residual.held_bytes() + self.indexed.held_bytes() + self.tokens.as_ref().map_or(0, Pages::held_bytes) + self.writer.bytes.held_bytes()
    }

    pub fn progress(&self) -> WebpEncodeProgress {
        WebpEncodeProgress { completed: self.completed, total: self.total, done: self.phase == Phase::Done && !self.cancelled, cancelled: self.cancelled }
    }

    /// 🧾️ Rows received so far; the job waits for all of them.
    pub fn received_rows(&self) -> u32 {
        self.rows as u32
    }

    /// 📥️ Copies the next packed RGBA8 rows into the job. A band holds at most 1 MiB, starts at [`WebpEncodeJob::received_rows`] and, unless it
    /// ends the image, holds a multiple of eight rows. It allocates at most one page.
    pub fn push_rows(&mut self, band: &[u8], first_row: u32) -> Result<(), WebpRefusal> {
        let stride = self.width * 4;
        let (rows, first) = (band.len() / stride, first_row as usize);
        if self.cancelled || self.phase != Phase::Receive || first != self.rows || rows == 0 || band.len() % stride != 0 || band.len() > WEBP_MAXIMUM_BAND_BYTES || first + rows > self.height || (rows % 8 != 0 && first + rows != self.height) {
            return Err(WebpRefusal::Band);
        }
        for (offset, source) in band.chunks_exact(4).enumerate() {
            let at = first * self.width + offset;
            if at % Pages::<u32>::ITEMS == 0 {
                self.green.grow();
            }
            let [red, green, blue, alpha] = [source[0], source[1], source[2], source[3]];
            self.opaque &= alpha == 255;
            let pixel = u32::from_le_bytes([blue.wrapping_sub(green), green, red.wrapping_sub(green), alpha]);
            self.green.set(at, pixel);
            if let Some(colours) = &mut self.colours {
                colours.insert(pixel);
                if colours.len() > 256 {
                    self.colours = None;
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

    /// ▶️ Releases one buffer, births one page, or performs about `maximum` (at most 65536) pixels of work; one block or match may overshoot.
    pub fn advance(&mut self, maximum: usize) -> WebpEncodeProgress {
        if self.trash.pop().is_some() || self.trash_bytes.pop().is_some() {
            self.complete();
            return self.progress();
        }
        let budget = maximum.min(WEBP_MAXIMUM_TURN);
        let mut spent = 0;
        while !self.cancelled && spent < budget {
            let before = self.phase;
            let units = match before {
                Phase::Receive | Phase::Release | Phase::Done => break,
                Phase::Plan => self.plan(),
                Phase::Index => self.index(budget - spent),
                Phase::Birth => self.birth(),
                Phase::Predict => self.predict_block(),
                Phase::Match => self.measure(budget - spent),
                Phase::Weigh => self.weigh(),
                Phase::Head => self.head(),
                Phase::Emit => self.emit(budget - spent),
            };
            spent += units;
            self.completed = (self.completed + units).min(self.total - 1);
            if !self.released() || before == Phase::Birth {
                break;
            }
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

    /// 📏️ Bytes already written into private pages, before the finished file is exposed.
    pub fn buffered_length(&self) -> usize {
        self.writer.bytes.len()
    }

    /// 🔢️ Bytes of the finished file; 0 until done.
    pub fn output_length(&self) -> usize {
        if self.finished {
            self.writer.bytes.len()
        } else {
            0
        }
    }

    /// 📤️ Hands over the next page of the finished file, at most 1 MiB; `None` before the end and after the last page.
    pub fn take_page(&mut self) -> Option<Vec<u8>> {
        if self.phase != Phase::Done || self.cancelled {
            return None;
        }
        self.writer.bytes.pop_front()
    }

    fn bundle_bits(&self) -> u32 {
        match self.palette.len() {
            0..=2 => 3,
            3..=4 => 2,
            5..=16 => 1,
            _ => 0,
        }
    }

    fn bundled_width(&self) -> usize {
        self.width.div_ceil(1 << self.bundle_bits())
    }

    /// 🗺️ The pipelines to be measured, in order, and the sorted palette when the colours fit.
    fn plan(&mut self) -> usize {
        if let Some(colours) = self.colours.take() {
            self.palette = colours
                .into_iter()
                .map(|pixel| {
                    let [blue, green, red, alpha] = pixel.to_le_bytes();
                    u32::from_le_bytes([blue.wrapping_add(green), green, red.wrapping_add(green), alpha])
                })
                .collect();
            self.palette.sort_unstable();
            self.indexed = Pages::zeroed(self.bundled_width() * self.height);
            self.queue.push_back(Kind::Palette);
        }
        if matches!(self.transform, WebpTransform::Auto | WebpTransform::Predictor) {
            self.queue.push_back(Kind::Predictor);
        }
        if matches!(self.transform, WebpTransform::Auto | WebpTransform::None) || self.queue.is_empty() {
            self.queue.push_back(Kind::None);
        }
        self.begin();
        1
    }

    /// 🚪️ Opens the next pipeline: its pixels are born first.
    fn begin(&mut self) {
        self.kind = self.queue.pop_front().unwrap_or(Kind::None);
        self.at = 0;
        if self.kind == Kind::None {
            self.match_pass();
            return;
        }
        if self.kind == Kind::Predictor {
            self.residual = Pages::zeroed(self.green.len());
            self.modes = vec![0; self.width.div_ceil(1 << BLOCK_BITS) * self.height.div_ceil(1 << BLOCK_BITS)];
        }
        self.phase = Phase::Birth;
    }

    fn birth(&mut self) -> usize {
        if self.kind == Kind::Palette {
            if self.indexed.grow() {
                self.phase = Phase::Index;
            }
        } else if self.residual.grow() {
            self.phase = Phase::Predict;
        }
        1
    }

    fn index(&mut self, budget: usize) -> usize {
        let (width, across, bits) = (self.width, self.bundled_width(), self.bundle_bits());
        let (depth, mask) = (8_usize >> bits, (1_usize << bits) - 1);
        let slots: HashMap<u32, u32> = self
            .palette
            .iter()
            .enumerate()
            .map(|(index, &colour)| {
                let [blue, green, red, alpha] = colour.to_le_bytes();
                (u32::from_le_bytes([blue.wrapping_sub(green), green, red.wrapping_sub(green), alpha]), index as u32)
            })
            .collect();
        let (from, to) = (self.at, self.green.len().min(self.at.saturating_add(budget)));
        for at in from..to {
            let x = at % width;
            let target = (at / width) * across + (x >> bits);
            let bundle = self.indexed.get(target) | 0xff00_0000 | (slots[&self.green.get(at)] << (8 + (x & mask) * depth));
            self.indexed.set(target, bundle);
        }
        self.at = to;
        if to == self.green.len() {
            self.match_pass();
        }
        to - from
    }

    /// 🧱️ Chooses one block's mode on a copy of its rows and their left, top and top-right neighbours.
    fn predict_block(&mut self) -> usize {
        let width = self.width;
        let across = width.div_ceil(1 << BLOCK_BITS);
        let (left, top) = ((self.at % across) << BLOCK_BITS, (self.at / across) << BLOCK_BITS);
        let (right, bottom) = (width.min(left + (1 << BLOCK_BITS)), self.height.min(top + (1 << BLOCK_BITS)));
        let mut lines = [0_u32; LINE * ((1 << BLOCK_BITS) + 1)];
        for y in top.saturating_sub(1)..bottom {
            let row = (y + 1 - top) * LINE;
            self.green.read((y * width + left) as isize - 1, &mut lines[row..row + LINE]);
        }
        let guess = |mode: u8, at: usize| predict(mode, lines[at - 1], lines[at - LINE], lines[at - LINE + 1], lines[at - LINE - 1]);
        let (mut chosen, mut least) = (0, u32::MAX);
        for mode in 0..14_u8 {
            let mut cost = 0_u32;
            let mut y = top.max(1);
            while y < bottom && cost < least {
                for x in left.max(1)..right {
                    let at = (y + 1 - top) * LINE + x + 1 - left;
                    for value in difference(lines[at], guess(mode, at)).to_le_bytes() {
                        cost += u32::from(value.min(value.wrapping_neg()));
                    }
                }
                y += 1;
            }
            if cost < least {
                (chosen, least) = (mode, cost);
            }
        }
        self.modes[self.at] = chosen;
        for y in top..bottom {
            for x in left..right {
                let at = (y + 1 - top) * LINE + x + 1 - left;
                let predicted = match (x, y) {
                    (0, 0) => 0xff00_0000,
                    (_, 0) => lines[at - 1],
                    (0, _) => lines[at - LINE],
                    _ => guess(chosen, at),
                };
                self.residual.set(y * width + x, difference(lines[at], predicted));
            }
        }
        self.at += 1;
        if self.at == self.modes.len() {
            self.match_pass();
        }
        (right - left) * (bottom - top)
    }

    fn match_pass(&mut self) {
        let width = if self.kind == Kind::Palette { self.bundled_width() } else { self.width };
        let length = pixels_of(self.kind, &self.indexed, &self.residual, &self.green).len();
        self.plane = plane_codes(width);
        self.matcher.start(width, WINDOW.min(self.green.len()));
        self.trials = CACHE_CHOICES.into_iter().map(Histogram::new).collect();
        self.tokens = self.queue.is_empty().then(|| Pages::zeroed(length));
        self.token = 0;
        self.phase = Phase::Match;
    }

    /// 📊️ One match pass that only counts symbols, once per colour cache choice.
    fn measure(&mut self, budget: usize) -> usize {
        let pixels = pixels_of(self.kind, &self.indexed, &self.residual, &self.green);
        let mut units = 0;
        while self.matcher.at < pixels.len() && units < budget {
            let from = self.matcher.at;
            let length = self.matcher.step(pixels);
            units += length;
            if let Some(tokens) = &mut self.tokens {
                if self.token % Pages::<u32>::ITEMS == 0 {
                    tokens.grow();
                }
                tokens.set(self.token, if length == 1 { 0 } else { ((length << 19) | self.matcher.distance) as u32 });
                self.token += 1;
            }
            if length == 1 {
                let pixel = pixels.get(from);
                for trial in &mut self.trials {
                    trial.literal(pixel);
                }
                continue;
            }
            let (length_symbol, length_bits, _) = prefix(length);
            let (distance_symbol, distance_bits, _) = prefix(distance_code(&self.plane, self.matcher.distance));
            for trial in &mut self.trials {
                trial.tables[0][256 + length_symbol] += 1;
                trial.tables[4][distance_symbol] += 1;
                trial.extra += u64::from(length_bits + distance_bits);
                if trial.cache_bits != 0 {
                    for at in from..from + length {
                        let pixel = pixels.get(at);
                        trial.cache[slot(pixel, trial.cache_bits)] = pixel;
                    }
                }
            }
        }
        if self.matcher.at == pixels.len() {
            self.phase = Phase::Weigh;
        }
        units
    }

    /// 🗑️ Queues the pixels of a pipeline that lost, page by page.
    fn drop_pipeline(&mut self, kind: Kind) {
        match kind {
            Kind::Palette => self.indexed.discard(&mut self.trash),
            Kind::Predictor => self.residual.discard(&mut self.trash),
            Kind::None => {}
        }
    }

    /// ⚖️ Sizes the file of one cache choice per step, then keeps the pipeline if it beats the best so far and drops the loser's pixels.
    fn weigh(&mut self) -> usize {
        if !self.trials.is_empty() {
            let counts = self.trials.remove(0);
            let mut scratch = BitCounter::default();
            self.transforms(&mut scratch, self.kind);
            let mut bits = counts.extra + if counts.cache_bits != 0 { 4 } else { 0 };
            for table in &counts.tables {
                let code = write_code(&mut scratch, table);
                bits += table.iter().zip(&code.lengths).map(|(&frequency, &length)| u64::from(frequency) * u64::from(length)).sum::<u64>();
            }
            bits += scratch.0;
            if self.winner.as_ref().is_none_or(|(least, _)| bits < *least) {
                self.winner = Some((bits, counts));
            }
        }
        if !self.trials.is_empty() {
            return 1;
        }
        let Some((bits, counts)) = self.winner.take() else { return 1 };
        if self.best.as_ref().is_none_or(|best| bits < best.bits) {
            if let Some(loser) = self.best.replace(Choice { kind: self.kind, width: self.matcher.width, counts, bits }) {
                self.drop_pipeline(loser.kind);
            }
        } else {
            if let Some(mut tokens) = self.tokens.take() {
                tokens.discard(&mut self.trash);
            }
            self.drop_pipeline(self.kind);
        }
        if self.queue.is_empty() {
            self.phase = Phase::Head;
        } else {
            self.begin();
        }
        1
    }

    /// 🧾️ The transform list of one pipeline, with the palette or the predictor modes as literal-only images.
    fn transforms(&self, writer: &mut impl BitSink, kind: Kind) {
        writer.put(1, 1);
        if kind == Kind::Palette {
            writer.put(3, 2);
            writer.put(self.palette.len() as u32 - 1, 8);
            let deltas: Vec<u32> = self.palette.iter().enumerate().map(|(index, &colour)| difference(colour, if index == 0 { 0 } else { self.palette[index - 1] })).collect();
            literal_image(writer, &deltas);
        } else {
            writer.put(2, 2);
            if kind == Kind::Predictor {
                writer.put(1, 1);
                writer.put(0, 2);
                writer.put(BLOCK_BITS as u32 - 2, 3);
                let modes: Vec<u32> = self.modes.iter().map(|&mode| 0xff00_0000 | (u32::from(mode) << 8)).collect();
                literal_image(writer, &modes);
            }
        }
        writer.put(0, 1);
    }

    fn head(&mut self) -> usize {
        let Some(best) = self.best.take() else { return 1 };
        let mut writer = BitWriter::default();
        for _ in 0..20 {
            writer.put(0, 8);
        }
        writer.put(0x2f, 8);
        writer.put(self.width as u32 - 1, 14);
        writer.put(self.height as u32 - 1, 14);
        writer.put(u32::from(!self.opaque), 1);
        writer.put(0, 3);
        self.transforms(&mut writer, best.kind);
        let cache_bits = best.counts.cache_bits;
        writer.put(u32::from(cache_bits != 0), 1);
        if cache_bits != 0 {
            writer.put(cache_bits, 4);
        }
        writer.put(0, 1);
        self.codes = best.counts.tables.iter().map(|table| write_code(&mut writer, table)).collect();
        self.cache = vec![0; best.counts.cache.len()];
        self.writer = writer;
        self.plane = plane_codes(best.width);
        if self.tokens.is_none() {
            self.matcher.start(best.width, WINDOW.min(self.green.len()));
        }
        self.at = 0;
        self.token = 0;
        if best.kind != Kind::None {
            self.green.discard(&mut self.trash);
        }
        self.best = Some(best);
        self.phase = Phase::Emit;
        1
    }

    /// ✍️ Writes the winner's tokens, taken from the kept pass or from a repeated match.
    fn emit(&mut self, budget: usize) -> usize {
        let Some(best) = &self.best else { return 0 };
        let pixels = pixels_of(best.kind, &self.indexed, &self.residual, &self.green);
        let (cache_bits, writer, codes) = (best.counts.cache_bits, &mut self.writer, &self.codes);
        let total = pixels.len();
        let mut units = 0;
        while self.at < total && units < budget {
            let from = self.at;
            let (length, distance) = match &self.tokens {
                Some(tokens) => {
                    let token = tokens.get(self.token) as usize;
                    self.token += 1;
                    ((token >> 19).max(1), token & (WINDOW - 1))
                }
                None => (self.matcher.step(pixels), self.matcher.distance),
            };
            self.at += length;
            units += length;
            if length == 1 {
                let pixel = pixels.get(from);
                if cache_bits != 0 {
                    let index = slot(pixel, cache_bits);
                    if self.cache[index] == pixel {
                        codes[0].write(writer, 280 + index);
                        continue;
                    }
                    self.cache[index] = pixel;
                }
                let [blue, green, red, alpha] = pixel.to_le_bytes();
                for (code, symbol) in codes.iter().zip([green, red, blue, alpha]) {
                    code.write(writer, usize::from(symbol));
                }
                continue;
            }
            let (length_symbol, length_bits, length_extra) = prefix(length);
            let (distance_symbol, distance_bits, distance_extra) = prefix(distance_code(&self.plane, distance));
            codes[0].write(writer, 256 + length_symbol);
            writer.put(length_extra, length_bits);
            codes[4].write(writer, distance_symbol);
            writer.put(distance_extra, distance_bits);
            if cache_bits != 0 {
                for at in from..from + length {
                    let pixel = pixels.get(at);
                    self.cache[slot(pixel, cache_bits)] = pixel;
                }
            }
        }
        if self.at == total {
            self.finish();
        }
        units
    }

    fn finish(&mut self) {
        self.writer.finish();
        let file = &mut self.writer.bytes;
        let payload = file.len() - 20;
        if payload & 1 != 0 {
            file.push(0);
        }
        let riff = (file.len() as u32 - 8).to_le_bytes();
        let size = (payload as u32).to_le_bytes();
        for (at, byte) in b"RIFF".iter().chain(&riff).chain(b"WEBPVP8L").chain(&size).enumerate() {
            file.set(at, *byte);
        }
        self.finished = true;
        self.green.discard(&mut self.trash);
        self.residual.discard(&mut self.trash);
        self.indexed.discard(&mut self.trash);
        if let Some(mut tokens) = self.tokens.take() {
            tokens.discard(&mut self.trash);
        }
        self.matcher.discard(&mut self.trash);
        self.best = None;
        self.phase = Phase::Release;
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
