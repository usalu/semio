//! 🔷️ The shape card: an ellipse, rectangle, regular polygon or star that fills its frame, or a line with arrow heads across it.
//! Everything, stroke and heads included, stays inside the card.
//!
//! @see 🧪️ `🧪️tests/🦀️.rs` for the closed forms and `🧪️tests/🟦️.ts` for the comparison with Skia.

use semio_s_artifact_layout_card::*;
use std::f64::consts::{PI, TAU};

const fn label(en: &'static str, de: &'static str) -> CardLabel {
    CardLabel { en, de }
}

const fn field(key: &'static str, en: &'static str, de: &'static str, kind: CardFieldKind, default: &'static str) -> CardField {
    CardField { key, label: label(en, de), kind, default }
}

const fn choice(value: &'static str, en: &'static str, de: &'static str) -> CardChoice {
    CardChoice { value, label: label(en, de) }
}

const fn range(minimum: f64, maximum: f64, step: f64) -> CardFieldKind {
    CardFieldKind::Number { minimum, maximum, step }
}

const RADIUS: CardFieldKind = range(0.0, 10_000.0, 1.0);

const ARROWS: CardFieldKind = CardFieldKind::Choice {
    options: &[choice("none", "None", "Keine"), choice("triangle", "Triangle", "Dreieck"), choice("open", "Open", "Offen"), choice("bar", "Bar", "Querstrich"), choice("dot", "Dot", "Punkt")],
};

static FIELDS: &[CardField] = &[
    field("shape", "Shape", "Form", CardFieldKind::Choice { options: &[choice("ellipse", "Ellipse", "Ellipse"), choice("rectangle", "Rectangle", "Rechteck"), choice("polygon", "Polygon", "Vieleck"), choice("star", "Star", "Stern"), choice("line", "Line", "Linie")] }, "\"ellipse\""),
    field("regular", "Keep proportions", "Proportionen wahren", CardFieldKind::Flag, "false"),
    field("corners", "Corners", "Ecken", range(3.0, 64.0, 1.0), "5"),
    field("inset", "Star inset", "Sterntiefe", range(0.05, 1.0, 0.05), "0.4"),
    field("direction", "Line direction", "Linienrichtung", CardFieldKind::Choice { options: &[choice("horizontal", "Horizontal", "Waagerecht"), choice("vertical", "Vertical", "Senkrecht"), choice("falling", "Falling diagonal", "Fallende Diagonale"), choice("rising", "Rising diagonal", "Steigende Diagonale")] }, "\"horizontal\""),
    field("radius", "Corner radius", "Eckenradius", RADIUS, "0"),
    field("separateCorners", "Separate corners", "Ecken einzeln", CardFieldKind::Flag, "false"),
    field("radiusTopLeft", "Radius top left", "Radius oben links", RADIUS, "0"),
    field("radiusTopRight", "Radius top right", "Radius oben rechts", RADIUS, "0"),
    field("radiusBottomRight", "Radius bottom right", "Radius unten rechts", RADIUS, "0"),
    field("radiusBottomLeft", "Radius bottom left", "Radius unten links", RADIUS, "0"),
    field("fill", "Fill", "Füllung", CardFieldKind::Color, "\"#3b82f6ff\""),
    field("stroke", "Stroke", "Kontur", CardFieldKind::Color, "\"#1e293bff\""),
    field("strokeWidth", "Stroke width", "Konturbreite", range(0.0, 1000.0, 0.5), "1"),
    field("cap", "Line caps", "Linienenden", CardFieldKind::Choice { options: &[choice("butt", "Butt", "Stumpf"), choice("round", "Round", "Rund"), choice("square", "Square", "Quadratisch")] }, "\"butt\""),
    field("join", "Line joins", "Linienecken", CardFieldKind::Choice { options: &[choice("miter", "Miter", "Gehrung"), choice("round", "Round", "Rund"), choice("bevel", "Bevel", "Fase")] }, "\"round\""),
    field("dash", "Dash length", "Strichlänge", range(0.0, 1000.0, 0.5), "0"),
    field("gap", "Gap length (0: as dash)", "Lückenlänge (0: wie Strich)", range(0.0, 1000.0, 0.5), "0"),
    field("startArrow", "Start arrow head", "Pfeilspitze am Anfang", ARROWS, "\"none\""),
    field("endArrow", "End arrow head", "Pfeilspitze am Ende", ARROWS, "\"none\""),
    field("arrowSize", "Arrow head size (stroke widths)", "Pfeilspitzengröße (Konturbreiten)", range(2.0, 20.0, 0.5), "4"),
];

/// 📇️ What the host shows for shape cards.
pub static DESCRIPTOR: CardDescriptor = CardDescriptor {
    kind: "shape",
    label: label("Shape", "Form"),
    description: label("An ellipse, rectangle, polygon, star, line or arrow", "Eine Ellipse, ein Rechteck, ein Vieleck, ein Stern, eine Linie oder ein Pfeil"),
    icon: "shapes",
    default_size: [160.0, 120.0],
    fields: FIELDS,
    media: &[],
};

/// 🧩️ The registry row.
pub const ENTRY: CardEntry = CardEntry { descriptor: &DESCRIPTOR, open: |input| Box::new(ShapeJob(input)) };

const SHORTEST_DASH: f64 = 0.25;
const MITER_LIMIT: f64 = 10.0;

struct ShapeJob(CardInput);

impl CardJob for ShapeJob {
    fn step(&mut self, _: CardBudget, _: &dyn CardServices) -> CardTurn {
        let size = self.0.size;
        if !size.iter().all(|side| side.is_finite() && *side > 0.0) {
            return CardTurn::Refused { issue: CardIssue { code: "card.shape.size", severity: CardSeverity::Error, en: "A shape needs a frame with a positive size.".into(), de: "Eine Form braucht einen Rahmen mit positiver Größe.".into() } };
        }
        let pen = Pen::of(&self.0.content, size);
        let nodes = if self.0.content.text(&DESCRIPTOR, "shape") == "line" { line(&self.0.content, size, &pen) } else { area(&self.0.content, size, &pen) };
        CardTurn::Ready { drawing: CardDrawing { size, nodes }, issues: Vec::new() }
    }
}

fn number(content: &CardContent, key: &str) -> f64 {
    let value = content.number(&DESCRIPTOR, key);
    match DESCRIPTOR.field(key).map(|field| field.kind) {
        Some(CardFieldKind::Number { minimum, maximum, .. }) => value.max(minimum).min(maximum),
        _ => value,
    }
}

struct Pen {
    color: CardColor,
    width: f64,
    cap: CardCap,
    join: CardJoin,
    dash: Vec<f64>,
}

impl Pen {
    fn of(content: &CardContent, size: [f64; 2]) -> Self {
        let [dash, gap] = ["dash", "gap"].map(|key| number(content, key));
        let cap = match content.text(&DESCRIPTOR, "cap").as_str() {
            "round" => CardCap::Round,
            "square" => CardCap::Square,
            _ => CardCap::Butt,
        };
        let join = match content.text(&DESCRIPTOR, "join").as_str() {
            "miter" => CardJoin::Miter,
            "bevel" => CardJoin::Bevel,
            _ => CardJoin::Round,
        };
        let dash = if dash > 0.0 { [dash, if gap > 0.0 { gap } else { dash }].map(|length| length.max(SHORTEST_DASH)).to_vec() } else { Vec::new() };
        Self { color: content.color(&DESCRIPTOR, "stroke"), width: number(content, "strokeWidth").min(size[0].min(size[1])), cap, join, dash }
    }

    fn stroke(&self) -> Option<CardStroke> {
        (self.width > 0.0).then(|| CardStroke { cap: self.cap, join: self.join, miter_limit: MITER_LIMIT, dash: self.dash.clone(), ..CardStroke::solid(self.color, self.width) })
    }
}

fn group(size: [f64; 2], clip: bool, alpha: f32, children: Vec<CardNode>) -> Vec<CardNode> {
    if !clip && alpha >= 1.0 {
        return children;
    }
    let clip = clip.then(|| CardClip { segments: drawing::rectangle(0.0, 0.0, size[0], size[1]), rule: CardRule::NonZero });
    vec![CardNode::Group { transform: IDENTITY, clip, alpha, children }]
}

fn area(content: &CardContent, size: [f64; 2], pen: &Pen) -> Vec<CardNode> {
    let width = pen.width;
    let shape = content.text(&DESCRIPTOR, "shape");
    let shortest = (size[0].min(size[1]) - width).max(0.0);
    let mut inner = if content.flag(&DESCRIPTOR, "regular") { [shortest; 2] } else { size.map(|side| (side - width).max(0.0)) };
    let at = [(size[0] - inner[0]) * 0.5, (size[1] - inner[1]) * 0.5];
    let corners = number(content, "corners").round() as usize;
    let mut clip = width > 0.0 && pen.cap == CardCap::Square && !pen.dash.is_empty();
    let segments = match shape.as_str() {
        "rectangle" => {
            let radii = if content.flag(&DESCRIPTOR, "separateCorners") {
                ["radiusTopLeft", "radiusTopRight", "radiusBottomRight", "radiusBottomLeft"].map(|key| number(content, key))
            } else {
                [number(content, "radius"); 4]
            };
            rounded(at, inner, fitted(inner, radii).map(|radius| [radius; 2]))
        }
        "polygon" | "star" => {
            let inset = number(content, "inset");
            let (count, inset) = if shape == "star" { (corners * 2, inset) } else { (corners, 1.0) };
            let reach = |index: usize| if index % 2 == 0 { 1.0 } else { inset };
            if pen.join == CardJoin::Miter && width > 0.0 {
                for _ in 0..24 {
                    let over = overflow(&ring(size, inner, count, reach), size, width * 0.5);
                    inner = [0, 1].map(|axis| (inner[axis] - 2.0 * over[axis]).max(0.0));
                }
                clip |= inner.iter().any(|side| *side <= 0.0) || overflow(&ring(size, inner, count, reach), size, width * 0.5).iter().any(|over| *over > 0.01);
            }
            closed(&ring(size, inner, count, reach))
        }
        _ => rounded(at, inner, [[inner[0] * 0.5, inner[1] * 0.5]; 4]),
    };
    let path = CardPath { segments, rule: CardRule::NonZero, fill: Some(content.color(&DESCRIPTOR, "fill")), stroke: pen.stroke() };
    group(size, clip, 1.0, vec![CardNode::Path(path)])
}

fn ring(size: [f64; 2], inner: [f64; 2], count: usize, reach: impl Fn(usize) -> f64) -> Vec<CardPoint> {
    (0..count)
        .map(|index| {
            let (sin, cos) = (index as f64 / count as f64 * TAU - PI / 2.0).sin_cos();
            [size[0] * 0.5 + cos * inner[0] * 0.5 * reach(index), size[1] * 0.5 + sin * inner[1] * 0.5 * reach(index)]
        })
        .collect()
}

fn polyline(points: &[CardPoint]) -> Vec<CardSegment> {
    points.iter().enumerate().map(|(index, &to)| if index == 0 { CardSegment::Move { to } } else { CardSegment::Line { to } }).collect()
}

fn closed(points: &[CardPoint]) -> Vec<CardSegment> {
    let mut segments = polyline(points);
    segments.push(CardSegment::Close);
    segments
}

fn unit(from: CardPoint, to: CardPoint) -> CardPoint {
    let length = (to[0] - from[0]).hypot(to[1] - from[1]);
    [(to[0] - from[0]) / length, (to[1] - from[1]) / length]
}

fn overflow(points: &[CardPoint], size: [f64; 2], half: f64) -> [f64; 2] {
    let count = points.len();
    let mut over = [0.0f64; 2];
    for index in 0..count {
        let at = points[index];
        let (before, after) = (unit(points[(index + count - 1) % count], at), unit(at, points[(index + 1) % count]));
        let side = if before[0] * after[1] - before[1] * after[0] > 0.0 { -half } else { half };
        let [a, b] = [before, after].map(|along| [-along[1] * side, along[0] * side]);
        let cosine = before[0] * after[0] + before[1] * after[1];
        let mitred = (2.0 / (1.0 + cosine).max(1e-12)).sqrt() <= MITER_LIMIT;
        let tips = if mitred { [[(a[0] + b[0]) / (1.0 + cosine), (a[1] + b[1]) / (1.0 + cosine)]; 2] } else { [a, b] };
        for tip in tips {
            over = [0, 1].map(|axis| over[axis].max(-(at[axis] + tip[axis])).max(at[axis] + tip[axis] - size[axis]));
        }
    }
    over
}

fn fitted([width, height]: [f64; 2], radii: [f64; 4]) -> [f64; 4] {
    let [top_left, top_right, bottom_right, bottom_left] = radii;
    let scale = [(width, top_left + top_right), (width, bottom_left + bottom_right), (height, top_left + bottom_left), (height, top_right + bottom_right)]
        .into_iter()
        .filter(|(_, sum)| *sum > 0.0)
        .fold(1.0f64, |scale, (side, sum)| scale.min(side / sum));
    radii.map(|radius| radius * scale)
}

fn rounded([left, top]: CardPoint, [width, height]: [f64; 2], radii: [[f64; 2]; 4]) -> Vec<CardSegment> {
    const KAPPA: f64 = 0.552_284_749_830_793_4;
    if radii.iter().all(|radius| radius[0] <= 0.0 || radius[1] <= 0.0) {
        return drawing::rectangle(left, top, width, height);
    }
    let (right, bottom) = (left + width, top + height);
    let [top_left, top_right, bottom_right, bottom_left] = radii;
    let mut segments = vec![CardSegment::Move { to: [left + top_left[0], top] }];
    let mut corner = |from: CardPoint, at: CardPoint, to: CardPoint| {
        segments.push(CardSegment::Line { to: from });
        if from != to {
            let toward = |end: CardPoint| [end[0] + (at[0] - end[0]) * KAPPA, end[1] + (at[1] - end[1]) * KAPPA];
            segments.push(CardSegment::Cubic { ctrl1: toward(from), ctrl2: toward(to), to });
        }
    };
    corner([right - top_right[0], top], [right, top], [right, top + top_right[1]]);
    corner([right, bottom - bottom_right[1]], [right, bottom], [right - bottom_right[0], bottom]);
    corner([left + bottom_left[0], bottom], [left, bottom], [left, bottom - bottom_left[1]]);
    corner([left, top + top_left[1]], [left, top], [left + top_left[0], top]);
    segments.push(CardSegment::Close);
    segments
}

#[derive(Clone, Copy, PartialEq)]
enum Head {
    None,
    Triangle,
    Open,
    Bar,
    Dot,
}

/// 🏹️ One end of a line: its head, the head's length and the pen. Offsets are `[along outward, across, disc radius]` from
/// the outermost point.
#[derive(Clone, Copy)]
struct End {
    head: Head,
    length: f64,
    width: f64,
    cap: CardCap,
}

impl End {
    fn of(content: &CardContent, key: &str, size: [f64; 2], pen: &Pen) -> Self {
        let head = match content.text(&DESCRIPTOR, key).as_str() {
            "triangle" => Head::Triangle,
            "open" => Head::Open,
            "bar" => Head::Bar,
            "dot" => Head::Dot,
            _ => Head::None,
        };
        let (across, run) = match content.text(&DESCRIPTOR, "direction").as_str() {
            "vertical" => (size[0], size[1]),
            "falling" | "rising" => (size[0].min(size[1]) * 0.5, size[0].hypot(size[1])),
            _ => (size[1], size[0]),
        };
        let heads = ["startArrow", "endArrow"].iter().filter(|key| content.text(&DESCRIPTOR, key) != "none").count();
        let limit = across.min(run * 0.8 / heads.max(1) as f64);
        let limit = if head == Head::Open { limit - pen.width } else { limit };
        let length = (number(content, "arrowSize") * pen.width).min(limit);
        Self { head: if length > pen.width { head } else { Head::None }, length, width: pen.width, cap: pen.cap }
    }

    fn vertex(&self) -> f64 {
        self.width * 5.0f64.sqrt() * 0.5
    }

    fn extremes(&self) -> Vec<[f64; 3]> {
        let (half, length) = (self.width * 0.5, self.length);
        let mirrored = |along: f64, across: f64| [[along, across, 0.0], [along, -across, 0.0]];
        match self.head {
            Head::None => match self.cap {
                CardCap::Butt => mirrored(0.0, half).to_vec(),
                CardCap::Round => vec![[0.0, 0.0, half]],
                CardCap::Square => mirrored(half, half).to_vec(),
            },
            Head::Triangle => [mirrored(0.0, 0.0), mirrored(-length, length * 0.5), mirrored(-length, half)].concat(),
            Head::Open => {
                let (back, skew) = (-self.vertex() - length, self.width / 5.0f64.sqrt());
                [mirrored(0.0, 0.0), mirrored(back + skew * 0.5, length * 0.5 + skew)].concat()
            }
            Head::Bar => [mirrored(0.0, length * 0.5), mirrored(-self.width, length * 0.5)].concat(),
            Head::Dot => vec![[-length * 0.375, 0.0, length * 0.375]],
        }
    }

    fn shortening(&self) -> f64 {
        match self.head {
            Head::None => 0.0,
            Head::Triangle => self.length * 0.75,
            Head::Open => self.vertex() + if self.cap == CardCap::Square { self.width * 0.5 } else { 0.0 },
            Head::Bar => self.width * 0.5,
            Head::Dot => self.length * 0.375,
        }
    }

    fn node(&self, tip: CardPoint, out: CardPoint, color: CardColor) -> Option<CardNode> {
        let (length, half) = (self.length, self.length * 0.5);
        let at = |along: f64, across: f64| [tip[0] + out[0] * along - out[1] * across, tip[1] + out[1] * along + out[0] * across];
        let filled = |segments| CardPath { segments, fill: Some(color), ..CardPath::default() };
        let stroked = |segments| CardPath { segments, stroke: Some(CardStroke { miter_limit: MITER_LIMIT, ..CardStroke::solid(color, self.width) }), ..CardPath::default() };
        let path = match self.head {
            Head::None => return None,
            Head::Triangle => filled(closed(&[tip, at(-length, half), at(-length, -half)])),
            Head::Open => {
                let vertex = -self.vertex();
                stroked(polyline(&[at(vertex - length, half), at(vertex, 0.0), at(vertex - length, -half)]))
            }
            Head::Bar => stroked(polyline(&[at(-self.width * 0.5, half), at(-self.width * 0.5, -half)])),
            Head::Dot => {
                let radius = length * 0.375;
                let [x, y] = at(-radius, 0.0);
                filled(rounded([x - radius, y - radius], [radius * 2.0; 2], [[radius; 2]; 4]))
            }
        };
        Some(CardNode::Path(path))
    }
}

fn line(content: &CardContent, size: [f64; 2], pen: &Pen) -> Vec<CardNode> {
    if pen.width <= 0.0 {
        return Vec::new();
    }
    let [width, height] = size;
    let corners = match content.text(&DESCRIPTOR, "direction").as_str() {
        "vertical" => [[width * 0.5, 0.0], [width * 0.5, height]],
        "falling" => [[0.0, 0.0], size],
        "rising" => [[0.0, height], [width, 0.0]],
        _ => [[0.0, height * 0.5], [width, height * 0.5]],
    };
    let ends = ["startArrow", "endArrow"].map(|key| End::of(content, key, size, pen));
    let extremes = ends.map(|end| end.extremes());
    let sign = [0, 1].map(|axis| if corners[1][axis] > corners[0][axis] { 1.0 } else if corners[1][axis] < corners[0][axis] { -1.0 } else { 0.0 });
    let mut tips = corners;
    for _ in 0..8 {
        let along = unit(tips[0], tips[1]);
        if !along[0].is_finite() {
            break;
        }
        let pad: [f64; 2] = std::array::from_fn(|axis| {
            let reach = extremes.iter().flatten().map(|[a, b, radius]| {
                let offset = if axis == 0 { along[0] * a - along[1] * b } else { along[1] * a + along[0] * b };
                sign[axis] * offset + radius
            });
            if sign[axis] == 0.0 { 0.0 } else { reach.fold(0.0f64, f64::max).min(size[axis] * 0.5) }
        });
        tips = [0, 1].map(|end| std::array::from_fn(|axis| corners[end][axis] + if end == 0 { 1.0 } else { -1.0 } * sign[axis] * pad[axis]));
    }
    let mut along = unit(tips[0], tips[1]);
    if !along[0].is_finite() {
        along = unit(corners[0], corners[1]);
    }
    let outward = [[-along[0], -along[1]], along];
    let fits = (0..2).all(|end| {
        extremes[end].iter().all(|[a, b, radius]| {
            let out = outward[end];
            let point = [tips[end][0] + out[0] * a - out[1] * b, tips[end][1] + out[1] * a + out[0] * b];
            (0..2).all(|axis| point[axis] - radius >= -1e-6 && point[axis] + radius <= size[axis] + 1e-6)
        })
    });
    let headed = ends.iter().any(|end| end.head != Head::None);
    let alpha = if headed { pen.color[3] } else { 1.0 };
    let color = if headed { [pen.color[0], pen.color[1], pen.color[2], 1.0] } else { pen.color };
    let mut nodes = Vec::new();
    let [from, to] = [0, 1].map(|end| std::array::from_fn::<f64, 2, _>(|axis| tips[end][axis] - outward[end][axis] * ends[end].shortening()));
    if (to[0] - from[0]) * along[0] + (to[1] - from[1]) * along[1] > 0.0 {
        let stroke = pen.stroke().map(|stroke| CardStroke { color, ..stroke });
        nodes.push(CardNode::Path(CardPath { segments: polyline(&[from, to]), stroke, ..CardPath::default() }));
    }
    nodes.extend((0..2).filter_map(|end| ends[end].node(tips[end], outward[end], color)));
    group(size, !fits, alpha, nodes)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
