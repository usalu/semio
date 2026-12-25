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

/// 📚️ One run's fold as its readers hold it, and the newest published tick waiting until a reader holds it too.
#[derive(Default)]
struct BitmapRunFold {
    base: [u8; 32],
    shown: BitmapFillFold,
    next: Vec<BitmapFillPayload>,
    colors: BTreeMap<u32, BitmapColorSet>,
}

impl BitmapRunFold {
    /// ⏩️ Folds the waiting tick once it is whole and `reached` covers its revision.
    fn advance(&mut self, reached: u64) {
        let whole = self.next.last().is_some_and(|last| last.parts <= 1 || last.part + 1 == last.parts);
        if whole && self.next.iter().all(|part| part.revision <= reached) {
            for part in self.next.drain(..) {
                self.shown.take(&part);
            }
            self.shown.colors.append(&mut self.colors);
        }
    }
}

static FOLDS: Mutex<BTreeMap<(u64, u64), BitmapRunFold>> = Mutex::new(BTreeMap::new());

/// 🗃️ The folds of the runs, one run per app instance, held beside the tool-run ledger of one component instance. The output
/// window, the inspector and keep preview read the same one, so a command acts on what is shown. Ephemeral local-only.
pub struct BitmapFillFolds;

impl BitmapFillFolds {
    fn with<T>(id: ToolRunId, read: impl FnOnce(&mut BitmapRunFold) -> T) -> Option<T> {
        FOLDS.lock().ok()?.get_mut(&(u64::from(id.app_instance_id), u64::from(id.run))).map(read)
    }

    /// 🔗️ Names the document revision the run `id` solves; another revision starts its fold over.
    pub fn bind(id: ToolRunId, base: [u8; 32]) {
        if let Ok(mut folds) = FOLDS.lock() {
            let key = (u64::from(id.app_instance_id), u64::from(id.run));
            folds.retain(|held, _| held.0 != key.0 || held.1 == key.1);
            let fold = folds.entry(key).or_default();
            if fold.base != base {
                *fold = BitmapRunFold { base, ..Default::default() };
            }
        }
    }

    /// 📥️ Takes one published tick or part; it is folded when a reader holds it or the job publishes past it.
    pub fn take(id: ToolRunId, tick: &BitmapFillPayload) {
        if let Ok(mut folds) = FOLDS.lock() {
            let key = (u64::from(id.app_instance_id), u64::from(id.run));
            folds.retain(|held, _| held.0 != key.0 || held.1 == key.1);
            let fold = folds.entry(key).or_default();
            if fold.next.first().is_some_and(|held| held.revision != tick.revision) {
                fold.advance(u64::MAX);
                fold.next.clear();
            }
            if tick.part == 0 {
                fold.next.clear();
            }
            fold.next.push(tick.clone());
        }
    }

    /// 🎨️ Records the colour sets of the pixels the waiting tick changed.
    pub fn paint(id: ToolRunId, colors: BTreeMap<u32, BitmapColorSet>) {
        Self::with(id, |fold| fold.colors.extend(colors));
    }

    /// 🔎️ The shown pixels at `indices` of the run `id`; `None` before its first shown tick.
    pub fn inspect(id: ToolRunId, indices: &[u32]) -> Option<BitmapSearchView> {
        Self::with(id, |fold| (fold.shown.revision != 0).then(|| fold.shown.inspect(indices))).flatten()
    }

    /// 🖼️ What a reader holding the revision `reached` shows.
    pub fn view(id: ToolRunId, reached: u64) -> Option<BitmapFillPayload> {
        Self::with(id, |fold| {
            fold.advance(reached);
            (fold.shown.revision != 0).then(|| fold.shown.view())
        })
        .flatten()
    }

    /// 👁️ The colour of every pixel the unfinished run of `instance` on `base` shows as decided; `None` without one, then the
    /// retained solve is what is shown.
    pub fn assignment(instance: u32, base: [u8; 32]) -> Option<Vec<Option<u32>>> {
        let folds = FOLDS.lock().ok()?;
        let (_, fold) = folds.iter().find(|((held, _), fold)| *held == u64::from(instance) && fold.base == base)?;
        let ended = fold.shown.head.done || fold.next.iter().any(|part| part.done);
        (fold.shown.revision != 0 && !ended).then(|| fold.shown.board.cells.iter().map(|cell| cell.decided.then_some(u32::from(cell.color))).collect())
    }

    /// 🗑️ Drops the fold of a run that closed without a result.
    pub fn retire(id: ToolRunId) {
        if let Ok(mut folds) = FOLDS.lock() {
            folds.remove(&(u64::from(id.app_instance_id), u64::from(id.run)));
        }
    }
}

/// 🙋️ What a run was last asked to search: the listed row-major pixels, or every pixel.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BitmapFillAsk {
    pub serial: u64,
    pub scope: Option<Vec<u32>>,
}

/// 🎫️ The one fill run of an app instance and what it was last asked.
struct BitmapFillLane {
    run: u64,
    generation: u32,
    searching: bool,
    ask: BitmapFillAsk,
}

static ASKS: Mutex<BTreeMap<u64, BitmapFillLane>> = Mutex::new(BTreeMap::new());
static PLANNED: Mutex<BTreeMap<u64, Option<Vec<u32>>>> = Mutex::new(BTreeMap::new());

/// 📮️ Where Solve and Collapse Selected say what to search: before a start as the plan of the next run, during a run as a
/// request the searching job takes itself, because a second start would be refused without a word. Ephemeral local-only.
pub struct BitmapFillAsks;

impl BitmapFillAsks {
    /// 🗺️ What the run that is started next searches; a start from elsewhere searches every pixel.
    pub fn plan(instance: u32, scope: Option<Vec<u32>>) {
        if let Ok(mut planned) = PLANNED.lock() {
            planned.insert(u64::from(instance), scope);
        }
    }

    /// 🔓️ Registers the job that searches the run `id` now and returns what it was last asked: a restarted run keeps its
    /// request, a new one takes the plan.
    pub fn open(id: ToolRunId, generation: u32) -> BitmapFillAsk {
        let instance = u64::from(id.app_instance_id);
        let planned = PLANNED.lock().ok().and_then(|mut planned| planned.remove(&instance)).flatten();
        let Ok(mut asks) = ASKS.lock() else { return BitmapFillAsk::default() };
        let ask = match asks.get(&instance) {
            Some(lane) if lane.run == id.run && lane.generation < generation => lane.ask.clone(),
            _ => BitmapFillAsk { serial: 0, scope: planned },
        };
        asks.insert(instance, BitmapFillLane { run: id.run, generation, searching: true, ask: ask.clone() });
        ask
    }

    /// 📨️ Leaves `scope` for the searching run of `instance`; `false` when none searches, then a run is started.
    pub fn ask(instance: u32, scope: Option<Vec<u32>>) -> bool {
        let Ok(mut asks) = ASKS.lock() else { return false };
        let Some(lane) = asks.get_mut(&u64::from(instance)).filter(|lane| lane.searching) else { return false };
        lane.ask = BitmapFillAsk { serial: lane.ask.serial + 1, scope };
        true
    }

    /// 📬️ The request left for the run `id` after the one numbered `serial`.
    pub fn since(id: ToolRunId, serial: u64) -> Option<BitmapFillAsk> {
        let asks = ASKS.lock().ok()?;
        asks.get(&u64::from(id.app_instance_id)).filter(|lane| lane.run == id.run && lane.ask.serial > serial).map(|lane| lane.ask.clone())
    }

    /// 🔒️ The job generation stopped searching.
    pub fn close(id: ToolRunId, generation: u32) {
        if let Ok(mut asks) = ASKS.lock() {
            if let Some(lane) = asks.get_mut(&u64::from(id.app_instance_id)).filter(|lane| lane.run == id.run && lane.generation == generation) {
                lane.searching = false;
            }
        }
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
