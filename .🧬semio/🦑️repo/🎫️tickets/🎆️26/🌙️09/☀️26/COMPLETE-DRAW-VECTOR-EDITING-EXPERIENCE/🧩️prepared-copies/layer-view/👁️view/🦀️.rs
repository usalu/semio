//! 👁️ One borrowed, read-only view of a layer and the resumable paint-order cursor over the layer tree, for culling, picking, lists and export. Readers name no layer storage through them, so the rows underneath can change.

use crate::{DrawingAttributes, DrawingImageBody, DrawingLayerNode, DrawingShapeBody, DrawingTextBody, DrawingTraceBody, DrawingTransform, PathSegment, Shared, SharedList};
use semio_framework_value::paged::PagedUtf8;
use semio_framework_value_persistent::list::PagedList;

/// 🔤️ The text type of the ids, names and keywords a view lends.
pub type DrawingViewText = PagedUtf8<{ usize::MAX }>;

/// 🏷️ What a layer is, as its persisted `kind` tag says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingLayerKind {
    Shape,
    Path,
    Text,
    Image,
    Group,
    Boolean,
    Trace,
}

impl DrawingLayerKind {
    /// 🔖️ The persisted `kind` tag.
    pub fn tag(self) -> &'static str {
        match self {
            Self::Shape => "shape",
            Self::Path => "path",
            Self::Text => "text",
            Self::Image => "image",
            Self::Group => "group",
            Self::Boolean => "boolean",
            Self::Trace => "trace",
        }
    }
}

/// 〰️ The authored segments of a path layer, read by value from any position.
#[derive(Clone, Copy, Debug)]
pub struct DrawingSegments<'a>(&'a PagedList<PathSegment, { usize::MAX }>);

impl<'a> DrawingSegments<'a> {
    pub fn len(self) -> usize {
        self.0.len()
    }

    pub fn is_empty(self) -> bool {
        self.0.is_empty()
    }

    /// ⏩️ The segments from position `at` on, so that a long path is read in several turns.
    pub fn iter_from(self, at: usize) -> impl Iterator<Item = PathSegment> + 'a {
        let segments = self.0;
        (at..segments.len()).filter_map(move |index| segments.get(index).cloned())
    }
}

/// 🧩️ What one kind of layer holds beside the fields every layer has. A body's `base` is read through the view, never from here.
#[derive(Clone, Copy, Debug)]
pub enum DrawingLayerContent<'a> {
    Shape(&'a DrawingShapeBody),
    Path(DrawingSegments<'a>),
    Text(&'a DrawingTextBody),
    Image(&'a DrawingImageBody),
    Group { isolation: bool },
    Boolean { operation: &'a DrawingViewText, operands: &'a PagedList<DrawingViewText, { usize::MAX }> },
    Trace(&'a DrawingTraceBody),
}

impl<'a> DrawingLayerContent<'a> {
    /// 🔎️ The content of a layer that is in no tree, such as a draft.
    pub fn of(layer: &'a DrawingLayerNode) -> Self {
        match layer {
            DrawingLayerNode::Shape(body) => Self::Shape(body),
            DrawingLayerNode::Path(body) => Self::Path(DrawingSegments(&body.segments)),
            DrawingLayerNode::Text(body) => Self::Text(body),
            DrawingLayerNode::Image(body) => Self::Image(body),
            DrawingLayerNode::Group(body) => Self::Group { isolation: body.isolation },
            DrawingLayerNode::Boolean(body) => Self::Boolean { operation: &body.operation, operands: &body.children },
            DrawingLayerNode::Trace(body) => Self::Trace(body),
        }
    }

    pub fn kind(self) -> DrawingLayerKind {
        match self {
            Self::Shape(_) => DrawingLayerKind::Shape,
            Self::Path(_) => DrawingLayerKind::Path,
            Self::Text(_) => DrawingLayerKind::Text,
            Self::Image(_) => DrawingLayerKind::Image,
            Self::Group { .. } => DrawingLayerKind::Group,
            Self::Boolean { .. } => DrawingLayerKind::Boolean,
            Self::Trace(_) => DrawingLayerKind::Trace,
        }
    }
}

/// 🔖️ The content of one layer and everything below it, as a cache key: equal revisions mean equal content, because a held row is copied before it is edited.
/// Ancestors are not part of it, and neither is the content of an asset the layer names. Holding one keeps that content alive.
#[derive(Clone, Debug)]
pub struct DrawingLayerRevision(Shared<DrawingLayerNode>);

impl PartialEq for DrawingLayerRevision {
    fn eq(&self, other: &Self) -> bool {
        self.0.same(&other.0)
    }
}

impl Eq for DrawingLayerRevision {}

/// 👁️ One layer of a tree, borrowed: making, copying and reading it allocates and copies nothing.
#[derive(Clone, Copy, Debug)]
pub struct DrawingLayerView<'a>(&'a Shared<DrawingLayerNode>);

impl<'a> DrawingLayerView<'a> {
    /// 🌱️ The view of one layer of a list, `None` past its end.
    pub fn at(layers: &'a SharedList<DrawingLayerNode>, index: usize) -> Option<Self> {
        layers.row(index).map(Self)
    }

    /// 🔖️ Takes one handle of the row, no copy of the layer.
    pub fn revision(self) -> DrawingLayerRevision {
        DrawingLayerRevision(self.0.clone())
    }

    pub fn id(self) -> &'a DrawingViewText {
        &crate::layer_base(self.0).id
    }

    pub fn name(self) -> &'a DrawingViewText {
        &crate::layer_base(self.0).name
    }

    pub fn visible(self) -> bool {
        crate::layer_base(self.0).visible
    }

    pub fn locked(self) -> bool {
        crate::layer_base(self.0).locked
    }

    pub fn opacity(self) -> f64 {
        crate::layer_base(self.0).opacity
    }

    pub fn blend_mode(self) -> &'a DrawingViewText {
        &crate::layer_base(self.0).blend_mode
    }

    pub fn transform(self) -> &'a DrawingTransform {
        &crate::layer_base(self.0).transform
    }

    pub fn attributes(self) -> &'a DrawingAttributes {
        &crate::layer_base(self.0).attributes
    }

    pub fn content(self) -> DrawingLayerContent<'a> {
        DrawingLayerContent::of(self.0)
    }

    pub fn kind(self) -> DrawingLayerKind {
        self.content().kind()
    }

    /// 🌿️ The layers nested directly in a group; 0 for every other kind.
    pub fn child_count(self) -> usize {
        self.children().map_or(0, SharedList::len)
    }

    pub fn child(self, index: usize) -> Option<Self> {
        self.children().and_then(|children| Self::at(children, index))
    }

    fn children(self) -> Option<&'a SharedList<DrawingLayerNode>> {
        let layer: &'a DrawingLayerNode = self.0;
        match layer {
            DrawingLayerNode::Group(group) => Some(&group.children),
            _ => None,
        }
    }
}

/// 👣️ One layer the cursor reached: how many groups surround it and its position among its siblings.
#[derive(Clone, Copy, Debug)]
pub struct DrawingLayerStep<'a> {
    pub depth: usize,
    pub index: usize,
    pub view: DrawingLayerView<'a>,
}

/// 🚶️ A position in paint order: every layer once, a group before its children. It borrows nothing, so a job keeps it between turns
/// and takes as many steps a turn as its grant allows. It belongs to one snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawingLayerCursor {
    next: Vec<usize>,
}

impl DrawingLayerCursor {
    pub fn new() -> Self {
        Self { next: vec![0] }
    }

    /// 👣️ The next layer of `layers`, `None` after the last one.
    pub fn step<'a>(&mut self, layers: &'a SharedList<DrawingLayerNode>) -> Option<DrawingLayerStep<'a>> {
        loop {
            let (&index, parents) = self.next.split_last()?;
            let mut siblings = layers;
            for &parent in parents {
                siblings = DrawingLayerView::at(siblings, parent)?.children()?;
            }
            let depth = parents.len();
            if let Some(view) = DrawingLayerView::at(siblings, index) {
                if view.child_count() > 0 {
                    self.next.push(0);
                } else {
                    self.next[depth] += 1;
                }
                return Some(DrawingLayerStep { depth, index, view });
            }
            self.next.pop();
            if let Some(parent) = self.next.last_mut() {
                *parent += 1;
            }
        }
    }
}

impl Default for DrawingLayerCursor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
