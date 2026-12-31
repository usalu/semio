//! 🧩️ The planar nesting problem: parts, stock and rules. Lengths are millimetres, angles radians.

/// 📍️ A point or vector `[x, y]`.
pub type Point = [f64; 2];

/// ➰️ One boundary edge, starting where the previous one ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Line { to: Point },
    /// 🌙️ Circular arc; `bulge` is `tan(sweep / 4)`, positive counter-clockwise.
    Arc { to: Point, bulge: f64 },
    Quadratic { control: Point, to: Point },
    Cubic { first: Point, second: Point, to: Point },
}

impl Edge {
    /// 🎯️ Where the edge ends.
    pub const fn to(&self) -> Point {
        match *self {
            Self::Line { to } | Self::Arc { to, .. } | Self::Quadratic { to, .. } | Self::Cubic { to, .. } => to,
        }
    }
}

/// ⭕️ A closed boundary; a last edge that does not return to `start` is closed by a line. Either winding.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contour {
    pub start: Point,
    pub edges: Vec<Edge>,
}

impl Contour {
    /// 🔷️ The closed polygon through `points`.
    pub fn polygon(points: &[Point]) -> Self {
        Self { start: points.first().copied().unwrap_or_default(), edges: points.iter().skip(1).map(|&to| Edge::Line { to }).collect() }
    }

    /// ▭️ The axis parallel rectangle from the origin.
    pub fn rectangle(width: f64, height: f64) -> Self {
        Self::polygon(&[[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]])
    }

    /// ⚪️ A circle.
    pub fn circle(centre: Point, radius: f64) -> Self {
        let start = [centre[0] - radius, centre[1]];
        Self { start, edges: vec![Edge::Arc { to: [centre[0] + radius, centre[1]], bulge: 1.0 }, Edge::Arc { to: start, bulge: 1.0 }] }
    }
}

/// 🔄️ Orientations a part may take.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Rotation {
    #[default]
    Fixed,
    /// 🪜️ Every multiple of the angle.
    Step(f64),
    List(Vec<f64>),
    Free,
}

/// 🧱️ One part and how many copies of it are wanted.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanarPart {
    pub outline: Contour,
    pub holes: Vec<Contour>,
    pub quantity: u32,
    /// 🥇️ Higher is placed first and left out last.
    pub priority: i32,
    pub value: f64,
    pub rotation: Rotation,
    pub mirrorable: bool,
    /// 🌾️ Grain direction in the part's own frame; aligned with the sheet grain modulo a half turn.
    pub grain: Option<f64>,
    pub material: Option<String>,
    pub thickness: Option<f64>,
    pub spacing: f64,
    /// 📋️ Indices of usable stock. None allows all stock.
    pub allowed_stock: Option<Vec<u32>>,
    /// 🧲️ Copies of parts sharing a group go on one sheet.
    pub group: Option<u32>,
    /// 💎️ Least sheet grade the part accepts (higher is better); `None` accepts any.
    pub minimum_grade: Option<u32>,
}

impl PlanarPart {
    /// 🎯️ Whether this part allows the specified stock index.
    pub fn allows_stock(&self, stock: u32) -> bool {
        self.allowed_stock.as_ref().is_none_or(|allowed| allowed.contains(&stock))
    }
}

impl Default for PlanarPart {
    fn default() -> Self {
        Self { outline: Contour::default(), holes: Vec::new(), quantity: 1, priority: 0, value: 0.0, rotation: Rotation::Fixed, mirrorable: false, grain: None, material: None, thickness: None, spacing: 0.0, allowed_stock: None, group: None, minimum_grade: None }
    }
}

/// 🟨️ A sheet region lowered to a grade; area outside every zone has the top grade.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    pub contour: Contour,
    pub grade: u32,
}

/// 📏️ Unusable border of a sheet; irregular sheets use the largest side along their whole boundary.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Margins {
    pub left: f64,
    pub right: f64,
    pub bottom: f64,
    pub top: f64,
}

/// 🗒️ One sheet type.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanarStock {
    pub outline: Contour,
    pub holes: Vec<Contour>,
    pub defects: Vec<Contour>,
    pub zones: Vec<Zone>,
    /// ♾️ `None` means as many as needed.
    pub quantity: Option<u32>,
    pub cost: f64,
    pub material: Option<String>,
    pub thickness: Option<f64>,
    pub grain: Option<f64>,
    /// ♻️ A leftover from an earlier job; used before new sheets.
    pub remnant: bool,
    pub margins: Margins,
}

impl Default for PlanarStock {
    fn default() -> Self {
        Self { outline: Contour::default(), holes: Vec::new(), defects: Vec::new(), zones: Vec::new(), quantity: Some(1), cost: 1.0, material: None, thickness: None, grain: None, remnant: false, margins: Margins::default() }
    }
}

impl PlanarStock {
    /// ▭️ A rectangular sheet.
    pub fn rectangle(width: f64, height: f64) -> Self {
        Self { outline: Contour::rectangle(width, height), ..Self::default() }
    }
}

/// 🎯️ What the solver improves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Objective {
    /// 📏️ Shortest used length along x (towards the start corner).
    MinimiseExtent,
    #[default]
    MinimiseCount,
    MinimiseCost,
    /// 💰️ Most total part value on the available stock.
    MaximiseValue,
}

/// 📐️ Sheet corner the layout grows from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corner {
    #[default]
    BottomLeft,
    BottomRight,
    TopLeft,
    TopRight,
}

/// 📜️ Rules of one run.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanarRules {
    pub spacing: f64,
    pub kerf: f64,
    pub objective: Objective,
    pub part_in_hole: bool,
    pub common_line: bool,
    pub guillotine: bool,
    pub corner: Corner,
    pub work_limit: Option<u64>,
    /// 🔍️ Largest deviation when curves become polygons.
    pub tolerance: f64,
    /// 🧵️ Independent search lanes; the layout depends on this, never on the thread count.
    pub lanes: u32,
}

impl Default for PlanarRules {
    fn default() -> Self {
        Self { spacing: 0.0, kerf: 0.0, objective: Objective::MinimiseCount, part_in_hole: true, common_line: false, guillotine: false, corner: Corner::BottomLeft, work_limit: None, tolerance: 0.1, lanes: 4 }
    }
}

/// 🧩️ Everything a planar run needs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanarProblem {
    pub parts: Vec<PlanarPart>,
    pub stock: Vec<PlanarStock>,
    pub rules: PlanarRules,
}
