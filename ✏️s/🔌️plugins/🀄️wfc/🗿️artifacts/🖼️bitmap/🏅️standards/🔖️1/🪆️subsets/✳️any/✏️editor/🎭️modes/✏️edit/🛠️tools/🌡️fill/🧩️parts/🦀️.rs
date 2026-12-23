//! 🧩️ Fill ticks carry only the pixels that changed, as packed records split into parts that fit one tick; the finished result
//! travels in parts too when one message would be too large.

use super::BitmapFillPayload;
use crate::standards::v1::subsets::any::io::text::snapshot::{decode_base64, encode_base64};
use semio_framework_tool_run::ToolRunId;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// 📏️ Bytes of list entries one message carries.
pub const PART_BYTES: usize = semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX / 4;
/// 📏️ Bytes of one changed-pixel record: index (u32 LE), decided, colour, candidate count, blend RGB.
pub const RECORD_BYTES: usize = 10;
/// 📏️ Records of one part, at most `PART_BYTES` of base64.
pub const PART_RECORDS: usize = PART_BYTES / 4 * 3 / RECORD_BYTES;

/// 🟪️ What one pixel shows while the search runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BitmapFillCell {
    pub decided: bool,
    pub color: u8,
    pub count: u8,
    pub blend: [u8; 3],
}

/// 📤️ Packs changed pixels.
pub fn pack_records(cells: impl IntoIterator<Item = (u32, BitmapFillCell)>) -> Vec<u8> {
    cells.into_iter().flat_map(|(index, cell)| {
        let [a, b, c, d] = index.to_le_bytes();
        [a, b, c, d, u8::from(cell.decided), cell.color, cell.count, cell.blend[0], cell.blend[1], cell.blend[2]]
    }).collect()
}

/// 📥️ Reads packed records; a trailing partial record is ignored.
pub fn unpack_records(bytes: &[u8]) -> impl Iterator<Item = (u32, BitmapFillCell)> + '_ {
    bytes.chunks_exact(RECORD_BYTES).map(|record| (u32::from_le_bytes([record[0], record[1], record[2], record[3]]), BitmapFillCell { decided: record[4] != 0, color: record[5], count: record[6], blend: [record[7], record[8], record[9]] }))
}

/// 🎨️ The palette colours one pixel can still take, one bit per palette index.
pub type BitmapColorSet = [u64; 4];

/// 🔎️ What the running search knows about one pixel and what its last step did to it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BitmapSearchCell {
    pub decided: Option<u8>,
    /// 🎨️ `None` while the search has not reported the pixel or the output is too large to list colours.
    pub colors: Option<Vec<u32>>,
    pub active: bool,
    pub narrowed: bool,
    pub taken_back: bool,
    pub contradicted: bool,
}

/// 🔭️ The addressed pixels of a running search and how far the whole output got.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BitmapSearchView {
    pub cells: Vec<BitmapSearchCell>,
    pub decided: usize,
    pub total: usize,
}

/// 🧱️ The whole board a run's ticks add up to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BitmapFillBoard {
    pub cells: Vec<BitmapFillCell>,
    decided: usize,
}

impl BitmapFillBoard {
    /// 🆕️ An untouched board of `len` pixels.
    pub fn new(len: usize) -> Self {
        Self { cells: vec![BitmapFillCell::default(); len], decided: 0 }
    }

    /// 🧮️ How many pixels are decided.
    pub fn decided(&self) -> usize {
        self.decided
    }

    /// ✍️ Folds one pixel; reports whether it changed.
    pub fn set(&mut self, index: u32, cell: BitmapFillCell) -> bool {
        match self.cells.get_mut(index as usize) {
            Some(held) if *held != cell => {
                self.decided = self.decided + usize::from(cell.decided) - usize::from(held.decided);
                *held = cell;
                true
            }
            _ => false,
        }
    }

    /// 🖼️ The full logical payload under `head`'s scalars; a contradiction shows nothing decided.
    pub fn view(&self, head: &BitmapFillPayload) -> BitmapFillPayload {
        let mut view = BitmapFillPayload { cells: String::new(), revision: 0, base: 0, part: 0, parts: 0, ..head.clone() };
        if view.contradiction {
            view.decided = encode_base64(&vec![0; self.cells.len()]);
            return view;
        }
        view.pixels = encode_base64(&self.cells.iter().map(|cell| if cell.decided { cell.color } else { 0 }).collect::<Vec<_>>());
        view.decided = encode_base64(&self.cells.iter().map(|cell| u8::from(cell.decided)).collect::<Vec<_>>());
        if self.cells.iter().any(|cell| cell.count != 0) {
            view.counts = encode_base64(&self.cells.iter().map(|cell| cell.count).collect::<Vec<_>>());
            view.blend = encode_base64(&self.cells.iter().flat_map(|cell| cell.blend).collect::<Vec<_>>());
        }
        view
    }
}

/// ✂️ Splits one tick's records into `(part, parts, base64)`; a tick that fits stays whole with both at zero.
pub fn split_records(records: &[u8]) -> Vec<(u32, u32, String)> {
    let size = PART_RECORDS * RECORD_BYTES;
    if records.len() <= size {
        return vec![(0, 0, encode_base64(records))];
    }
    let parts = records.len().div_ceil(size) as u32;
    records.chunks(size).enumerate().map(|(part, chunk)| (part as u32, parts, encode_base64(chunk))).collect()
}

/// 📒️ One run's receiving side: the parts held so far and what the complete ticks built.
#[derive(Clone, Debug, Default)]
pub struct BitmapFillFold {
    pub revision: u64,
    pub head: BitmapFillPayload,
    pub board: BitmapFillBoard,
    pub colors: BTreeMap<u32, BitmapColorSet>,
    held: Option<(BitmapFillPayload, Vec<u8>)>,
}

impl BitmapFillFold {
    /// 🧩️ Takes one tick or part. Part 0 starts over, a part that does not follow the held one drops everything held, and nothing changes before the last part arrived. `base` 0 starts from an untouched board.
    pub fn take(&mut self, tick: &BitmapFillPayload) -> bool {
        let Some(bytes) = decode_base64(&tick.cells) else { return false };
        let (head, records) = if tick.parts <= 1 {
            self.held = None;
            (tick.clone(), bytes)
        } else {
            let (mut head, mut records) = match (tick.part, self.held.take()) {
                (0, _) => (tick.clone(), Vec::new()),
                (part, Some((head, records))) if (head.revision, head.parts, head.part + 1) == (tick.revision, tick.parts, part) => (head, records),
                _ => return false,
            };
            head.part = tick.part;
            head.done = tick.done;
            records.extend(bytes);
            if tick.part + 1 < tick.parts {
                self.held = Some((head, records));
                return false;
            }
            (head, records)
        };
        if head.base == 0 {
            self.board = BitmapFillBoard::new((head.width as usize).saturating_mul(head.height as usize));
            self.colors.clear();
        } else if head.base != self.revision {
            return false;
        }
        for (index, cell) in unpack_records(&records) {
            self.board.set(index, cell);
        }
        self.revision = head.revision;
        self.head = head;
        true
    }

    /// 🔎️ Reads only the pixels at `indices`.
    pub fn inspect(&self, indices: &[u32]) -> BitmapSearchView {
        let cells = indices
            .iter()
            .map(|index| {
                let cell = self.board.cells.get(*index as usize).copied().unwrap_or_default();
                let colors = self.colors.get(index).map(|set| (0..256u32).filter(|color| set[(*color / 64) as usize] >> (color % 64) & 1 == 1).collect::<Vec<_>>());
                BitmapSearchCell {
                    decided: cell.decided.then_some(cell.color),
                    contradicted: self.head.conflict == Some(*index) || colors.as_ref().is_some_and(Vec::is_empty),
                    colors,
                    active: self.head.active == Some(*index),
                    narrowed: self.head.wave.contains(index),
                    taken_back: self.head.backtrack.contains(index),
                }
            })
            .collect();
        BitmapSearchView { cells, decided: self.board.decided(), total: self.board.cells.len() }
    }

    /// 🖼️ What the run shows after the last complete tick.
    pub fn view(&self) -> BitmapFillPayload {
        self.board.view(&self.head)
    }
}

static FOLDS: Mutex<BTreeMap<(u64, u64), BitmapFillFold>> = Mutex::new(BTreeMap::new());

/// 🗃️ The folds of the runs, one run per app instance, held beside the tool-run ledger of one component instance. Ephemeral local-only.
pub struct BitmapFillFolds;

impl BitmapFillFolds {
    pub fn take(id: ToolRunId, tick: &BitmapFillPayload) {
        if let Ok(mut folds) = FOLDS.lock() {
            let key = (u64::from(id.app_instance_id), u64::from(id.run));
            folds.retain(|held, _| held.0 != key.0 || held.1 == key.1);
            folds.entry(key).or_default().take(tick);
        }
    }

    /// 🎨️ Records the colour sets of the pixels the last complete tick changed.
    pub fn paint(id: ToolRunId, colors: BTreeMap<u32, BitmapColorSet>) {
        if let Ok(mut folds) = FOLDS.lock() {
            if let Some(fold) = folds.get_mut(&(u64::from(id.app_instance_id), u64::from(id.run))) {
                fold.colors.extend(colors);
            }
        }
    }

    /// 🔎️ The pixels at `indices` of the run `id`; `None` before its first complete tick.
    pub fn inspect(id: ToolRunId, indices: &[u32]) -> Option<BitmapSearchView> {
        FOLDS.lock().ok()?.get(&(u64::from(id.app_instance_id), u64::from(id.run))).filter(|fold| fold.revision != 0).map(|fold| fold.inspect(indices))
    }

    pub fn view(id: ToolRunId) -> Option<BitmapFillPayload> {
        FOLDS.lock().ok()?.get(&(u64::from(id.app_instance_id), u64::from(id.run))).map(BitmapFillFold::view)
    }
}

static COMMITS: Mutex<BTreeMap<u64, (String, u32, u32, String, String)>> = Mutex::new(BTreeMap::new());

/// 🧺️ Joins the parts of one finished result per app instance; answers the whole pixels and mask with the last part.
pub struct BitmapCommitJoin;

impl BitmapCommitJoin {
    pub fn take(instance: u64, revision: &str, part: u32, parts: u32, pixels: &str, decided: &str) -> Option<(String, String)> {
        let mut commits = COMMITS.lock().ok()?;
        let held = commits.remove(&instance);
        if parts <= 1 {
            return Some((pixels.to_owned(), decided.to_owned()));
        }
        let mut held = match (part, held) {
            (0, _) => (revision.to_owned(), parts, 0, String::new(), String::new()),
            (_, Some(held)) if (held.0.as_str(), held.1, held.2 + 1) == (revision, parts, part) => held,
            _ => return None,
        };
        held.2 = part;
        held.3.push_str(pixels);
        held.4.push_str(decided);
        if part + 1 < parts {
            commits.insert(instance, held);
            return None;
        }
        Some((held.3, held.4))
    }
}
