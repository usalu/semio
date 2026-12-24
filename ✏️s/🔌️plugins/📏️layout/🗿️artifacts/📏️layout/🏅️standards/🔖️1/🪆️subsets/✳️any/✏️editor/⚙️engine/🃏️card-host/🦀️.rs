//! 🃏️ The card host: one bounded cache of finished card drawings, advanced a turn at a time.
//!
//! A drawing is keyed by (kind, content, asset hash, size, resolution step), never by position or rotation, so dragging a
//! card only changes the placement affine. While a new size is computed the last drawing of the same card is lent scaled.

use semio_s_artifact_layout_card::*;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

#[path = "🖌️paint/🦀️.rs"]
pub mod paint;
#[path = "🖼️canvas/🦀️.rs"]
pub mod canvas;
#[path = "🖨️encode/🦀️.rs"]
pub mod encode;

pub use semio_s_artifact_layout_card as contract;

/// 🧮️ Cache bytes of finished drawings a host retains by default; drawings of the current pass may exceed it.
pub const CARD_CACHE_BYTES: usize = 32 << 20;
/// 🐘️ Bytes running jobs may retain before a host queues further jobs.
pub const CARD_PENDING_BYTES: usize = 256 << 20;
/// 🔬️ The longest side of a preview raster in device pixels.
pub const CARD_PREVIEW_SIDE: f64 = 4096.0;
const CARD_IDLE_PASSES: u64 = 8;
const CARD_EXPORT_IDLE_PASSES: u64 = 512;
const CARD_FINDINGS: usize = 16_384;
/// 🎟️ Work units of one job turn.
pub const CARD_TURN_UNITS: usize = 256;

/// 🔎️ Finds the registry row of a kind.
pub type CardLookup = fn(&str) -> Option<&'static CardEntry>;

/// 🔑️ What decides a drawing. `step` is the power of two of the preview resolution; `None` is the exact export drawing.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CardKey {
    pub kind: String,
    pub content: String,
    pub asset: u64,
    pub size: [u64; 2],
    pub step: Option<i8>,
}

impl CardKey {
    /// 🔑️ The key of an on-screen request.
    pub fn preview(kind: &str, content: &str, asset: u64, size: [f64; 2], pixels_per_unit: f64) -> Self {
        let limit = (CARD_PREVIEW_SIDE / size[0].max(size[1])).log2().floor().clamp(-3.0, 10.0);
        let step = if pixels_per_unit.is_finite() && pixels_per_unit > 0.0 { pixels_per_unit.log2().ceil().min(limit).max(-3.0) as i8 } else { 0 };
        Self { kind: kind.into(), content: content.into(), asset, size: size.map(f64::to_bits), step: Some(step) }
    }

    /// 🎯️ The key of an export request.
    pub fn exact(kind: &str, content: &str, asset: u64, size: [f64; 2]) -> Self {
        Self { kind: kind.into(), content: content.into(), asset, size: size.map(f64::to_bits), step: None }
    }

    fn size(&self) -> [f64; 2] {
        self.size.map(f64::from_bits)
    }

    fn fidelity(&self) -> CardFidelity {
        match self.step {
            Some(step) => CardFidelity::Preview { pixels_per_unit: f64::from(step).exp2() },
            None => CardFidelity::Exact { pixels_per_unit: 4.0 },
        }
    }

    fn same_card(&self, other: &Self) -> bool {
        self.kind == other.kind && self.content == other.content && self.asset == other.asset && self.step.is_some() == other.step.is_some()
    }
}

const FAULT_PICTURE: u8 = 1;
const FAULT_NODE: u8 = 2;

fn fault_issues(faults: u8) -> impl Iterator<Item = CardIssue> {
    let issue = |code, en: &str, de: &str| CardIssue { code, severity: CardSeverity::Error, en: en.into(), de: de.into() };
    [
        (FAULT_PICTURE, issue("card.picture", "A picture of the card could not be encoded.", "Ein Bild der Karte konnte nicht kodiert werden.")),
        (FAULT_NODE, issue("card.geometry", "Part of the card has invalid geometry and is not shown.", "Ein Teil der Karte hat ungültige Geometrie und wird nicht angezeigt.")),
    ]
    .into_iter()
    .filter_map(move |(bit, issue)| (faults & bit != 0).then_some(issue))
}

type CardNodes = HashMap<String, ([u64; 5], Rc<[String]>)>;

/// ✅️ One finished drawing with its findings; image data URLs are encoded once, canvas nodes once per placement.
#[derive(Debug)]
pub struct CardFinished {
    pub drawing: CardDrawing,
    pub issues: Vec<CardIssue>,
    pub refused: bool,
    drawing_bytes: usize,
    encoded_bytes: Cell<usize>,
    images: OnceCell<Vec<Rc<str>>>,
    nodes: RefCell<CardNodes>,
    faults: Rc<Cell<u8>>,
}

impl CardFinished {
    fn new(drawing: CardDrawing, issues: Vec<CardIssue>, refused: bool) -> Rc<Self> {
        let drawing_bytes = drawing.bytes();
        Rc::new(Self { drawing, issues, refused, drawing_bytes, encoded_bytes: Cell::new(0), images: OnceCell::new(), nodes: RefCell::default(), faults: Rc::default() })
    }

    /// 🫥️ The neutral stand-in for a card that cannot be drawn.
    pub fn placeholder(size: [f64; 2], issue: CardIssue) -> Rc<Self> {
        let [width, height] = size;
        let mut cross = drawing::rectangle(0.0, 0.0, width, height);
        cross.extend([CardSegment::Move { to: [0.0, 0.0] }, CardSegment::Line { to: [width, height] }, CardSegment::Move { to: [width, 0.0] }, CardSegment::Line { to: [0.0, height] }]);
        let path = CardPath { segments: cross, rule: CardRule::EvenOdd, fill: Some([0.9, 0.9, 0.9, 1.0]), stroke: Some(CardStroke::solid([0.55, 0.55, 0.55, 1.0], 1.0)) };
        Self::new(CardDrawing { size, nodes: vec![CardNode::Path(path)] }, vec![issue], true)
    }

    /// 📦️ Retained bytes of the drawing and everything encoded from it, the measure of eviction.
    pub fn bytes(&self) -> usize {
        self.drawing_bytes + self.encoded_bytes.get()
    }
}

/// 🚦️ How current a lent drawing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardStatus {
    Ready,
    Stale(CardProgress),
    Partial(CardProgress),
    Pending(CardProgress),
    Refused,
}

impl CardStatus {
    /// 🏁️ No further turn changes the drawing.
    pub fn done(self) -> bool {
        matches!(self, Self::Ready | Self::Refused)
    }
}

/// 👀️ What one turn can show: nothing only while a first drawing has not even a partial.
#[derive(Clone, Debug)]
pub struct CardView {
    pub finished: Option<Rc<CardFinished>>,
    pub status: CardStatus,
}

struct Slot {
    used: u64,
    pass: u64,
    job: Option<Box<dyn CardJob>>,
    finished: Option<Rc<CardFinished>>,
    partial: Option<Rc<CardFinished>>,
    progress: CardProgress,
    input_bytes: usize,
    charged: [usize; 2],
}

impl Slot {
    fn charge(&mut self, total: &mut [usize; 2]) {
        let now = match (&self.job, &self.finished) {
            (Some(job), _) => [0, job.bytes() + self.input_bytes + self.partial.as_ref().map_or(0, |partial| partial.bytes())],
            (None, finished) => [finished.as_ref().map_or(0, |finished| finished.bytes()), 0],
        };
        *total = std::array::from_fn(|at| total[at] - self.charged[at] + now[at]);
        self.charged = now;
    }
}

#[derive(PartialEq, Eq, Hash)]
struct CardSubject {
    kind: String,
    content: String,
    asset: u64,
    size: [u64; 2],
}

struct CardFinding {
    issues: Vec<CardIssue>,
    refused: bool,
    faults: Rc<Cell<u8>>,
}

/// 🗄️ The bounded cache and its running jobs; dropping a slot cancels its job.
///
/// A card runs one preview job at a time: a job whose size was overtaken still finishes and is lent scaled, so a continuous
/// resize keeps showing progress. A pass is one render of a surface; what no recent pass asked for is swept.
pub struct CardHost {
    lookup: CardLookup,
    capacity: usize,
    pending_capacity: usize,
    slots: HashMap<CardKey, Slot>,
    findings: HashMap<CardSubject, CardFinding>,
    total: [usize; 2],
    clock: u64,
    pass: u64,
    opens: u64,
}

impl CardHost {
    /// 🏗️ A host over `lookup` retaining at most `capacity` bytes of finished drawings.
    pub fn new(lookup: CardLookup, capacity: usize) -> Self {
        Self { lookup, capacity, pending_capacity: CARD_PENDING_BYTES, slots: HashMap::new(), findings: HashMap::new(), total: [0; 2], clock: 0, pass: 0, opens: 0 }
    }

    /// 🐘️ The same host queueing jobs beyond `bytes` of running jobs.
    pub fn with_pending_capacity(mut self, bytes: usize) -> Self {
        self.pending_capacity = bytes;
        self
    }

    /// 📊️ Jobs opened since birth.
    pub fn opens(&self) -> u64 {
        self.opens
    }

    /// 📦️ Bytes of the finished drawings.
    pub fn bytes(&self) -> usize {
        self.total[0]
    }

    /// 🐘️ Bytes the running jobs retain.
    pub fn pending_bytes(&self) -> usize {
        self.total[1]
    }

    /// 🎬️ Starts one render of a surface and cancels the jobs that no recent render asked for.
    pub fn begin_pass(&mut self) {
        self.pass += 1;
        let idle: Vec<CardKey> = self.slots.iter().filter(|(key, slot)| slot.job.is_some() && self.pass - slot.pass > if key.step.is_some() { CARD_IDLE_PASSES } else { CARD_EXPORT_IDLE_PASSES }).map(|(key, _)| key.clone()).collect();
        idle.iter().for_each(|key| self.remove(key));
    }

    /// 👣️ Spends at most one job turn on `key` and lends what can be shown. `asset` is read only when the job opens.
    pub fn advance(&mut self, key: &CardKey, asset: impl FnOnce() -> Option<CardAsset>, units: usize, services: &dyn CardServices) -> CardView {
        self.advance_from(key, || Ok(asset()), units, services)
    }

    /// 🚰️ [`Self::advance`] with an asset source that may find the linked data unreadable.
    pub fn advance_from(&mut self, key: &CardKey, asset: impl FnOnce() -> Result<Option<CardAsset>, CardIssue>, units: usize, services: &dyn CardServices) -> CardView {
        self.clock += 1;
        let running = if self.slots.contains_key(key) {
            key.clone()
        } else if let Some(running) = self.running(key) {
            running
        } else if self.admits() {
            let slot = self.open(key, asset);
            self.slots.insert(key.clone(), slot);
            key.clone()
        } else {
            return self.view(key, key);
        };
        let slot = self.slots.get_mut(&running).expect("the running slot");
        (slot.used, slot.pass) = (self.clock, self.pass);
        if let Some(job) = slot.job.as_mut() {
            let done = match job.step(CardBudget { units: units.max(1) }, services) {
                CardTurn::Pending { progress, partial } => {
                    slot.progress = progress;
                    if let Some(drawing) = partial.filter(|drawing| slot.partial.as_ref().is_none_or(|old| old.drawing != *drawing)) {
                        slot.partial = Some(CardFinished::new(drawing, Vec::new(), false));
                    }
                    None
                }
                CardTurn::Ready { drawing, issues } => Some(CardFinished::new(drawing, issues, false)),
                CardTurn::Refused { issue } => Some(CardFinished::placeholder(running.size(), issue)),
            };
            if let Some(finished) = done {
                self.record(&running, &finished);
                let slot = self.slots.get_mut(&running).expect("the running slot");
                (slot.finished, slot.job, slot.partial) = (Some(finished), None, None);
            }
        }
        self.slots.get_mut(&running).expect("the running slot").charge(&mut self.total);
        let view = self.view(key, &running);
        self.evict(&[key, &running]);
        view
    }

    /// 🩺️ The findings of this card at this size in any resolution, kept after its drawing is evicted; runs nothing.
    pub fn findings(&self, kind: &str, content: &str, asset: u64, size: [f64; 2]) -> Option<Vec<CardIssue>> {
        let found = self.findings.get(&CardSubject { kind: kind.into(), content: content.into(), asset, size: size.map(f64::to_bits) })?;
        Some(found.issues.iter().cloned().chain(fault_issues(found.faults.get())).collect())
    }

    /// 🚫️ Why this card was refused at this size in any resolution, `Some(None)` when it was drawn and `None` when it never ran; runs nothing.
    pub fn refusal(&self, kind: &str, content: &str, asset: u64, size: [f64; 2]) -> Option<Option<CardIssue>> {
        let found = self.findings.get(&CardSubject { kind: kind.into(), content: content.into(), asset, size: size.map(f64::to_bits) })?;
        Some(found.issues.first().filter(|_| found.refused).cloned())
    }

    /// 🏁️ Drives `key` to its end for a caller that cannot yield; `turns` bounds the work.
    pub fn settle(&mut self, key: &CardKey, asset: impl FnOnce() -> Option<CardAsset>, turns: usize, services: &dyn CardServices) -> CardView {
        let mut asset = Some(asset);
        let mut view = self.advance(key, || asset.take().and_then(|read| read()), CARD_TURN_UNITS, services);
        for _ in 1..turns {
            if view.status.done() {
                break;
            }
            view = self.advance(key, || None, CARD_TURN_UNITS, services);
        }
        view
    }

    /// 🏃️ The unfinished preview job of the same card at another size or resolution.
    fn running(&self, key: &CardKey) -> Option<CardKey> {
        key.step?;
        self.slots.iter().find(|(other, slot)| slot.job.is_some() && other.same_card(key)).map(|(other, _)| other.clone())
    }

    /// 🚪️ Whether another job may open: idle jobs are cancelled for room, and at least one job of a pass always runs.
    fn admits(&mut self) -> bool {
        while self.total[1] >= self.pending_capacity {
            let Some(idle) = self.slots.iter().filter(|(_, slot)| slot.job.is_some() && slot.pass < self.pass).min_by_key(|(_, slot)| slot.used).map(|(key, _)| key.clone()) else { break };
            self.remove(&idle);
        }
        self.total[1] < self.pending_capacity || !self.slots.values().any(|slot| slot.job.is_some() && slot.pass == self.pass)
    }

    fn view(&mut self, key: &CardKey, running: &CardKey) -> CardView {
        if let Some(finished) = self.slots.get(key).and_then(|slot| slot.finished.clone()) {
            let status = if finished.refused { CardStatus::Refused } else { CardStatus::Ready };
            return CardView { finished: Some(finished), status };
        }
        let progress = self.slots.get(running).map_or_else(CardProgress::default, |slot| slot.progress);
        let stale = self.slots.iter_mut().filter(|(other, slot)| slot.finished.is_some() && other.same_card(key)).max_by_key(|(_, slot)| slot.used);
        if let Some((_, slot)) = stale {
            slot.pass = self.pass;
            return CardView { finished: slot.finished.clone(), status: CardStatus::Stale(progress) };
        }
        match self.slots.get(running).and_then(|slot| slot.partial.clone()) {
            Some(partial) => CardView { finished: Some(partial), status: CardStatus::Partial(progress) },
            None => CardView { finished: None, status: CardStatus::Pending(progress) },
        }
    }

    fn record(&mut self, key: &CardKey, finished: &CardFinished) {
        if self.findings.len() >= CARD_FINDINGS {
            self.findings.clear();
        }
        let subject = CardSubject { kind: key.kind.clone(), content: key.content.clone(), asset: key.asset, size: key.size };
        self.findings.insert(subject, CardFinding { issues: finished.issues.clone(), refused: finished.refused, faults: finished.faults.clone() });
    }

    fn open(&mut self, key: &CardKey, asset: impl FnOnce() -> Result<Option<CardAsset>, CardIssue>) -> Slot {
        let mut slot = Slot { used: self.clock, pass: self.pass, job: None, finished: None, partial: None, progress: CardProgress::default(), input_bytes: 0, charged: [0; 2] };
        let issue = |code: &'static str, en: String, de: String| CardIssue { code, severity: CardSeverity::Error, en, de };
        let refused = match (self.lookup)(&key.kind) {
            None => issue("card.unknown-kind", format!("Unknown card kind {}", key.kind), format!("Unbekannte Kartenart {}", key.kind)),
            Some(entry) => match CardContent::parse(&key.content) {
                Err(error) => issue("card.content", error.to_string(), format!("Ungültiger Karteninhalt: {error}")),
                Ok(content) => match asset() {
                    Err(issue) => issue,
                    Ok(asset) => {
                        self.opens += 1;
                        slot.input_bytes = asset.as_ref().map_or(0, |asset| asset.bytes.len());
                        slot.job = Some((entry.open)(CardInput { size: key.size(), content, asset, fidelity: key.fidelity() }));
                        return slot;
                    }
                },
            },
        };
        let finished = CardFinished::placeholder(key.size(), refused);
        self.record(key, &finished);
        slot.finished = Some(finished);
        slot
    }

    fn remove(&mut self, key: &CardKey) {
        if let Some(slot) = self.slots.remove(key) {
            self.total = std::array::from_fn(|at| self.total[at] - slot.charged[at]);
        }
    }

    fn evict(&mut self, keep: &[&CardKey]) {
        while self.total[0] > self.capacity {
            let Some(oldest) = self.slots.iter().filter(|(key, slot)| slot.finished.is_some() && slot.pass < self.pass && !keep.contains(key)).min_by_key(|(_, slot)| slot.used).map(|(key, _)| key.clone()) else { break };
            self.remove(&oldest);
        }
    }
}

thread_local! {
    static SHARED: RefCell<CardHost> = RefCell::new(CardHost::new(semio_s_artifact_layout_card_registry::entry, CARD_CACHE_BYTES));
}

/// 📎️ The media type of a linked file of `kind`, by its extension; kinds sniff what stays unknown.
pub fn media_type(kind: &str, path: &str) -> &'static str {
    let extension = path.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
    let media = semio_s_artifact_layout_card_registry::entry(kind).and_then(|entry| entry.descriptor.media.iter().find(|media| media.extensions.contains(&extension.as_str())));
    media.map_or("application/octet-stream", |media| media.mime)
}

/// 🤝️ Lends the host of this thread, which every Layout surface shares.
pub fn shared<R>(run: impl FnOnce(&mut CardHost) -> R) -> R {
    SHARED.with(|host| run(&mut host.borrow_mut()))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
