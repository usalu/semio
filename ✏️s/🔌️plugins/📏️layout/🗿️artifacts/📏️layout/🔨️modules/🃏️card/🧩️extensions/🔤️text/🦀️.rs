//! 🔤️ The text card: a self-contained Markdown block filled line by line into columns.

use semio_s_artifact_layout_card::*;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

#[path = "📖️markdown/🦀️.rs"]
pub mod markdown;
#[path = "↩️wrap/🦀️.rs"]
pub mod wrap;

use markdown::{Block, Kind};
use wrap::{Cursor, Line, Measure, Piece, Word};

const fn label(en: &'static str, de: &'static str) -> CardLabel {
    CardLabel { en, de }
}

const fn choice(value: &'static str, en: &'static str, de: &'static str) -> CardChoice {
    CardChoice { value, label: label(en, de) }
}

const fn number(key: &'static str, en: &'static str, de: &'static str, [minimum, maximum, step]: [f64; 3], default: &'static str) -> CardField {
    CardField { key, label: label(en, de), kind: CardFieldKind::Number { minimum, maximum, step }, default }
}

static FIELDS: &[CardField] = &[
    CardField {
        key: "markdown",
        label: label("Text", "Text"),
        kind: CardFieldKind::Text { multiline: true, maximum_bytes: 65_536 },
        default: "\"# Lorem ipsum\\n\\nDolor sit amet, **consectetur** *adipiscing* elit.\"",
    },
    CardField {
        key: "fontFamily",
        label: label("Font", "Schriftart"),
        kind: CardFieldKind::Choice {
            options: &[
                choice(SANS, SANS, SANS),
                choice("Anta", "Anta", "Anta"),
                choice("Kelly Slab", "Kelly Slab", "Kelly Slab"),
                choice(MONO, MONO, MONO),
            ],
        },
        default: "\"Layout Sans\"",
    },
    number("fontSize", "Font size", "Schriftgröße", [1.0, 1000.0, 0.5], "12"),
    number("lineHeight", "Line height", "Zeilenhöhe", [0.5, 5.0, 0.05], "1.35"),
    number("paragraphSpacing", "Paragraph spacing", "Absatzabstand", [0.0, 1000.0, 1.0], "6"),
    CardField {
        key: "align",
        label: label("Alignment", "Ausrichtung"),
        kind: CardFieldKind::Choice { options: &[choice("left", "Left", "Links"), choice("center", "Centre", "Zentriert"), choice("right", "Right", "Rechts"), choice("justify", "Justified", "Blocksatz")] },
        default: "\"left\"",
    },
    CardField {
        key: "verticalAlign",
        label: label("Vertical alignment", "Vertikale Ausrichtung"),
        kind: CardFieldKind::Choice { options: &[choice("top", "Top", "Oben"), choice("middle", "Middle", "Mitte"), choice("bottom", "Bottom", "Unten")] },
        default: "\"top\"",
    },
    CardField { key: "color", label: label("Text color", "Textfarbe"), kind: CardFieldKind::Color, default: "\"#111827ff\"" },
    CardField { key: "background", label: label("Background", "Hintergrund"), kind: CardFieldKind::Color, default: "\"#00000000\"" },
    number("padding", "Padding", "Innenabstand", [0.0, 1000.0, 1.0], "8"),
    number("columns", "Columns", "Spalten", [1.0, 12.0, 1.0], "1"),
    CardField { key: "shrinkToFit", label: label("Shrink to fit", "Auf Rahmen verkleinern"), kind: CardFieldKind::Flag, default: "false" },
];

/// 📇️ What the host shows for text cards.
pub static DESCRIPTOR: CardDescriptor = CardDescriptor {
    kind: "text",
    label: label("Text", "Text"),
    description: label("A block of formatted Markdown text", "Ein Block mit formatiertem Markdown-Text"),
    icon: "type",
    default_size: [240.0, 160.0],
    fields: FIELDS,
    media: &[],
};

/// 🧩️ The registry row.
pub const ENTRY: CardEntry = CardEntry { descriptor: &DESCRIPTOR, open: |input| Box::new(TextJob { input, flow: None }) };

/// 🔤️ The host's default face, also the fallback for a missing one.
pub const SANS: &str = "Layout Sans";
/// ⌨️ The face of inline code.
pub const MONO: &str = "Share Tech Mono";

const REFERENCE: f64 = 1000.0;
const EMBOLDEN: f64 = 0.03;
const SLANT: f64 = 0.2;
const HEADINGS: [f64; 6] = [2.0, 1.5, 1.25, 1.1, 1.0, 0.9];
const QUOTE_INDENT: f64 = 1.0;
const LIST_INDENT: f64 = 1.5;
const TRIALS: u32 = 8;

struct Style {
    color: CardColor,
    background: CardColor,
    size: f64,
    line_height: f64,
    spacing: f64,
    align: String,
    vertical: f64,
    padding: f64,
    columns: usize,
    shrink: bool,
}

struct Shaper {
    family: String,
    shaped: HashMap<(bool, String), Arc<CardOutline>>,
    missing: BTreeSet<String>,
}

impl Shaper {
    fn shape(&mut self, code: bool, text: &str, services: &dyn CardServices) -> Arc<CardOutline> {
        if let Some(found) = self.shaped.get(&(code, text.to_string())) {
            return found.clone();
        }
        let family = if code { MONO } else { &self.family };
        let outline = services.outline(text, family, REFERENCE).unwrap_or_else(|| {
            self.missing.insert(family.to_string());
            services.outline(text, SANS, REFERENCE).unwrap_or_else(|| CardOutline {
                segments: Vec::new(),
                advance: text.chars().count() as f64 * REFERENCE * 0.5,
                ascent: REFERENCE * 0.8,
                descent: REFERENCE * 0.2,
            })
        });
        let outline = Arc::new(outline);
        self.shaped.insert((code, text.to_string()), outline.clone());
        outline
    }

    /// 🖋️ Appends the glyphs of `piece` at a baseline and returns their width; missing weight and slant are synthesised.
    fn draw(&mut self, piece: &Piece, size: f64, at: CardPoint, out: &mut Vec<CardSegment>, services: &dyn CardServices) -> f64 {
        let outline = self.shape(piece.code, &piece.text, services);
        let scale = size / REFERENCE;
        let slant = if piece.italic { SLANT } else { 0.0 };
        let bold = if piece.bold { EMBOLDEN * size } else { 0.0 };
        let offsets: &[[f64; 2]] = if piece.bold { &[[0.0, 0.0], [1.0, 0.0], [0.0, -1.0], [1.0, -1.0]] } else { &[[0.0, 0.0]] };
        for offset in offsets {
            out.extend(outline.segments.iter().map(|segment| {
                segment.map(|point| [at[0] + (point[0] - slant * point[1]) * scale + offset[0] * bold, at[1] + point[1] * scale + offset[1] * bold])
            }));
        }
        outline.advance * scale + bold
    }
}

struct Measured<'a> {
    shaper: &'a mut Shaper,
    services: &'a dyn CardServices,
    size: f64,
}

impl Measure for Measured<'_> {
    fn piece(&mut self, piece: &Piece) -> f64 {
        let bold = if piece.bold { EMBOLDEN * self.size } else { 0.0 };
        self.shaper.shape(piece.code, &piece.text, self.services).advance * self.size / REFERENCE + bold
    }

    fn space(&mut self, piece: &Piece) -> f64 {
        self.shaper.shape(piece.code, " ", self.services).advance * self.size / REFERENCE
    }
}

#[derive(Default)]
struct Column {
    nodes: Vec<CardNode>,
    bars: Vec<(u8, f64, f64)>,
    height: f64,
    quote: u8,
}

struct Pass {
    scale: f64,
    trial: bool,
    block: usize,
    cursor: Cursor,
    first: bool,
    columns: Vec<Column>,
    overset: bool,
}

impl Pass {
    fn new(scale: f64, trial: bool) -> Self {
        Self { scale, trial, block: 0, cursor: Cursor::default(), first: true, columns: vec![Column::default()], overset: false }
    }
}

struct Flow {
    blocks: Vec<(Block, Vec<Word>)>,
    style: Style,
    shaper: Shaper,
    pass: Pass,
    best: Option<Vec<Column>>,
    low: f64,
    high: f64,
    trials: u32,
    done: usize,
}

impl Flow {
    fn new(input: &CardInput) -> Self {
        let content = &input.content;
        let text = |key| content.text(&DESCRIPTOR, key);
        let value = |key| content.number(&DESCRIPTOR, key);
        let style = Style {
            color: content.color(&DESCRIPTOR, "color"),
            background: content.color(&DESCRIPTOR, "background"),
            size: value("fontSize").max(1.0),
            line_height: value("lineHeight").max(0.5),
            spacing: value("paragraphSpacing").max(0.0),
            align: text("align"),
            vertical: match text("verticalAlign").as_str() {
                "middle" => 0.5,
                "bottom" => 1.0,
                _ => 0.0,
            },
            padding: value("padding").max(0.0),
            columns: value("columns").round().clamp(1.0, 12.0) as usize,
            shrink: content.flag(&DESCRIPTOR, "shrinkToFit"),
        };
        let blocks = markdown::parse(&text("markdown"))
            .into_iter()
            .map(|block| {
                let words = wrap::words(&block.spans);
                (block, words)
            })
            .collect();
        let shaper = Shaper { family: text("fontFamily"), shaped: HashMap::new(), missing: BTreeSet::new() };
        let pass = Pass::new(1.0, style.shrink && style.size > 1.0);
        Self { blocks, shaper, pass, best: None, low: 1.0 / style.size, high: 1.0, trials: 0, done: 1, style }
    }

    /// 📐️ Column width, column height and column gap inside the padding.
    fn room(&self, size: [f64; 2]) -> [f64; 3] {
        let gap = self.style.size * self.pass.scale;
        let count = self.style.columns as f64;
        [(size[0] - 2.0 * self.style.padding - gap * (count - 1.0)) / count, size[1] - 2.0 * self.style.padding, gap]
    }

    /// 👣️ Lays one line; `true` once the drawing is complete.
    fn advance(&mut self, size: [f64; 2], services: &dyn CardServices) -> bool {
        self.done += 1;
        let [width, height, _] = self.room(size);
        if self.pass.block >= self.blocks.len() {
            return self.finish();
        }
        if width <= 0.0 || height <= 0.0 {
            self.pass.overset = true;
            return true;
        }
        let (block, words) = &self.blocks[self.pass.block];
        let style = &self.style;
        let em = style.size * self.pass.scale;
        let (font, heading) = match block.kind {
            Kind::Heading(level) => (em * HEADINGS[usize::from(level.clamp(1, 6)) - 1], true),
            _ => (em, false),
        };
        let indent = em * (f64::from(block.quote) * QUOTE_INDENT + f64::from(block.level) * LIST_INDENT);
        let available = (width - indent).max(0.0);
        let bolded: Vec<Word>;
        let words = if heading {
            bolded = words.iter().map(|word| Word { pieces: word.pieces.iter().map(|piece| Piece { bold: true, ..piece.clone() }).collect(), ..*word }).collect();
            &bolded
        } else {
            words
        };
        let line = self.pass.cursor.line(words, available, &mut Measured { shaper: &mut self.shaper, services, size: font });
        let finished = self.pass.cursor.done(words);
        let tight = self.pass.block > 0 && block.level > 0 && self.blocks[self.pass.block - 1].0.level > 0 && block.kind != Kind::Paragraph;
        let leading = font * style.line_height;
        let column = self.pass.columns.last().expect("a pass has a column");
        let mut top = column.height + if self.pass.first && column.height > 0.0 && !tight { style.spacing * self.pass.scale } else { 0.0 };
        self.pass.overset |= line.width > available + 1e-6;
        let mut stop = false;
        if top + leading > height + 1e-6 {
            if column.height > 0.0 && self.pass.columns.len() < style.columns {
                self.pass.columns.push(Column::default());
                top = 0.0;
            }
            if top + leading > height + 1e-6 {
                self.pass.overset = true;
                if self.pass.trial {
                    return self.finish();
                }
                stop = true;
            }
        }
        if top < height {
            let marker = self.pass.first.then_some(block.kind);
            self.place(&line, marker, font, indent, available, top, services);
        }
        if stop {
            return self.finish();
        }
        if finished {
            self.pass.block += 1;
            self.pass.cursor = Cursor::default();
        }
        self.pass.first = finished;
        self.pass.block >= self.blocks.len() && self.finish()
    }

    #[allow(clippy::too_many_arguments)]
    fn place(&mut self, line: &Line, marker: Option<Kind>, font: f64, indent: f64, available: f64, top: f64, services: &dyn CardServices) {
        let block = &self.blocks[self.pass.block].0;
        let (quote, level) = (block.quote, block.level);
        let style = &self.style;
        let em = style.size * self.pass.scale;
        let leading = font * style.line_height;
        let face = self.shaper.shape(false, " ", services);
        let [ascent, descent] = [face.ascent.abs(), face.descent.abs()].map(|value| value * font / REFERENCE);
        let baseline = top + (leading - ascent - descent) * 0.5 + ascent;
        let count = line.words.len();
        let spaced = line.words.iter().take(count.saturating_sub(1)).filter(|(word, ..)| word.space).count();
        let gaps = if spaced > 0 { spaced } else { count.saturating_sub(1) };
        let spare = (available - line.width).max(0.0);
        let stretch = if style.align == "justify" && !line.last && gaps > 0 { spare / gaps as f64 } else { 0.0 };
        let mut x = indent + match style.align.as_str() {
            "center" => spare * 0.5,
            "right" => spare,
            _ => 0.0,
        };
        let mut glyphs = Vec::new();
        for (index, (word, _, space)) in line.words.iter().enumerate() {
            for piece in &word.pieces {
                x += self.shaper.draw(piece, font, [x, baseline], &mut glyphs, services);
            }
            x += space;
            if index + 1 < count && (spaced == 0 || word.space) {
                x += stretch;
            }
        }
        let color = style.color;
        let filled = |segments, rule| CardNode::Path(CardPath { segments, rule, fill: Some(color), stroke: None });
        let column = self.pass.columns.last_mut().expect("a pass has a column");
        match marker {
            Some(Kind::Bullet) => {
                let centre = [indent - em * 0.75, baseline - em * 0.3];
                let radius = em * 0.15;
                let segments = match level {
                    0 | 1 => disc(centre, radius),
                    2 => [disc(centre, radius), disc(centre, radius * 0.6)].concat(),
                    _ => drawing::rectangle(centre[0] - radius, centre[1] - radius, radius * 2.0, radius * 2.0),
                };
                column.nodes.push(filled(segments, CardRule::EvenOdd));
            }
            Some(Kind::Number(value)) => {
                let piece = Piece { text: format!("{value}."), bold: false, italic: false, code: false };
                let advance = Measured { shaper: &mut self.shaper, services, size: font }.piece(&piece);
                let mut segments = Vec::new();
                self.shaper.draw(&piece, font, [(indent - em * 0.4 - advance).max(0.0), baseline], &mut segments, services);
                column.nodes.push(filled(segments, CardRule::NonZero));
            }
            _ => {}
        }
        if !glyphs.is_empty() {
            column.nodes.push(filled(glyphs, CardRule::NonZero));
        }
        for depth in 0..quote {
            let previous = column.height;
            match column.bars.iter_mut().rev().find(|bar| bar.0 == depth) {
                Some(bar) if depth < column.quote && bar.2 == previous => bar.2 = top + leading,
                _ => column.bars.push((depth, top, top + leading)),
            }
        }
        column.quote = quote;
        column.height = top + leading;
    }

    /// 🏁️ Ends a pass: either the drawing is chosen or the next shrink trial starts.
    fn finish(&mut self) -> bool {
        if !self.pass.trial {
            return true;
        }
        let fits = !self.pass.overset;
        let scale = self.pass.scale;
        if fits && scale >= 1.0 {
            return true;
        }
        if fits {
            self.low = scale;
            self.best = Some(std::mem::take(&mut self.pass.columns));
        } else {
            self.high = scale;
        }
        self.trials += 1;
        if self.trials <= TRIALS {
            self.pass = Pass::new((self.low + self.high) * 0.5, true);
            return false;
        }
        match self.best.take() {
            Some(columns) => {
                self.pass = Pass { columns, overset: false, ..Pass::new(self.low, false) };
                true
            }
            None => {
                self.pass = Pass::new(self.low, false);
                false
            }
        }
    }

    fn drawing(&self, size: [f64; 2]) -> CardDrawing {
        let style = &self.style;
        let [width, height, gap] = self.room(size);
        let mut nodes = Vec::new();
        if style.background[3] > 0.0 {
            nodes.push(CardNode::Path(CardPath { segments: drawing::rectangle(0.0, 0.0, size[0], size[1]), fill: Some(style.background), ..CardPath::default() }));
        }
        let mut bar = style.color;
        bar[3] *= 0.4;
        let em = style.size * self.pass.scale;
        let columns: Vec<CardNode> = self
            .pass
            .columns
            .iter()
            .enumerate()
            .filter(|(_, column)| !column.nodes.is_empty() || !column.bars.is_empty())
            .map(|(index, column)| {
                let mut children = Vec::new();
                if !column.bars.is_empty() {
                    let segments = column.bars.iter().flat_map(|&(depth, top, bottom)| drawing::rectangle((f64::from(depth) * QUOTE_INDENT + 0.15) * em, top, 0.2 * em, bottom - top)).collect();
                    children.push(CardNode::Path(CardPath { segments, fill: Some(bar), ..CardPath::default() }));
                }
                children.extend(column.nodes.iter().cloned());
                let x = style.padding + index as f64 * (width + gap);
                let y = style.padding + style.vertical * (height - column.height).max(0.0);
                CardNode::Group { transform: [1.0, 0.0, 0.0, 1.0, x, y], clip: None, alpha: 1.0, children }
            })
            .collect();
        if !columns.is_empty() {
            let bottom = if self.pass.overset { (style.padding + height).min(size[1]) } else { size[1] };
            let clip = CardClip { segments: drawing::rectangle(0.0, 0.0, size[0], bottom), rule: CardRule::NonZero };
            nodes.push(CardNode::Group { transform: IDENTITY, clip: Some(clip), alpha: 1.0, children: columns });
        }
        CardDrawing { size, nodes }
    }

    fn issues(&self) -> Vec<CardIssue> {
        let mut issues = Vec::new();
        if self.pass.overset && !self.blocks.is_empty() {
            issues.push(CardIssue { code: "text-overset", severity: CardSeverity::Warning, en: "The text does not fit its frame and is cut off.".into(), de: "Der Text passt nicht in seinen Rahmen und wird abgeschnitten.".into() });
        }
        if !self.shaper.missing.is_empty() {
            let faces = self.shaper.missing.iter().map(String::as_str).collect::<Vec<_>>().join(", ");
            issues.push(CardIssue { code: "text-face-missing", severity: CardSeverity::Warning, en: format!("Missing font: {faces}."), de: format!("Fehlende Schriftart: {faces}.") });
        }
        issues
    }
}

fn disc([x, y]: CardPoint, radius: f64) -> Vec<CardSegment> {
    const KAPPA: f64 = 0.552_284_749_830_793_4;
    let pull = radius * KAPPA;
    vec![
        CardSegment::Move { to: [x + radius, y] },
        CardSegment::Cubic { ctrl1: [x + radius, y + pull], ctrl2: [x + pull, y + radius], to: [x, y + radius] },
        CardSegment::Cubic { ctrl1: [x - pull, y + radius], ctrl2: [x - radius, y + pull], to: [x - radius, y] },
        CardSegment::Cubic { ctrl1: [x - radius, y - pull], ctrl2: [x - pull, y - radius], to: [x, y - radius] },
        CardSegment::Cubic { ctrl1: [x + pull, y - radius], ctrl2: [x + radius, y - pull], to: [x + radius, y] },
        CardSegment::Close,
    ]
}

struct TextJob {
    input: CardInput,
    flow: Option<Flow>,
}

impl CardJob for TextJob {
    fn step(&mut self, budget: CardBudget, services: &dyn CardServices) -> CardTurn {
        let size = self.input.size;
        let mut units = budget.units.max(1);
        if self.flow.is_none() {
            self.flow = Some(Flow::new(&self.input));
            units -= 1;
        }
        let flow = self.flow.as_mut().expect("the flow was just prepared");
        while units > 0 {
            if flow.advance(size, services) {
                return CardTurn::Ready { drawing: flow.drawing(size), issues: flow.issues() };
            }
            units -= 1;
        }
        let shown = !flow.pass.trial || flow.trials == 0;
        let remaining = flow.blocks.len().saturating_sub(flow.pass.block) + 1;
        CardTurn::Pending { progress: CardProgress { done: flow.done, total: flow.done + remaining }, partial: shown.then(|| flow.drawing(size)) }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
