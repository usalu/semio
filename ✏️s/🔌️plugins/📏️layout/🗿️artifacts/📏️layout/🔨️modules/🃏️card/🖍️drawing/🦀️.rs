//! 🖍️ The card-local drawing: paths, images and clipped affine groups in paint order, y down, origin at the card's top left.

/// 📍️ `[x, y]`.
pub type CardPoint = [f64; 2];
/// 🎨️ Straight-alpha RGBA, each channel in `0..=1`.
pub type CardColor = [f32; 4];
/// 📐️ `[a, b, c, d, e, f]`: `x' = a·x + c·y + e`, `y' = b·x + d·y + f`, the order of the canvas and SVG `matrix`.
pub type CardAffine = [f64; 6];
/// 🟰️ The map that moves nothing.
pub const IDENTITY: CardAffine = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// ✏️ One path step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CardSegment {
    Move { to: CardPoint },
    Line { to: CardPoint },
    Quad { ctrl: CardPoint, to: CardPoint },
    Cubic { ctrl1: CardPoint, ctrl2: CardPoint, to: CardPoint },
    Close,
}

impl CardSegment {
    /// 🗺️ The same step with every point mapped.
    pub fn map(self, map: impl Fn(CardPoint) -> CardPoint) -> Self {
        match self {
            Self::Move { to } => Self::Move { to: map(to) },
            Self::Line { to } => Self::Line { to: map(to) },
            Self::Quad { ctrl, to } => Self::Quad { ctrl: map(ctrl), to: map(to) },
            Self::Cubic { ctrl1, ctrl2, to } => Self::Cubic { ctrl1: map(ctrl1), ctrl2: map(ctrl2), to: map(to) },
            Self::Close => Self::Close,
        }
    }

    /// 📍️ Every point the step names, control points included.
    pub fn points(&self) -> impl Iterator<Item = CardPoint> {
        let (points, count) = match *self {
            Self::Move { to } | Self::Line { to } => ([to, to, to], 1),
            Self::Quad { ctrl, to } => ([ctrl, to, to], 2),
            Self::Cubic { ctrl1, ctrl2, to } => ([ctrl1, ctrl2, to], 3),
            Self::Close => ([[0.0; 2]; 3], 0),
        };
        points.into_iter().take(count)
    }
}

/// 🌀️ How overlapping contours fill.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardRule {
    #[default]
    NonZero,
    EvenOdd,
}

/// 🧢️ How an open stroke ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardCap {
    #[default]
    Butt,
    Round,
    Square,
}

/// 🪚️ How two stroke segments meet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardJoin {
    #[default]
    Miter,
    Round,
    Bevel,
}

/// 🖊️ A solid stroke in local units; an empty `dash` is continuous.
#[derive(Clone, Debug, PartialEq)]
pub struct CardStroke {
    pub color: CardColor,
    pub width: f64,
    pub cap: CardCap,
    pub join: CardJoin,
    pub miter_limit: f64,
    pub dash: Vec<f64>,
    pub dash_offset: f64,
}

impl CardStroke {
    /// 🖊️ A continuous butt-capped, mitred stroke.
    pub fn solid(color: CardColor, width: f64) -> Self {
        Self { color, width, cap: CardCap::Butt, join: CardJoin::Miter, miter_limit: 10.0, dash: Vec::new(), dash_offset: 0.0 }
    }
}

/// 🛤️ One painted outline: fill first, stroke on top.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardPath {
    pub segments: Vec<CardSegment>,
    pub rule: CardRule,
    pub fill: Option<CardColor>,
    pub stroke: Option<CardStroke>,
}

/// 🖼️ Straight-alpha RGBA8 pixels, row by row from the top, stretched over a local rectangle. `window` is the part
/// `[left, top, width, height]` of the whole source picture they cover, as fractions of its sides.
#[derive(Clone, Debug, PartialEq)]
pub struct CardImage {
    pub at: CardPoint,
    pub size: [f64; 2],
    pub columns: u32,
    pub rows: u32,
    pub pixels: Vec<u8>,
    pub window: [f64; 4],
}

/// ✂️ The outline outside which a group paints nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct CardClip {
    pub segments: Vec<CardSegment>,
    pub rule: CardRule,
}

/// 🌳️ One node in paint order. The clip of a group is given in the group's own coordinates; its `alpha` fades the group's
/// finished picture as one unit.
#[derive(Clone, Debug, PartialEq)]
pub enum CardNode {
    Path(CardPath),
    Image(CardImage),
    Group { transform: CardAffine, clip: Option<CardClip>, alpha: f32, children: Vec<CardNode> },
}

/// 🃏️ Everything a card paints, for one card size.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardDrawing {
    pub size: [f64; 2],
    pub nodes: Vec<CardNode>,
}

impl CardDrawing {
    /// ⚖️ Retained heap bytes.
    pub fn bytes(&self) -> usize {
        fn nodes(list: &[CardNode]) -> usize {
            list.iter().map(|node| size_of::<CardNode>() + match node {
                CardNode::Path(path) => size_of_val(path.segments.as_slice()),
                CardNode::Image(image) => image.pixels.len(),
                CardNode::Group { clip, children, .. } => clip.as_ref().map_or(0, |clip| size_of_val(clip.segments.as_slice())) + nodes(children),
            }).sum()
        }
        nodes(&self.nodes)
    }
}

/// 📍️ Maps one point.
pub fn apply(map: &CardAffine, point: CardPoint) -> CardPoint {
    [map[0] * point[0] + map[2] * point[1] + map[4], map[1] * point[0] + map[3] * point[1] + map[5]]
}

/// 🔗️ `outer ∘ inner`: `inner` runs first.
pub fn compose(outer: &CardAffine, inner: &CardAffine) -> CardAffine {
    [
        outer[0] * inner[0] + outer[2] * inner[1],
        outer[1] * inner[0] + outer[3] * inner[1],
        outer[0] * inner[2] + outer[2] * inner[3],
        outer[1] * inner[2] + outer[3] * inner[3],
        outer[0] * inner[4] + outer[2] * inner[5] + outer[4],
        outer[1] * inner[4] + outer[3] * inner[5] + outer[5],
    ]
}

/// 🧭️ Places a drawing of `size` into frame bounds turned by `rotation` radians about their centre.
pub fn placement(size: [f64; 2], x: f64, y: f64, width: f64, height: f64, rotation: f64) -> CardAffine {
    let scale = [if size[0] > 0.0 { width / size[0] } else { 1.0 }, if size[1] > 0.0 { height / size[1] } else { 1.0 }];
    let (sin, cos) = rotation.sin_cos();
    let centre = [x + width * 0.5, y + height * 0.5];
    let corner = [-width * 0.5, -height * 0.5];
    [
        cos * scale[0],
        sin * scale[0],
        -sin * scale[1],
        cos * scale[1],
        centre[0] + corner[0] * cos - corner[1] * sin,
        centre[1] + corner[0] * sin + corner[1] * cos,
    ]
}

/// ▭️ A closed axis-aligned rectangle.
pub fn rectangle(x: f64, y: f64, width: f64, height: f64) -> Vec<CardSegment> {
    vec![
        CardSegment::Move { to: [x, y] },
        CardSegment::Line { to: [x + width, y] },
        CardSegment::Line { to: [x + width, y + height] },
        CardSegment::Line { to: [x, y + height] },
        CardSegment::Close,
    ]
}
