//! 🌳️ Draft Draw Layers visible-row cursor over a caller-owned immutable snapshot.

use semio_framework_value::paged::PagedUtf8;
use semio_framework_value_persistent::list::PagedList;
use semio_s_artifact_draw_drawing_model::{layer_id, DrawingLayerNode};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

#[path = "visible-range-path-matcher.DRAFT.rs"]
pub mod path_match;

type LayerId = PagedUtf8<{usize::MAX}>;
impl path_match::ChunkText for LayerId {
    fn chunk(&self, index: usize) -> Option<&str> { semio_framework_value::paged::Utf8Text::text_chunk(self, index) }
}
type Layers = PagedList<DrawingLayerNode, {usize::MAX}>;

/// 🔑️ The fixed root section and ancestor groups, then the authored layer identity.
pub struct DrawRow<'a, 'b> {
    pub section: &'static str,
    pub ancestors: &'b [&'a LayerId],
    pub id: &'a LayerId,
    pub parent: Option<usize>,
    pub ordinal: usize,
    pub sequence: usize,
    pub open: bool,
}

/// 🚦️ One bounded cursor transition; only Row carries a selectable Layers target.
pub enum DrawRowStep<'a, 'b> { Row(DrawRow<'a, 'b>), Pending, Complete, DepthLimit, SequenceOverflow, Allocation }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrawCursorError { DepthLimit, Allocation }

struct Frame<'a> { layers: &'a Layers, next: usize, parent: Option<usize> }
struct Pending<'a> { layers: &'a Layers, id: &'a LayerId, parent: usize }

/// 📖️ borrows the exact immutable snapshot; a caller must retain and revalidate its source lease.
pub struct DrawVisibleRows<'a> {
    frames: Vec<Frame<'a>>,
    ancestors: Vec<&'a LayerId>,
    pending: Option<Pending<'a>>,
    next_sequence: usize,
    max_depth: usize,
}

impl<'a> DrawVisibleRows<'a> {
    /// 🎟️ Creates a cursor with the root section’s authored default-open state.
    pub fn new(snapshot: &'a DrawingSnapshot, root_open: bool, max_depth: usize) -> Result<Self, DrawCursorError> {
        let mut frames = Vec::new();
        if root_open {
            if max_depth == 0 { return Err(DrawCursorError::DepthLimit); }
            frames.try_reserve(1).map_err(|_| DrawCursorError::Allocation)?;
            frames.push(Frame { layers: &snapshot.layers, next: 0, parent: None });
        }
        Ok(Self { frames, ancestors: Vec::new(), pending: None, next_sequence: 0, max_depth })
    }

    /// ⏭️ Visits at most one row, group entry or frame retirement per call.
    pub fn step<'b>(&'b mut self, open: impl FnOnce(&[&LayerId], &LayerId, bool) -> bool) -> DrawRowStep<'a, 'b> {
        if let Some(pending) = self.pending.take() {
            if self.frames.len() >= self.max_depth { self.pending = Some(pending); return DrawRowStep::DepthLimit; }
            if self.frames.try_reserve(1).is_err() || self.ancestors.try_reserve(1).is_err() { self.pending = Some(pending); return DrawRowStep::Allocation; }
            self.ancestors.push(pending.id);
            self.frames.push(Frame { layers: pending.layers, next: 0, parent: Some(pending.parent) });
            return DrawRowStep::Pending;
        }
        let Some(frame) = self.frames.last_mut() else { return DrawRowStep::Complete };
        if frame.next == frame.layers.len() {
            let child = frame.parent.is_some();
            self.frames.pop();
            if child { self.ancestors.pop(); }
            return DrawRowStep::Pending;
        }
        let ordinal = frame.next;
        let layers: &'a Layers = frame.layers;
        let layer: &'a DrawingLayerNode = &layers[ordinal];
        let id = layer_id(layer);
        let sequence = self.next_sequence;
        let Some(next) = sequence.checked_add(1) else { return DrawRowStep::SequenceOverflow };
        let is_open = match layer {
            DrawingLayerNode::Group(_) => open(&self.ancestors, id, true),
            DrawingLayerNode::Boolean(_) => false,
            _ => false,
        };
        frame.next += 1;
        self.next_sequence = next;
        if let DrawingLayerNode::Group(group) = layer {
            if is_open { self.pending = Some(Pending { layers: &group.children, id, parent: sequence }); }
        }
        DrawRowStep::Row(DrawRow { section: "drawing-play-layers", ancestors: &self.ancestors, id, parent: frame.parent, ordinal, sequence, open: is_open })
    }
}
