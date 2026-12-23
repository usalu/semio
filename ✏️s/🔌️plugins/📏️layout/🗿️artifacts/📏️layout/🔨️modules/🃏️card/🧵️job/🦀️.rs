//! 🧵️ The stepwise job that draws a card, and what the host lends it.

use crate::content::CardContent;
use crate::drawing::{CardDrawing, CardSegment};

/// 🔬️ What the drawing is for. Both describe the same picture; a preview may use fewer samples.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CardFidelity {
    /// ⚡️ On screen, at `pixels_per_unit` device pixels per local unit.
    Preview { pixels_per_unit: f64 },
    /// 🎯️ In a file: curves stay curves, and sampled content uses `pixels_per_unit`.
    Exact { pixels_per_unit: f64 },
}

impl CardFidelity {
    /// 🔬️ Device pixels per local unit.
    pub fn pixels_per_unit(&self) -> f64 {
        match self {
            Self::Preview { pixels_per_unit } | Self::Exact { pixels_per_unit } => *pixels_per_unit,
        }
    }
}

/// 📎️ The original bytes of the linked asset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardAsset {
    pub mime: String,
    pub bytes: Vec<u8>,
}

/// 📥️ Everything a job owns from its start.
#[derive(Clone, Debug, PartialEq)]
pub struct CardInput {
    pub size: [f64; 2],
    pub content: CardContent,
    pub asset: Option<CardAsset>,
    pub fidelity: CardFidelity,
}

/// 🔤️ One shaped line as filled nonzero contours; the baseline starts at the local origin.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardOutline {
    pub segments: Vec<CardSegment>,
    pub advance: f64,
    pub ascent: f64,
    pub descent: f64,
}

/// 🤝️ What the host lends for one turn.
pub trait CardServices {
    /// 🔤️ Shapes one line without line breaks; `None` when the host has no such face.
    fn outline(&self, text: &str, family: &str, size: f64) -> Option<CardOutline>;
}

/// 🎟️ How many units of work one turn may spend; a job always makes progress on one unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardBudget {
    pub units: usize,
}

/// 📊️ Work done so far; `total` may grow while the job discovers its input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardProgress {
    pub done: usize,
    pub total: usize,
}

/// 🚦️ How much an issue matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardSeverity {
    Warning,
    Error,
}

/// ⚠️ One preflight finding, in every supported language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardIssue {
    pub code: &'static str,
    pub severity: CardSeverity,
    pub en: String,
    pub de: String,
}

/// 🔁️ What one turn returned. Dropping the job between turns cancels it.
#[derive(Clone, Debug, PartialEq)]
pub enum CardTurn {
    /// ⏳️ More turns are needed; `partial` is worth showing meanwhile.
    Pending { progress: CardProgress, partial: Option<CardDrawing> },
    /// ✅️ The finished drawing and its findings.
    Ready { drawing: CardDrawing, issues: Vec<CardIssue> },
    /// ⛔️ The content cannot be drawn.
    Refused { issue: CardIssue },
}

/// 🧵️ A resumable drawing job.
pub trait CardJob {
    /// 👣️ Spends at most `budget` and returns.
    fn step(&mut self, budget: CardBudget, services: &dyn CardServices) -> CardTurn;

    /// 🐘️ Bytes the job retains beyond the asset it was opened with, known from its first turn on as well as it can be.
    fn bytes(&self) -> usize {
        0
    }
}

/// 🏁️ Drives a job to its end, `units` per turn; `turn` sees every pending turn and cancels by returning `false`.
pub fn run(mut job: Box<dyn CardJob>, units: usize, services: &dyn CardServices, mut turn: impl FnMut(&CardProgress, Option<&CardDrawing>) -> bool) -> Option<CardTurn> {
    loop {
        match job.step(CardBudget { units: units.max(1) }, services) {
            CardTurn::Pending { progress, partial } => {
                if !turn(&progress, partial.as_ref()) {
                    return None;
                }
            }
            finished => return Some(finished),
        }
    }
}
