//! 📐️ The vector card: a linked SVG file or typed SVG source, drawn as real paths.
//!
//! Typed source wins over the linked file. Nothing outside the text is ever loaded.
//!
//! @see https://www.w3.org/TR/SVG11/

#[path = "🚩️issues/🦀️.rs"]
mod issues;
#[path = "🎨️paint/🦀️.rs"]
mod paint;
#[path = "🛤️path/🦀️.rs"]
mod path;
#[path = "🌳️walk/🦀️.rs"]
mod walk;
#[path = "📰️xml/🦀️.rs"]
mod xml;

use issues::{issue, Issues};
use semio_s_artifact_layout_card::drawing::{apply, rectangle, IDENTITY};
use semio_s_artifact_layout_card::*;
use walk::{extend_nodes, Tint, Viewport, Walk};

const MAXIMUM_SOURCE_BYTES: usize = 262_144;
const MAXIMUM_ASSET_BYTES: usize = 8 << 20;
const FIRST_PARTIAL: usize = 64;

const fn label(en: &'static str, de: &'static str) -> CardLabel {
    CardLabel { en, de }
}

static FIELDS: &[CardField] = &[
    CardField { key: "source", label: label("SVG source", "SVG-Quelltext"), kind: CardFieldKind::Text { multiline: true, maximum_bytes: MAXIMUM_SOURCE_BYTES }, default: "\"\"" },
    CardField {
        key: "fit",
        label: label("Fit", "Einpassen"),
        kind: CardFieldKind::Choice {
            options: &[
                CardChoice { value: "contain", label: label("Contain", "Vollständig") },
                CardChoice { value: "cover", label: label("Cover", "Ausfüllen") },
                CardChoice { value: "stretch", label: label("Stretch", "Strecken") },
            ],
        },
        default: "\"contain\"",
    },
    CardField { key: "recolor", label: label("Recolor", "Umfärben"), kind: CardFieldKind::Flag, default: "false" },
    CardField { key: "color", label: label("Color", "Farbe"), kind: CardFieldKind::Color, default: "\"#000000ff\"" },
    CardField { key: "background", label: label("Background", "Hintergrund"), kind: CardFieldKind::Color, default: "\"#00000000\"" },
    CardField { key: "opacity", label: label("Opacity", "Deckkraft"), kind: CardFieldKind::Number { minimum: 0.0, maximum: 1.0, step: 0.05 }, default: "1" },
];

/// 📇️ What the host shows for vector cards.
pub static DESCRIPTOR: CardDescriptor = CardDescriptor {
    kind: "vector",
    label: label("Vector", "Vektorgrafik"),
    description: label("An SVG drawing from a file or typed source", "Eine SVG-Zeichnung aus Datei oder Quelltext"),
    icon: "pen-tool",
    default_size: [200.0, 200.0],
    fields: FIELDS,
    media: &[CardMedia { mime: "image/svg+xml", extensions: &["svg"] }],
};

/// 🧩️ The registry row.
pub const ENTRY: CardEntry = CardEntry { descriptor: &DESCRIPTOR, open: |input| Box::new(VectorJob { input, phase: Phase::Start, done: 0, total: 1, next_partial: FIRST_PARTIAL }) };

enum Phase {
    Start,
    Read(Box<xml::Reader>),
    Walk(Box<Walk>, Viewport),
}

struct VectorJob {
    input: CardInput,
    phase: Phase,
    done: usize,
    total: usize,
    next_partial: usize,
}

impl VectorJob {
    fn source(&mut self) -> Result<Option<String>, &'static str> {
        let typed = self.input.content.text(&DESCRIPTOR, "source");
        if !typed.trim().is_empty() {
            return Ok(Some(typed));
        }
        let Some(asset) = self.input.asset.take() else { return Ok(None) };
        let bytes = asset.bytes;
        if bytes.len() > MAXIMUM_ASSET_BYTES {
            return Err("vector.too-large");
        }
        if bytes.starts_with(&[0x1f, 0x8b]) {
            return Err("vector.compressed");
        }
        let wide = |read: fn([u8; 2]) -> u16| {
            let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|pair| read([pair[0], pair[1]])).collect();
            String::from_utf16(&units).map_err(|_| "vector.encoding")
        };
        match bytes.get(..2) {
            Some([0xff, 0xfe]) => wide(u16::from_le_bytes).map(Some),
            Some([0xfe, 0xff]) => wide(u16::from_be_bytes).map(Some),
            _ => String::from_utf8(bytes).map(Some).map_err(|_| "vector.encoding"),
        }
    }

    fn tint(&self) -> Tint {
        let content = &self.input.content;
        Tint { color: content.flag(&DESCRIPTOR, "recolor").then(|| content.color(&DESCRIPTOR, "color")) }
    }

    fn drawing(&self, nodes: Vec<CardNode>, viewport: Option<&Viewport>) -> CardDrawing {
        let size = self.input.size;
        let mut out = Vec::new();
        let background = self.input.content.color(&DESCRIPTOR, "background");
        if background[3] > 0.0 {
            out.push(CardNode::Path(CardPath { segments: rectangle(0.0, 0.0, size[0], size[1]), rule: CardRule::NonZero, fill: Some(background), stroke: None }));
        }
        if let Some(viewport) = viewport.filter(|_| !nodes.is_empty()) {
            out.extend(placed(size, &self.input.content.text(&DESCRIPTOR, "fit"), viewport, nodes));
        }
        let alpha = self.input.content.number(&DESCRIPTOR, "opacity") as f32;
        if alpha < 1.0 && !out.is_empty() {
            out = vec![CardNode::Group { transform: IDENTITY, clip: None, alpha, children: out }];
        }
        CardDrawing { size, nodes: out }
    }

    fn refuse(code: &str) -> CardTurn {
        CardTurn::Refused { issue: issue(code, CardSeverity::Error) }
    }

    fn advance(&mut self, services: &dyn CardServices) -> (Option<CardTurn>, usize) {
        match &mut self.phase {
            Phase::Start => match self.source() {
                Err(code) => (Some(Self::refuse(code)), 1),
                Ok(None) => {
                    let mut issues = Issues::default();
                    issues.note("vector.empty");
                    (Some(CardTurn::Ready { drawing: self.drawing(Vec::new(), None), issues: issues.0 }), 1)
                }
                Ok(Some(text)) => {
                    if !text.trim_start_matches('\u{feff}').trim_start().starts_with('<') {
                        return (Some(Self::refuse("vector.not-svg")), 1);
                    }
                    self.total = 2 * text.bytes().filter(|byte| *byte == b'<').count();
                    self.phase = Phase::Read(Box::new(xml::Reader::new(text)));
                    (None, 1)
                }
            },
            Phase::Read(reader) => match reader.step() {
                Err(_) => (Some(Self::refuse("vector.syntax")), 1),
                Ok(false) => (None, 1),
                Ok(true) => {
                    let document = std::mem::take(&mut reader.document);
                    if document.elements.first().is_none_or(|root| root.name != "svg") {
                        return (Some(Self::refuse("vector.not-svg")), 1);
                    }
                    let (walk, viewport) = Walk::new(document, self.tint(), Issues::default());
                    self.phase = Phase::Walk(Box::new(walk), viewport);
                    (None, 1)
                }
            },
            Phase::Walk(walk, _) => {
                let (nodes, spent) = walk.step(services);
                let Some(nodes) = nodes else { return (None, spent) };
                let Phase::Walk(walk, viewport) = std::mem::replace(&mut self.phase, Phase::Start) else { unreachable!() };
                (Some(CardTurn::Ready { drawing: self.drawing(nodes, Some(&viewport)), issues: walk.issues.0 }), spent)
            }
        }
    }
}

impl CardJob for VectorJob {
    fn step(&mut self, budget: CardBudget, services: &dyn CardServices) -> CardTurn {
        let mut spent = 0;
        while spent < budget.units.max(1) {
            let (turn, cost) = self.advance(services);
            if let Some(turn) = turn {
                return turn;
            }
            spent = spent.saturating_add(cost);
            self.done += cost;
        }
        self.total = self.total.max(self.done + 1);
        let partial = match &self.phase {
            Phase::Walk(walk, viewport) if walk.visits >= self.next_partial => {
                while self.next_partial <= walk.visits {
                    self.next_partial *= 2;
                }
                Some(self.drawing(walk.partial(), Some(viewport)))
            }
            _ => None,
        };
        CardTurn::Pending { progress: CardProgress { done: self.done, total: self.total }, partial }
    }
}

fn placed(size: [f64; 2], fit: &str, viewport: &Viewport, nodes: Vec<CardNode>) -> Vec<CardNode> {
    let intrinsic = viewport.size;
    let preserve = match fit {
        "cover" => "xMidYMid slice",
        "stretch" => "none",
        _ => "xMidYMid meet",
    };
    let map = paint::fit_view([0.0, 0.0, intrinsic[0], intrinsic[1]], size, preserve);
    let mut children = nodes;
    if viewport.view != IDENTITY {
        children = vec![CardNode::Group { transform: viewport.view, clip: None, alpha: 1.0, children }];
    }
    let mut bounds = path::EMPTY;
    extend_nodes(&mut bounds, &children, &IDENTITY, true);
    let outside = |bounds: [f64; 4], limit: [f64; 2]| bounds[0] < -1e-6 || bounds[1] < -1e-6 || bounds[2] > limit[0] + 1e-6 || bounds[3] > limit[1] + 1e-6;
    let clip = |limit: [f64; 2]| Some(CardClip { segments: rectangle(0.0, 0.0, limit[0], limit[1]), rule: CardRule::NonZero });
    let own = clip(intrinsic).filter(|_| outside(bounds, intrinsic));
    let mut placed = vec![CardNode::Group { transform: map, clip: own, alpha: 1.0, children }];
    let corner = apply(&map, [bounds[0].max(0.0), bounds[1].max(0.0)]);
    let far = apply(&map, [bounds[2].min(intrinsic[0]), bounds[3].min(intrinsic[1])]);
    if outside([corner[0], corner[1], far[0], far[1]], size) {
        placed = vec![CardNode::Group { transform: IDENTITY, clip: clip(size), alpha: 1.0, children: placed }];
    }
    placed
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
