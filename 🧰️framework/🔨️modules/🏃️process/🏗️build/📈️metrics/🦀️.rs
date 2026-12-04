//! 📈️ Reader of the multi-resolution metrics rings written by the TypeScript sampler. It reads the files `t0.ring`, `t1.ring`, ... of one directory into the merged, non-uniform series that `readSeriesV1` produces: dense recent, coarse old, no overlap. The format is documented in `./🧬️schema/🔣️.json` (`Ring` and `Point`); this crate uses the standard library only.

use std::{
    borrow::Cow,
    fmt,
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

#[path = "🪟️windows/🦀️.rs"]
mod windows;
pub use windows::{metric_window_totals, metric_window_totals_with};

const MAGIC: &[u8; 4] = b"SMRG";
const VERSION: u16 = 1;
const HEADER_BYTES: usize = 64;
const SLOT_BYTES: usize = 36;
const STAMP_BYTES: usize = 8;
const MAXIMUM_METRICS: usize = 4096;
const MAXIMUM_TIERS: u16 = 16;

/// 📍️ One point of a merged series: the bucket `[start, start + width)` of tier `tier` with its `count`, `min`, `max`, `sum` (mean is `sum / count`) and `last`. A `partial` point is a coarse bucket that straddles the start of the finer tier's coverage: `width` is only its visible part before that start, the statistics are those of the whole bucket. @see ./🧬️schema/🔣️.json
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub start: u64,
    pub width: u64,
    pub tier: u16,
    pub count: u32,
    pub min: f64,
    pub max: f64,
    pub sum: f64,
    pub last: f64,
    pub partial: bool,
}

/// 🗂️ The merged series of the requested metrics, in the column order of the files, each metric with its points ordered by start. Metrics without a point are listed with an empty vector.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub from_ms: u64,
    pub to_ms: u64,
    pub metrics: Vec<(String, Vec<Point>)>,
}

/// 🚫️ Why a series could not be read; the texts are English first, German second.
#[derive(Debug)]
pub enum MetricsError {
    Range { from_ms: u64, to_ms: u64 },
    Unknown(Vec<String>),
    Io(io::Error),
}

impl fmt::Display for MetricsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Range { from_ms, to_ms } => write!(
                formatter,
                "The range from {from_ms} to {to_ms} is empty or reversed. / Der Bereich von {from_ms} bis {to_ms} ist leer oder umgekehrt."
            ),
            Self::Unknown(ids) => write!(
                formatter,
                "The metric ids {0} are not in the rings. / Die Metrik-Kennungen {0} stehen nicht in den Ringen.",
                ids.join(", ")
            ),
            Self::Io(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for MetricsError {}

impl From<io::Error> for MetricsError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

struct Header {
    index: u16,
    bucket_ms: u64,
    buckets: u64,
    row_bytes: usize,
    data_offset: u64,
    head: u64,
    digest: u64,
    ids: Vec<String>,
}

struct Tier {
    file: File,
    header: Header,
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from(u32_at(bytes, at)) | (u64::from(u32_at(bytes, at + 4)) << 32)
}

fn f64_at(bytes: &[u8], at: usize) -> f64 {
    let mut raw = [0_u8; 8];
    raw.copy_from_slice(&bytes[at..at + 8]);
    f64::from_le_bytes(raw)
}

fn read_at(file: &mut File, at: u64, length: usize) -> io::Result<Vec<u8>> {
    let mut buffer = vec![0_u8; length];
    file.seek(SeekFrom::Start(at))?;
    file.read_exact(&mut buffer)?;
    Ok(buffer)
}

fn digest(raw: &[u8]) -> u64 {
    raw.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3))
}

fn read_header(file: &mut File, observed_length: Option<u64>) -> Option<Header> {
    let mut prefix = [0; 4096];
    let mut length = file.read(&mut prefix).ok()?;
    if length < HEADER_BYTES {
        file.read_exact(&mut prefix[length..HEADER_BYTES]).ok()?;
        length = HEADER_BYTES;
    }
    let fixed = &prefix[..HEADER_BYTES];
    if &fixed[..4] != MAGIC || u16::from_le_bytes([fixed[4], fixed[5]]) != VERSION {
        return None;
    }
    let metrics = u32_at(&fixed, 16) as usize;
    let ids_bytes = u32_at(&fixed, 20) as usize;
    let row_bytes = u32_at(&fixed, 24) as usize;
    let data_offset = u64::from(u32_at(&fixed, 28));
    let buckets = u64::from(u32_at(&fixed, 12));
    let bucket_ms = u64::from(u32_at(&fixed, 8));
    if metrics > MAXIMUM_METRICS || ids_bytes > MAXIMUM_METRICS * 65 || row_bytes != 2 * STAMP_BYTES + metrics * SLOT_BYTES || buckets == 0 || bucket_ms == 0 || data_offset < (HEADER_BYTES + ids_bytes) as u64 {
        return None;
    }
    let file_length = observed_length.or_else(|| file.metadata().ok().map(|facts| facts.len()))?;
    if file_length != data_offset + buckets * row_bytes as u64 { return None; }
    let mut remainder = Vec::new();
    let raw = if HEADER_BYTES + ids_bytes <= length {
        &prefix[HEADER_BYTES..HEADER_BYTES + ids_bytes]
    } else {
        remainder.resize(ids_bytes, 0);
        let already = length - HEADER_BYTES;
        remainder[..already].copy_from_slice(&prefix[HEADER_BYTES..length]);
        file.read_exact(&mut remainder[already..]).ok()?;
        &remainder
    };
    let ids: Vec<String> = if metrics == 0 { Vec::new() } else { std::str::from_utf8(raw).ok()?.split('\n').map(str::to_owned).collect() };
    if ids.len() != metrics { return None; }
    Some(Header {
        index: u16::from_le_bytes([fixed[6], fixed[7]]),
        bucket_ms,
        buckets,
        row_bytes,
        data_offset,
        head: u64_at(&fixed, 40),
        digest: digest(raw),
        ids,
    })
}

fn row_start(buffer: &[u8], at: usize, header: &Header, expected: Option<u64>) -> u64 {
    let start = u64_at(buffer, at);
    let tail = u64_at(buffer, at + header.row_bytes - STAMP_BYTES);
    if start == 0 || start != tail || start % header.bucket_ms != 0 || expected.is_some_and(|wanted| wanted != start) {
        return 0;
    }
    start
}

struct RingRows<'a> {
    file: &'a mut File,
    header: &'a Header,
    body: Option<Vec<u8>>,
}

impl<'a> RingRows<'a> {
    fn new(file: &'a mut File, header: &'a Header, from: u64, to: u64, bulk: bool) -> Self {
        let size = usize::try_from(header.buckets).ok().and_then(|buckets| buckets.checked_mul(header.row_bytes));
        let expected = header.head.min(to.saturating_sub(header.bucket_ms)).saturating_sub(from) / header.bucket_ms + 1;
        let body = size.filter(|size| bulk && header.head > 0 && *size <= 8 * 1024 * 1024 && expected >= header.buckets - header.buckets / 8)
            .and_then(|size| read_at(file, header.data_offset, size).ok());
        Self { file, header, body }
    }

    fn range(&mut self, first: usize, count: usize) -> io::Result<Cow<'_, [u8]>> {
        let width = self.header.row_bytes;
        let start = first * width;
        let length = count * width;
        match &self.body {
            Some(body) => Ok(Cow::Borrowed(&body[start..start + length])),
            None => read_at(self.file, self.header.data_offset + start as u64, length).map(Cow::Owned),
        }
    }

    fn row(&mut self, start: u64) -> bool {
        let header = self.header;
        let index = (start / header.bucket_ms % header.buckets) as usize;
        self.range(index, 1).is_ok_and(|bytes| row_start(&bytes, 0, header, Some(start)) != 0)
    }

    fn scan_head(&mut self) -> u64 {
        let header = self.header;
        let Ok(buffer) = self.range(0, header.buckets as usize) else { return 0 };
        let mut head = 0;
        for index in 0..header.buckets as usize {
            let start = row_start(&buffer, index * header.row_bytes, header, None);
            if start > head && (start / header.bucket_ms % header.buckets) as usize == index {
                head = start;
            }
        }
        head
    }

    fn head(&mut self) -> u64 {
        let header = self.header;
        let mut head = header.head;
        if head == 0 || head % header.bucket_ms != 0 { return self.scan_head(); }
        let index = head / header.bucket_ms % header.buckets;
        let adjacent = head.checked_add(header.bucket_ms).filter(|_| index + 1 < header.buckets).and_then(|next|
            self.range(index as usize, 2).ok().map(|pair| (next, row_start(&pair, 0, header, Some(head)), row_start(&pair, header.row_bytes, header, Some(next)))));
        if let Some((next, current, committed)) = adjacent {
            if current == 0 { return self.scan_head(); }
            if committed == 0 { return head; }
            head = next;
        } else if !self.row(head) {
            return self.scan_head();
        }
        for _ in 0..header.buckets {
            let Some(next) = head.checked_add(header.bucket_ms) else { break; };
            if !self.row(next) { break; }
            head = next;
        }
        head
    }
}

/// 🗃️ Observes the bounded list of canonical ring tiers, sorted by tier number.
pub fn ring_tiers(directory: &Path) -> Option<Vec<u16>> {
    let mut tiers = Vec::new();
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Some(tiers),
        Err(_) => return None,
    };
    for (count, entry) in entries.enumerate() {
        if count == usize::from(MAXIMUM_TIERS) * 4 { return None; }
        let name = entry.ok()?.file_name();
        let Some(index) = name.to_str().and_then(|name| name.strip_prefix('t')?.strip_suffix(".ring")?.parse::<u16>().ok()) else { continue };
        if index < MAXIMUM_TIERS && name == format!("t{index}.ring").as_str() { tiers.push(index); }
    }
    tiers.sort_unstable();
    Some(tiers)
}

/// 📂️ A physical ring stream whose validated source length may precede local witness metadata.
pub struct RingInput {
    file: File,
    source_length: Option<u64>,
}

impl RingInput {
    /// 📏️ Reads exactly the given physical ring extent from the beginning of a local observation.
    pub fn from_observation(file: File, source_length: u64) -> Self { Self { file, source_length: Some(source_length) } }
}

impl From<File> for RingInput {
    fn from(file: File) -> Self { Self { file, source_length: None } }
}

fn discover<'a>(directory: &'a Path, mut open: impl FnMut(&Path, u16) -> io::Result<RingInput> + 'a) -> impl Iterator<Item=Tier> + 'a {
    let mut digest = None;
    ring_tiers(directory).unwrap_or_else(|| (0..MAXIMUM_TIERS).collect()).into_iter().filter_map(move |index| {
        let RingInput { mut file, source_length } = open(&directory.join(format!("t{index}.ring")), index).ok()?;
        let header = read_header(&mut file, source_length)?;
        if header.index != index || digest.is_some_and(|known| known != header.digest) { return None; }
        digest = Some(header.digest);
        Some(Tier { file, header })
    })
}

struct Chunk {
    tier: u16,
    rows: Vec<(u64, u64, bool, Vec<[f64; 5]>)>,
}

fn slots_of(buffer: &[u8], at: usize, columns: &[usize]) -> Vec<[f64; 5]> {
    columns.iter()
        .map(|metric| {
            let slot = at + STAMP_BYTES + metric * SLOT_BYTES;
            let count = u32_at(buffer, slot);
            if count == 0 {
                [0.0; 5]
            } else {
                [f64::from(count), f64_at(buffer, slot + 4), f64_at(buffer, slot + 12), f64_at(buffer, slot + 20), f64_at(buffer, slot + 28)]
            }
        })
        .collect()
}

/// 📖️ Reads `[from_ms, to_ms)` from the ring files of `directory` as one merged series: the finest tier answers the newest part, each coarser tier only the part older than the oldest row of the finer ones, so points never overlap and get coarser with age. `ids` narrows the metrics (all by default). Missing or foreign tier files are skipped, a directory without rings gives an empty series. It is the same reading as `readSeriesV1` of the TypeScript sampler and the Python oracle. @see https://doc.rust-lang.org/std/fs/struct.File.html
pub fn read_series(directory: &Path, from_ms: u64, to_ms: u64, ids: Option<&[String]>) -> Result<Series, MetricsError> {
    let selection = ids.map_or(Selection::All, Selection::Required);
    read_series_with(directory, from_ms, to_ms, selection, false, |path, _| File::open(path).map(RingInput::from))
}

/// 🧺️ Projects the requested metrics published by this ring set in request order, omitting unavailable IDs.
pub fn read_available_series(directory: &Path, from_ms: u64, to_ms: u64, ids: &[String]) -> Result<Series, MetricsError> {
    read_series_with(directory, from_ms, to_ms, Selection::Published(ids), false, |path, _| File::open(path).map(RingInput::from))
}

enum Selection<'a> { All, Required(&'a [String]), Published(&'a [String]) }

fn read_series_with(directory: &Path, from_ms: u64, to_ms: u64, selection: Selection<'_>, contained_windows: bool, open: impl FnMut(&Path, u16) -> io::Result<RingInput>) -> Result<Series, MetricsError> {
    if to_ms <= from_ms {
        return Err(MetricsError::Range { from_ms, to_ms });
    }
    let mut tiers = discover(directory, open).peekable();
    let known: Vec<String> = tiers.peek().map(|first| first.header.ids.clone()).unwrap_or_default();
    let requested = match selection { Selection::All => &known, Selection::Required(ids) | Selection::Published(ids) => ids };
    let mut wanted = Vec::new();
    let mut columns = Vec::new();
    let mut unknown = Vec::new();
    for id in requested {
        if let Some(column) = known.iter().position(|candidate| candidate == id) {
            wanted.push(id);
            columns.push(column);
        } else if matches!(selection, Selection::Required(_)) {
            unknown.push(id.clone());
        }
    }
    if !unknown.is_empty() { return Err(MetricsError::Unknown(unknown)); }
    if wanted.is_empty() && matches!(selection, Selection::Published(_)) {
        return Ok(Series { from_ms, to_ms, metrics: Vec::new() });
    }
    let mut chunks: Vec<Chunk> = Vec::new();
    let mut boundary = to_ms;
    let mut covered = false;
    while !contained_windows || !covered || boundary > from_ms {
        let Some(mut tier) = tiers.next() else { break };
        let width = tier.header.bucket_ms;
        let mut source = RingRows::new(&mut tier.file, &tier.header, from_ms, boundary, contained_windows);
        let head = source.head();
        if head == 0 {
            continue;
        }
        let horizon = head.saturating_add(width).saturating_sub(tier.header.buckets * width);
        let low = (from_ms / width * width).max(horizon);
        if boundary < width {
            continue;
        }
        let straddle = if covered && boundary % width != 0 { Some(boundary / width * width) } else { None };
        let high = head.min(straddle.unwrap_or((boundary - width) / width * width));
        if high < low {
            continue;
        }
        let count = ((high - low) / width + 1) as usize;
        let row_bytes = tier.header.row_bytes;
        let first = (low / width % tier.header.buckets) as usize;
        let run = count.min(tier.header.buckets as usize - first);
        let mut rows = Vec::new();
        for (physical, steps) in [(first, 0..run), (0, run..count)] {
            if steps.is_empty() { continue; }
            let buffer = source.range(physical, steps.len())?;
            for (index, step) in steps.enumerate() {
                let start = low + step as u64 * width;
                let at = index * row_bytes;
                if row_start(&buffer, at, &tier.header, Some(start)) != 0 {
                    let clipped = straddle == Some(start);
                    rows.push((start, if clipped { boundary - start } else { width }, clipped, slots_of(&buffer, at, &columns)));
                }
            }
        }
        if let Some((oldest, ..)) = rows.first() {
            boundary = boundary.min(*oldest);
            covered = true;
            chunks.push(Chunk { tier: tier.header.index, rows });
        }
    }
    let metrics = wanted
        .into_iter()
        .enumerate()
        .map(|(column, id)| {
            let points = chunks
                .iter()
                .rev()
                .flat_map(|chunk| {
                    chunk.rows.iter().filter_map(move |(start, visible, partial, slots)| {
                        let [count, min, max, sum, last] = slots[column];
                        (count > 0.0).then_some(Point { start: *start, width: *visible, tier: chunk.tier, count: count as u32, min, max, sum, last, partial: *partial })
                    })
                })
                .collect();
            (id.clone(), points)
        })
        .collect();
    Ok(Series { from_ms, to_ms, metrics })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_columns_use_the_same_physical_ring_discovery() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🧫️fixtures/🏅️golden");
        let cases = fs::read_to_string(directory.join("selection.tsv")).unwrap();
        let (raw, published) = cases.lines().next().unwrap().split_once('\t').unwrap();
        let ids = |source: &str| source.split(',').map(str::to_owned).collect::<Vec<_>>();
        let observe = |selection| {
            let mut opened = Vec::new();
            let result = read_series_with(&directory, 0, u64::MAX / 2, selection, false, |path, tier| {
                opened.push(tier);
                File::open(path).map(RingInput::from)
            });
            (result, opened)
        };
        let requested = ids(raw);
        let available = ids(published);
        let (projected, opened) = observe(Selection::Published(&requested));
        let (strict_error, rejected_opened) = observe(Selection::Required(&requested));
        let (strict_retry, retried_opened) = observe(Selection::Required(&available));
        assert!(matches!(strict_error, Err(MetricsError::Unknown(_))));
        assert_eq!(rejected_opened, [0]);
        assert_eq!(retried_opened, opened);
        assert_eq!(opened, ring_tiers(&directory).unwrap());
        assert_eq!(projected.unwrap(), strict_retry.unwrap());
    }
}
