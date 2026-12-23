//! 🃏️ The card host: one bounded cache of finished card drawings, advanced a turn at a time.
//!
//! A drawing is keyed by (kind, content, asset hash, size, resolution step), never by position or rotation, so dragging a
//! card only changes the placement affine. While a new size is computed the last drawing of the same card is lent scaled.

use semio_s_artifact_layout_card::*;
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

#[path = "🖌️paint/🦀️.rs"]
pub mod paint;
#[path = "🖼️canvas/🦀️.rs"]
pub mod canvas;
#[path = "🖨️encode/🦀️.rs"]
pub mod encode;

pub use semio_s_artifact_layout_card as contract;

/// 🧮️ Cache bytes a host retains by default.
pub const CARD_CACHE_BYTES: usize = 32 << 20;
/// 🎟️ Work units of one job turn.
pub const CARD_TURN_UNITS: usize = 256;

/// 🔎️ Finds the registry row of a kind.
pub type CardLookup = fn(&str) -> Option<&'static CardEntry>;

/// 🔑️ What decides a drawing. `step` is the power of two of the preview resolution; `None` is the exact export drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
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
        let step = if pixels_per_unit.is_finite() && pixels_per_unit > 0.0 { pixels_per_unit.log2().ceil().clamp(-3.0, 4.0) as i8 } else { 0 };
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

/// ✅️ One finished drawing with its findings; image data URLs are encoded once, on first use.
#[derive(Debug)]
pub struct CardFinished {
    pub drawing: CardDrawing,
    pub issues: Vec<CardIssue>,
    pub refused: bool,
    images: OnceCell<Vec<Rc<str>>>,
}

impl CardFinished {
    fn new(drawing: CardDrawing, issues: Vec<CardIssue>, refused: bool) -> Rc<Self> {
        Rc::new(Self { drawing, issues, refused, images: OnceCell::new() })
    }

    /// 🫥️ The neutral stand-in for a card that cannot be drawn.
    pub fn placeholder(size: [f64; 2], issue: CardIssue) -> Rc<Self> {
        let [width, height] = size;
        let mut cross = drawing::rectangle(0.0, 0.0, width, height);
        cross.extend([CardSegment::Move { to: [0.0, 0.0] }, CardSegment::Line { to: [width, height] }, CardSegment::Move { to: [width, 0.0] }, CardSegment::Line { to: [0.0, height] }]);
        let path = CardPath { segments: cross, rule: CardRule::EvenOdd, fill: Some([0.9, 0.9, 0.9, 1.0]), stroke: Some(CardStroke::solid([0.55, 0.55, 0.55, 1.0], 1.0)) };
        Self::new(CardDrawing { size, nodes: vec![CardNode::Path(path)] }, vec![issue], true)
    }

    /// 📦️ Retained bytes, the measure of eviction.
    pub fn bytes(&self) -> usize {
        fn nodes(list: &[CardNode]) -> usize {
            list.iter().map(|node| std::mem::size_of::<CardNode>() + match node {
                CardNode::Path(path) => std::mem::size_of_val(path.segments.as_slice()),
                CardNode::Image(image) => image.pixels.len() * 3,
                CardNode::Group { clip, children, .. } => clip.as_ref().map_or(0, |clip| std::mem::size_of_val(clip.segments.as_slice())) + nodes(children),
            }).sum()
        }
        nodes(&self.drawing.nodes)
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
    key: CardKey,
    used: u64,
    job: Option<Box<dyn CardJob>>,
    finished: Option<Rc<CardFinished>>,
    partial: Option<Rc<CardFinished>>,
    progress: CardProgress,
}

/// 🗄️ The bounded cache and its running jobs; dropping a slot cancels its job.
pub struct CardHost {
    lookup: CardLookup,
    capacity: usize,
    slots: Vec<Slot>,
    clock: u64,
    opens: u64,
}

impl CardHost {
    /// 🏗️ A host over `lookup` retaining at most `capacity` bytes of finished drawings.
    pub fn new(lookup: CardLookup, capacity: usize) -> Self {
        Self { lookup, capacity, slots: Vec::new(), clock: 0, opens: 0 }
    }

    /// 📊️ Jobs opened since birth.
    pub fn opens(&self) -> u64 {
        self.opens
    }

    /// 📦️ Bytes of the finished drawings.
    pub fn bytes(&self) -> usize {
        self.slots.iter().filter_map(|slot| slot.finished.as_ref()).map(|finished| finished.bytes()).sum()
    }

    /// 👣️ Spends at most one job turn on `key` and lends what can be shown. `asset` is read only when the job opens.
    pub fn advance(&mut self, key: &CardKey, asset: impl FnOnce() -> Option<CardAsset>, units: usize, services: &dyn CardServices) -> CardView {
        self.clock += 1;
        let at = match self.slots.iter().position(|slot| slot.key == *key) {
            Some(at) => at,
            None => {
                self.slots.retain(|slot| slot.finished.is_some() || !slot.key.same_card(key));
                let opened = self.open(key, asset);
                self.slots.push(opened);
                self.slots.len() - 1
            }
        };
        let slot = &mut self.slots[at];
        slot.used = self.clock;
        if let Some(job) = slot.job.as_mut() {
            match job.step(CardBudget { units: units.max(1) }, services) {
                CardTurn::Pending { progress, partial } => {
                    slot.progress = progress;
                    slot.partial = partial.map(|drawing| CardFinished::new(drawing, Vec::new(), false)).or(slot.partial.take());
                }
                CardTurn::Ready { drawing, issues } => (slot.finished, slot.job, slot.partial) = (Some(CardFinished::new(drawing, issues, false)), None, None),
                CardTurn::Refused { issue } => (slot.finished, slot.job, slot.partial) = (Some(CardFinished::placeholder(key.size(), issue)), None, None),
            }
        }
        if let Some(finished) = self.slots[at].finished.clone() {
            self.evict(at);
            let status = if finished.refused { CardStatus::Refused } else { CardStatus::Ready };
            return CardView { finished: Some(finished), status };
        }
        let progress = self.slots[at].progress;
        let stale = self.slots.iter().filter(|slot| slot.key.same_card(key) && slot.finished.is_some()).max_by_key(|slot| slot.used);
        match (stale, &self.slots[at].partial) {
            (Some(slot), _) => CardView { finished: slot.finished.clone(), status: CardStatus::Stale(progress) },
            (None, Some(partial)) => CardView { finished: Some(partial.clone()), status: CardStatus::Partial(progress) },
            (None, None) => CardView { finished: None, status: CardStatus::Pending(progress) },
        }
    }

    /// 👀️ The findings of the newest finished drawing of this card in any resolution, without running or evicting anything.
    pub fn peek(&self, kind: &str, content: &str, asset: u64, size: [f64; 2]) -> Option<Rc<CardFinished>> {
        let size = size.map(f64::to_bits);
        self.slots.iter().filter(|slot| slot.key.kind == kind && slot.key.content == content && slot.key.asset == asset && slot.key.size == size && slot.finished.is_some()).max_by_key(|slot| slot.used).and_then(|slot| slot.finished.clone())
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

    fn open(&mut self, key: &CardKey, asset: impl FnOnce() -> Option<CardAsset>) -> Slot {
        let mut slot = Slot { key: key.clone(), used: self.clock, job: None, finished: None, partial: None, progress: CardProgress::default() };
        let refuse = |code: &'static str, en: String, de: String| Some(CardFinished::placeholder(key.size(), CardIssue { code, severity: CardSeverity::Error, en, de }));
        let Some(entry) = (self.lookup)(&key.kind) else {
            slot.finished = refuse("card.unknown-kind", format!("Unknown card kind {}", key.kind), format!("Unbekannte Kartenart {}", key.kind));
            return slot;
        };
        match CardContent::parse(&key.content) {
            Ok(content) => {
                self.opens += 1;
                slot.job = Some((entry.open)(CardInput { size: key.size(), content, asset: asset(), fidelity: key.fidelity() }));
            }
            Err(error) => slot.finished = refuse("card.content", error.to_string(), format!("Ungültiger Karteninhalt: {error}")),
        }
        slot
    }

    fn evict(&mut self, keep: usize) {
        let kept = self.slots[keep].key.clone();
        let mut bytes = self.bytes();
        while bytes > self.capacity {
            let Some((at, _)) = self.slots.iter().enumerate().filter(|(_, slot)| slot.key != kept && slot.finished.is_some()).min_by_key(|(_, slot)| slot.used) else {
                break;
            };
            bytes -= self.slots.remove(at).finished.map_or(0, |finished| finished.bytes());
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
