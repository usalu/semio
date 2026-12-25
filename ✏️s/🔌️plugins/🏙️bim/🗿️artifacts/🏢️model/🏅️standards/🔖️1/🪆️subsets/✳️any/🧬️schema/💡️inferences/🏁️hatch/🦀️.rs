//! 🏁️ `hatch`: clipped hatch segments of a polygon with holes, from a PAT-like pattern of line families.
//!
//! A family is the set of lines `origin + k·(shift·u + spacing·n)`, `k ∈ ℤ`, with `u` the direction at `angle` degrees counter-clockwise and `n` its left normal. `dashes` repeats along each line from that
//! line's own start: positive is a dash, negative a gap, zero a dot, none a continuous line. A pattern of scale `paper` is measured in millimetres on the sheet, one of scale `model` in metres. The
//! polygon is filled by the even-odd rule over all rings; a line lying on an edge belongs to the side its normal points to. `solid` patterns emit no segment: the caller fills the rings.
//!
//! The JSON shape is `🔣️.json`, the standard patterns are `📚️library/🔣️.json`. Related: <https://help.autodesk.com/view/ACD/2024/ENU/?guid=GUID-A6F2E6FF-1717-44B5-9DE1-D3A83C2E7E58>.

/// 📏️ Lengths below this, in pattern units, are no length.
pub const LENGTH_EPS: f64 = 1e-9;
/// 🧱️ The largest line or dash index a fill accepts; beyond it positions are no longer exact.
pub const INDEX_LIMIT: f64 = 1e12;

//#region 🔖️Definition
/// 📐️ Whether a pattern keeps its size on the sheet (millimetres) or in the model (metres).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternScale {
    Model,
    Paper,
}

impl PatternScale {
    /// 🔁️ Model metres per pattern unit in a drawing at `1 : denominator`.
    pub fn unit(self, denominator: f64) -> f64 {
        match self {
            Self::Model => 1.0,
            Self::Paper => denominator / 1000.0,
        }
    }
}

/// 〰️ One family of parallel lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineFamily<'a> {
    pub angle: f64,
    pub origin: [f64; 2],
    pub shift: f64,
    pub spacing: f64,
    pub dashes: &'a [f64],
}

/// 🌐️ A language a pattern name is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    En,
    De,
}

/// 🏁️ One hatch pattern.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pattern<'a> {
    pub id: &'a str,
    pub name_en: &'a str,
    pub name_de: &'a str,
    pub scale: PatternScale,
    pub solid: bool,
    pub families: &'a [LineFamily<'a>],
}

impl<'a> Pattern<'a> {
    /// 🏷️ The name in `language`.
    pub fn name(&self, language: Language) -> &'a str {
        match language {
            Language::En => self.name_en,
            Language::De => self.name_de,
        }
    }
}
//#endregion 🔖️Definition

//#region 🔖️Library
const fn family(angle: f64, origin: [f64; 2], shift: f64, spacing: f64, dashes: &'static [f64]) -> LineFamily<'static> {
    LineFamily { angle, origin, shift, spacing, dashes }
}

const fn pattern(id: &'static str, name_en: &'static str, name_de: &'static str, scale: PatternScale, families: &'static [LineFamily<'static>]) -> Pattern<'static> {
    Pattern { id, name_en, name_de, scale, solid: false, families }
}

const BATT_ANGLE: f64 = 63.43494882292201;
const BATT_STROKE: &[f64] = &[4.47213595499958, -4.47213595499958];
const BATT_SHIFT: f64 = 3.5777087639996634;
const BATT_SPACING: f64 = 1.7888543819998317;
const EARTH_STROKE: &[f64] = &[3.0, -3.0];

/// 📚️ The standard patterns, the same as `📚️library/🔣️.json`.
pub const LIBRARY: &[Pattern<'static>] = &[
    pattern("diagonal", "Diagonal", "Diagonalschraffur", PatternScale::Paper, &[family(45.0, [0.0, 0.0], 0.0, 2.0, &[])]),
    pattern("cross", "Cross", "Kreuzschraffur", PatternScale::Paper, &[family(45.0, [0.0, 0.0], 0.0, 2.0, &[]), family(135.0, [0.0, 0.0], 0.0, 2.0, &[])]),
    pattern("brick", "Brickwork", "Mauerwerk", PatternScale::Model, &[family(0.0, [0.0, 0.0], 0.0, 0.075, &[]), family(90.0, [0.0, 0.0], 0.075, 0.125, &[0.075, -0.075])]),
    pattern("concrete", "Concrete", "Beton", PatternScale::Paper, &[family(0.0, [0.0, 0.0], 1.7, 3.0, &[0.0, -4.0]), family(60.0, [0.5, 0.8], 2.3, 4.0, &[1.0, -5.0]), family(120.0, [2.1, 0.3], 1.1, 4.0, &[1.0, -6.0])]),
    pattern("insulation-batt", "Insulation batt", "Dämmmatte", PatternScale::Paper, &[family(BATT_ANGLE, [0.0, 0.0], BATT_SHIFT, BATT_SPACING, BATT_STROKE), family(-BATT_ANGLE, [2.0, 4.0], -BATT_SHIFT, BATT_SPACING, BATT_STROKE)]),
    pattern(
        "earth",
        "Earth",
        "Erdreich",
        PatternScale::Paper,
        &[
            family(0.0, [0.0, 0.5], 3.0, 3.0, EARTH_STROKE),
            family(0.0, [0.0, 1.5], 3.0, 3.0, EARTH_STROKE),
            family(0.0, [0.0, 2.5], 3.0, 3.0, EARTH_STROKE),
            family(90.0, [0.5, 3.0], 3.0, 3.0, EARTH_STROKE),
            family(90.0, [1.5, 3.0], 3.0, 3.0, EARTH_STROKE),
            family(90.0, [2.5, 3.0], 3.0, 3.0, EARTH_STROKE),
        ],
    ),
    pattern("timber", "Timber", "Holz", PatternScale::Paper, &[family(0.0, [0.0, 0.0], 3.7, 1.5, &[6.0, -1.0, 2.0, -1.0]), family(4.0, [1.0, 0.7], 5.3, 4.0, &[3.0, -5.0])]),
    pattern("steel", "Steel", "Stahl", PatternScale::Paper, &[family(45.0, [0.0, 0.0], 0.0, 3.0, &[]), family(45.0, [1.0, 0.0], 0.0, 3.0, &[])]),
    pattern("tile", "Tile", "Fliesen", PatternScale::Model, &[family(0.0, [0.0, 0.0], 0.0, 0.3, &[]), family(90.0, [0.0, 0.0], 0.0, 0.3, &[])]),
    Pattern { id: "solid", name_en: "Solid", name_de: "Vollfläche", scale: PatternScale::Paper, solid: true, families: &[] },
];

/// 🔎️ The standard pattern of `id`.
pub fn find(id: &str) -> Option<&'static Pattern<'static>> {
    LIBRARY.iter().find(|pattern| pattern.id == id)
}
//#endregion 🔖️Library

//#region 🔖️Fill
/// 📌️ Where a pattern lies in the model: model units per pattern unit, the model position of the pattern's zero point and its rotation in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub scale: f64,
    pub origin: [f64; 2],
    pub angle: f64,
}

/// ✏️ One hatch stroke in model coordinates; a dot has equal ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub from: [f64; 2],
    pub to: [f64; 2],
}

/// 🚨️ Why a fill cannot start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HatchError {
    /// A placement, coordinate or family value is not finite, or the placement scale is not positive.
    NotFinite,
    /// A family's spacing is not positive.
    Spacing,
    /// A family has dashes of zero total length.
    Dashes,
    /// The polygon needs line or dash indices beyond [`INDEX_LIMIT`].
    TooFine,
}

/// 🚦️ What a step left behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Call [`HatchFill::step`] again.
    More,
    /// Every segment has been emitted.
    Done,
    /// The segment cap is reached and at least one segment is left out.
    Capped,
}

struct Frame {
    u: [f64; 2],
    n: [f64; 2],
    origin: [f64; 2],
    first: i64,
    last: i64,
}

struct Line {
    start: f64,
    spans: Vec<[f64; 2]>,
    span: usize,
    cycle: i64,
    element: usize,
    offset: f64,
}

/// ⏳️ A resumable fill: each [`step`](Self::step) does a bounded amount of work, so a caller reports [`progress`](Self::progress) and cancels by not calling again.
pub struct HatchFill<'a> {
    families: &'a [LineFamily<'a>],
    placement: Placement,
    rings: Vec<Vec<[f64; 2]>>,
    frames: Vec<Frame>,
    cap: usize,
    emitted: usize,
    family: usize,
    index: i64,
    line: Option<Line>,
    lines_done: u64,
    lines_total: u64,
    status: Status,
}

fn rotate(point: [f64; 2], degrees: f64) -> [f64; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [point[0] * cos - point[1] * sin, point[0] * sin + point[1] * cos]
}

fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn index(value: f64) -> Result<i64, HatchError> {
    if value.abs() <= INDEX_LIMIT {
        Ok(value as i64)
    } else {
        Err(HatchError::TooFine)
    }
}

impl<'a> HatchFill<'a> {
    /// 🆕️ A fill of `rings` (outer boundaries and holes, implicitly closed) with `pattern` at `placement`, emitting at most `cap` segments.
    pub fn new(pattern: &Pattern<'a>, rings: &[Vec<[f64; 2]>], placement: Placement, cap: usize) -> Result<Self, HatchError> {
        let finite = |values: &[f64]| values.iter().all(|value| value.is_finite());
        if !(placement.scale > 0.0 && finite(&[placement.scale, placement.angle]) && finite(&placement.origin)) || !rings.iter().flatten().all(|point| finite(point)) {
            return Err(HatchError::NotFinite);
        }
        let rings: Vec<Vec<[f64; 2]>> =
            rings.iter().filter(|ring| ring.len() >= 3).map(|ring| ring.iter().map(|p| rotate([(p[0] - placement.origin[0]) / placement.scale, (p[1] - placement.origin[1]) / placement.scale], -placement.angle)).collect()).collect();
        let families = if pattern.solid { &[][..] } else { pattern.families };
        let mut frames = Vec::with_capacity(families.len());
        let mut lines_total = 0_u64;
        for family in families {
            if !(finite(&[family.angle, family.shift, family.spacing]) && finite(&family.origin) && finite(family.dashes)) {
                return Err(HatchError::NotFinite);
            }
            if family.spacing <= 0.0 {
                return Err(HatchError::Spacing);
            }
            let period: f64 = family.dashes.iter().map(|dash| dash.abs()).sum();
            if !family.dashes.is_empty() && period <= LENGTH_EPS {
                return Err(HatchError::Dashes);
            }
            let u = rotate([1.0, 0.0], family.angle);
            let n = [-u[1], u[0]];
            let (mut low, mut high, mut reach) = (f64::INFINITY, f64::NEG_INFINITY, 0.0_f64);
            for point in rings.iter().flatten() {
                let local = [point[0] - family.origin[0], point[1] - family.origin[1]];
                low = low.min(dot(local, n));
                high = high.max(dot(local, n));
                reach = reach.max(dot(local, u).abs());
            }
            let (mut first, mut last) = (0, -1);
            if low <= high {
                first = index((low / family.spacing).ceil())?;
                last = index((high / family.spacing).floor())?;
                if !family.dashes.is_empty() {
                    index((reach + family.shift.abs() * (first.abs().max(last.abs()) as f64)) / period)?;
                }
            }
            lines_total += u64::try_from(last - first + 1).unwrap_or(0);
            frames.push(Frame { u, n, origin: family.origin, first, last });
        }
        let index = frames.first().map_or(0, |frame| frame.first);
        Ok(Self { families, placement, rings, frames, cap, emitted: 0, family: 0, index, line: None, lines_done: 0, lines_total, status: Status::More })
    }

    /// 📊️ The share of lines finished, from 0 to 1.
    pub fn progress(&self) -> f64 {
        if self.status == Status::Done || self.lines_total == 0 {
            1.0
        } else {
            self.lines_done as f64 / self.lines_total as f64
        }
    }

    /// 👣️ Appends to `out` the segments found within `budget` units of work (one per line opened, dash element visited or segment emitted).
    pub fn step(&mut self, budget: usize, out: &mut Vec<Segment>) -> Status {
        let mut work = 0;
        while self.status == Status::More && work < budget {
            work += 1;
            if self.line.is_none() {
                self.open_line();
                continue;
            }
            let Some((from, to)) = self.advance() else { continue };
            if self.emitted == self.cap {
                self.status = Status::Capped;
            } else {
                self.emitted += 1;
                out.push(self.segment(from, to));
            }
        }
        self.status
    }

    fn open_line(&mut self) {
        while let Some(frame) = self.frames.get(self.family) {
            if self.index <= frame.last {
                break;
            }
            self.family += 1;
            self.index = self.frames.get(self.family).map_or(0, |next| next.first);
        }
        let Some(frame) = self.frames.get(self.family) else {
            self.status = Status::Done;
            return;
        };
        let family = self.families[self.family];
        let t = self.index as f64 * family.spacing;
        let local = |p: &[f64; 2]| {
            let d = [p[0] - frame.origin[0], p[1] - frame.origin[1]];
            [dot(d, frame.u), dot(d, frame.n)]
        };
        let mut crossings = Vec::new();
        for ring in &self.rings {
            let mut a = local(&ring[ring.len() - 1]);
            for point in ring {
                let b = local(point);
                if (a[1] > t + LENGTH_EPS) != (b[1] > t + LENGTH_EPS) {
                    crossings.push(a[0] + (t + LENGTH_EPS - a[1]) * (b[0] - a[0]) / (b[1] - a[1]));
                }
                a = b;
            }
        }
        crossings.sort_by(f64::total_cmp);
        let spans: Vec<[f64; 2]> = crossings.chunks_exact(2).filter(|pair| pair[1] - pair[0] > LENGTH_EPS).map(|pair| [pair[0], pair[1]]).collect();
        let mut line = Line { start: self.index as f64 * family.shift, spans, span: 0, cycle: 0, element: 0, offset: 0.0 };
        line.rewind(family.dashes);
        self.line = Some(line);
    }

    fn advance(&mut self) -> Option<(f64, f64)> {
        let dashes = self.families[self.family].dashes;
        let line = self.line.as_mut()?;
        let Some(&[low, high]) = line.spans.get(line.span) else {
            self.line = None;
            self.index += 1;
            self.lines_done += 1;
            return None;
        };
        if dashes.is_empty() {
            line.span += 1;
            return Some((low, high));
        }
        let period: f64 = dashes.iter().map(|dash| dash.abs()).sum();
        let dash = dashes[line.element];
        let begin = line.start + line.cycle as f64 * period + line.offset;
        if begin > high + LENGTH_EPS {
            line.span += 1;
            line.rewind(dashes);
            return None;
        }
        line.offset += dash.abs();
        line.element += 1;
        if line.element == dashes.len() {
            line.element = 0;
            line.offset = 0.0;
            line.cycle += 1;
        }
        if dash == 0.0 {
            return (begin >= low - LENGTH_EPS).then_some((begin, begin));
        }
        let (from, to) = (begin.max(low), (begin + dash).min(high));
        (dash > 0.0 && to - from > LENGTH_EPS).then_some((from, to))
    }

    fn segment(&self, from: f64, to: f64) -> Segment {
        let frame = &self.frames[self.family];
        let t = self.index as f64 * self.families[self.family].spacing;
        let model = |s: f64| {
            let p = [frame.origin[0] + s * frame.u[0] + t * frame.n[0], frame.origin[1] + s * frame.u[1] + t * frame.n[1]];
            let turned = rotate(p, self.placement.angle);
            [self.placement.origin[0] + turned[0] * self.placement.scale, self.placement.origin[1] + turned[1] * self.placement.scale]
        };
        Segment { from: model(from), to: model(to) }
    }
}

impl Line {
    fn rewind(&mut self, dashes: &[f64]) {
        self.element = 0;
        self.offset = 0.0;
        if let Some(&[low, _]) = self.spans.get(self.span) {
            let period: f64 = dashes.iter().map(|dash| dash.abs()).sum();
            if period > 0.0 {
                self.cycle = ((low - self.start) / period).floor() as i64;
            }
        }
    }
}
//#endregion 🔖️Fill

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
