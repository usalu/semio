//! 🔷️ Silhouette and glyph of every widget kind of the DAG model: an outline inside the unchanged footprint and a line drawing that name the kind at every level without colour. See [`super`].

use super::*;

/// 🎭️ What kind of widget a node is drawn as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DagNodeShape {
    Operator,
    Slider,
    Toggle,
    Choice,
    Colour,
    Date,
    Text,
    Button,
    Note,
    Image,
    Variable,
    Preview,
    Action,
    Export,
    Cluster,
    Call,
    Loop,
    ArtifactRead,
    ArtifactCreate,
    ArtifactUpdate,
    Screen,
    App,
}

/// 📚️ Every shape, in declaration order.
pub const DAG_NODE_SHAPES: [DagNodeShape; 22] = {
    use self::DagNodeShape::*;
    [Operator, Slider, Toggle, Choice, Colour, Date, Text, Button, Note, Image, Variable, Preview, Action, Export, Cluster, Call, Loop, ArtifactRead, ArtifactCreate, ArtifactUpdate, Screen, App]
};

/// 🏷️ What the text of an icon row starts with when the engine draws the glyph of a shape instead of an icon.
pub const DAG_SHAPE_ICON_PREFIX: &str = "shape:";

impl DagNodeShape {
    pub fn id(self) -> &'static str {
        match self {
            Self::Operator => "operator",
            Self::Slider => "slider",
            Self::Toggle => "switch",
            Self::Choice => "choice",
            Self::Colour => "colour",
            Self::Date => "date",
            Self::Text => "text",
            Self::Button => "button",
            Self::Note => "note",
            Self::Image => "image",
            Self::Variable => "variable",
            Self::Preview => "preview",
            Self::Action => "action",
            Self::Export => "export",
            Self::Cluster => "cluster",
            Self::Call => "call",
            Self::Loop => "loop",
            Self::ArtifactRead => "artifactRead",
            Self::ArtifactCreate => "artifactCreate",
            Self::ArtifactUpdate => "artifactUpdate",
            Self::Screen => "screen",
            Self::App => "app",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        DAG_NODE_SHAPES.into_iter().find(|shape| shape.id() == id)
    }
}

/// 🪪️ The shape a host named, else the one the node kind and its control say.
pub fn dag_node_shape(node: &DagNodeSpec, facts: Option<&DagNodeFacts>) -> DagNodeShape {
    if let Some(shape) = facts.and_then(|facts| facts.shape) {
        return shape;
    }
    match &node.kind {
        DagNodeKind::Slider { .. } => DagNodeShape::Slider,
        DagNodeKind::Select { .. } => DagNodeShape::Choice,
        DagNodeKind::Note { .. } => DagNodeShape::Note,
        DagNodeKind::Image { .. } => DagNodeShape::Image,
        DagNodeKind::Preview { .. } => DagNodeShape::Preview,
        DagNodeKind::Action { .. } => DagNodeShape::Action,
        DagNodeKind::Export { .. } => DagNodeShape::Export,
        DagNodeKind::Cluster { .. } => DagNodeShape::Cluster,
        DagNodeKind::Screen { .. } => DagNodeShape::Screen,
        DagNodeKind::AppInstance { .. } => DagNodeShape::App,
        DagNodeKind::Computation { .. } => match facts.and_then(|facts| facts.control.as_ref()).map(|control| control.kind).filter(|_| node.inputs().is_empty()) {
            Some(DagControlKind::Slider) => DagNodeShape::Slider,
            Some(DagControlKind::Toggle) => DagNodeShape::Toggle,
            Some(DagControlKind::Choice) => DagNodeShape::Choice,
            Some(DagControlKind::Colour) => DagNodeShape::Colour,
            Some(DagControlKind::Date) => DagNodeShape::Date,
            Some(DagControlKind::Text) => DagNodeShape::Text,
            Some(DagControlKind::Button) => DagNodeShape::Button,
            None => DagNodeShape::Operator,
        },
    }
}

/// 📐️ Which corners of the outline are cut: top left, top right, bottom right, bottom left.
fn cut_corners(shape: DagNodeShape) -> [f64; 4] {
    use self::DagNodeShape::*;
    match shape {
        Operator | Cluster | Call | App | Screen => [0.0; 4],
        Slider | Toggle | Choice | Colour | Date | Text | Button => [1.0, 0.0, 0.0, 1.0],
        Variable => [1.0; 4],
        Preview => [0.0, 1.0, 1.0, 0.0],
        Action => [0.0, 2.0, 2.0, 0.0],
        Export => [0.0, 0.0, 2.0, 0.0],
        Note | Image => [0.0, 1.5, 0.0, 0.0],
        ArtifactRead | ArtifactCreate | ArtifactUpdate => [0.0, 1.5, 0.0, 0.0],
        Loop => [1.5, 0.0, 1.5, 0.0],
    }
}

/// 🔷️ The closed outline of `shape` inside `rect` (`x0`, `y0`, `x1`, `y1`), corners cut by multiples of `cut`.
pub fn dag_shape_outline(shape: DagNodeShape, [x0, y0, x1, y1]: [f64; 4], cut: f64) -> Vec<(f64, f64)> {
    let limit = (x1 - x0).min(y1 - y0) * 0.45;
    let [tl, tr, br, bl] = cut_corners(shape).map(|factor| (factor * cut).min(limit));
    let mut points = vec![(x0, y0 + tl), (x0 + tl, y0), (x1 - tr, y0), (x1, y0 + tr), (x1, y1 - br), (x1 - br, y1), (x0 + bl, y1), (x0, y1 - bl)];
    points.dedup();
    points
}

/// 📏️ The lines inside the outline that belong to the silhouette: folds, side bars, a stack or a title bar.
pub fn dag_shape_lines(shape: DagNodeShape, [x0, y0, x1, y1]: [f64; 4], cut: f64) -> Vec<Vec<(f64, f64)>> {
    use self::DagNodeShape::*;
    let cut = cut.min((x1 - x0).min(y1 - y0) * 0.2);
    let fold = 1.5 * cut;
    match shape {
        Note => vec![vec![(x1 - fold, y0), (x1 - fold, y0 + fold), (x1, y0 + fold)]],
        Image => vec![vec![(x1 - fold, y0), (x1 - fold, y0 + fold), (x1, y0 + fold)], vec![(x0, y1 - cut * 0.5), (x1, y1 - cut * 0.5)]],
        ArtifactRead | ArtifactCreate | ArtifactUpdate => vec![vec![(x1 - fold, y0), (x1 - fold, y0 + fold), (x1, y0 + fold)], vec![(x0, y1 - cut * 0.4), (x1, y1 - cut * 0.4)], vec![(x0, y1 - cut * 0.8), (x1, y1 - cut * 0.8)]],
        Call => vec![vec![(x0 + cut * 0.75, y0), (x0 + cut * 0.75, y1)], vec![(x1 - cut * 0.75, y0), (x1 - cut * 0.75, y1)]],
        Cluster => vec![vec![(x0 + cut, y1 - cut * 0.5), (x1 - cut * 0.5, y1 - cut * 0.5), (x1 - cut * 0.5, y0 + cut)]],
        App => vec![vec![(x0, y0 + cut * 0.5), (x1, y0 + cut * 0.5)]],
        Screen => vec![vec![(x0, y1 - cut * 0.75), (x1, y1 - cut * 0.75)]],
        _ => Vec::new(),
    }
}

/// ✏️ The line drawing of `shape` in the unit square.
pub fn dag_shape_glyph(shape: DagNodeShape) -> &'static [&'static [(f64, f64)]] {
    use self::DagNodeShape::*;
    match shape {
        Operator => &[&[(0.5, 0.05), (0.95, 0.5), (0.5, 0.95), (0.05, 0.5), (0.5, 0.05)], &[(0.35, 0.5), (0.65, 0.5)]],
        Slider => &[&[(0.0, 0.5), (0.45, 0.5)], &[(0.8, 0.5), (1.0, 0.5)], &[(0.45, 0.25), (0.8, 0.25), (0.8, 0.75), (0.45, 0.75), (0.45, 0.25)]],
        Toggle => &[&[(0.25, 0.2), (0.75, 0.2), (1.0, 0.5), (0.75, 0.8), (0.25, 0.8), (0.0, 0.5), (0.25, 0.2)], &[(0.55, 0.38), (0.78, 0.38), (0.78, 0.62), (0.55, 0.62), (0.55, 0.38)]],
        Choice => &[&[(0.1, 0.15), (0.9, 0.15)], &[(0.15, 0.45), (0.5, 0.8), (0.85, 0.45)]],
        Colour => &[&[(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9), (0.1, 0.1)], &[(0.1, 0.9), (0.9, 0.1)], &[(0.1, 0.5), (0.5, 0.1)]],
        Date => &[&[(0.05, 0.15), (0.95, 0.15), (0.95, 0.95), (0.05, 0.95), (0.05, 0.15)], &[(0.05, 0.4), (0.95, 0.4)], &[(0.3, 0.0), (0.3, 0.25)], &[(0.7, 0.0), (0.7, 0.25)], &[(0.55, 0.6), (0.75, 0.6), (0.75, 0.75), (0.55, 0.75), (0.55, 0.6)]],
        Text => &[&[(0.1, 0.1), (0.9, 0.1)], &[(0.5, 0.1), (0.5, 0.9)], &[(0.3, 0.9), (0.7, 0.9)]],
        Button => &[&[(0.0, 0.25), (1.0, 0.25), (1.0, 0.75), (0.0, 0.75), (0.0, 0.25)], &[(0.3, 0.5), (0.7, 0.5)]],
        Note => &[&[(0.05, 0.2), (0.95, 0.2)], &[(0.05, 0.5), (0.95, 0.5)], &[(0.05, 0.8), (0.6, 0.8)]],
        Image => &[&[(0.0, 0.1), (1.0, 0.1), (1.0, 0.9), (0.0, 0.9), (0.0, 0.1)], &[(0.05, 0.85), (0.4, 0.45), (0.6, 0.65), (0.75, 0.55), (0.95, 0.85)], &[(0.65, 0.25), (0.8, 0.25), (0.8, 0.4), (0.65, 0.4), (0.65, 0.25)]],
        Variable => &[&[(0.3, 0.05), (0.05, 0.05), (0.05, 0.95), (0.3, 0.95)], &[(0.7, 0.05), (0.95, 0.05), (0.95, 0.95), (0.7, 0.95)], &[(0.3, 0.3), (0.7, 0.7)], &[(0.7, 0.3), (0.3, 0.7)]],
        Preview => &[&[(0.0, 0.5), (0.25, 0.2), (0.75, 0.2), (1.0, 0.5), (0.75, 0.8), (0.25, 0.8), (0.0, 0.5)], &[(0.4, 0.4), (0.6, 0.4), (0.6, 0.6), (0.4, 0.6), (0.4, 0.4)]],
        Action => &[&[(0.2, 0.05), (0.95, 0.5), (0.2, 0.95), (0.2, 0.05)]],
        Export => &[&[(0.05, 0.55), (0.05, 0.95), (0.95, 0.95), (0.95, 0.55)], &[(0.5, 0.7), (0.5, 0.05)], &[(0.25, 0.3), (0.5, 0.05), (0.75, 0.3)]],
        Cluster => &[&[(0.0, 0.0), (0.45, 0.0), (0.45, 0.4), (0.0, 0.4), (0.0, 0.0)], &[(0.55, 0.3), (1.0, 0.3), (1.0, 0.7), (0.55, 0.7), (0.55, 0.3)], &[(0.0, 0.6), (0.45, 0.6), (0.45, 1.0), (0.0, 1.0), (0.0, 0.6)]],
        Call => &[&[(0.0, 0.15), (1.0, 0.15), (1.0, 0.85), (0.0, 0.85), (0.0, 0.15)], &[(0.22, 0.15), (0.22, 0.85)], &[(0.78, 0.15), (0.78, 0.85)]],
        Loop => &[&[(0.8, 0.25), (0.65, 0.12), (0.3, 0.12), (0.08, 0.35), (0.08, 0.65), (0.3, 0.88), (0.7, 0.88), (0.92, 0.65), (0.92, 0.55)], &[(0.55, 0.3), (0.82, 0.28), (0.85, 0.0)]],
        ArtifactRead => &[&[(0.55, 0.3), (0.55, 0.05), (0.05, 0.05), (0.05, 0.95), (0.55, 0.95), (0.55, 0.7)], &[(0.25, 0.5), (0.95, 0.5)], &[(0.75, 0.3), (0.95, 0.5), (0.75, 0.7)]],
        ArtifactCreate => &[&[(0.15, 0.05), (0.65, 0.05), (0.85, 0.25), (0.85, 0.95), (0.15, 0.95), (0.15, 0.05)], &[(0.5, 0.35), (0.5, 0.75)], &[(0.3, 0.55), (0.7, 0.55)]],
        ArtifactUpdate => &[&[(0.5, 0.05), (0.1, 0.05), (0.1, 0.95), (0.8, 0.95), (0.8, 0.6)], &[(0.35, 0.7), (0.4, 0.5), (0.8, 0.1), (0.95, 0.25), (0.55, 0.65), (0.35, 0.7)]],
        Screen => &[&[(0.0, 0.05), (1.0, 0.05), (1.0, 0.7), (0.0, 0.7), (0.0, 0.05)], &[(0.5, 0.7), (0.5, 0.95)], &[(0.25, 0.95), (0.75, 0.95)]],
        App => &[&[(0.0, 0.1), (1.0, 0.1), (1.0, 0.9), (0.0, 0.9), (0.0, 0.1)], &[(0.0, 0.35), (1.0, 0.35)], &[(0.15, 0.22), (0.25, 0.22)]],
    }
}
