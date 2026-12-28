//! 🚧️ How far a drawing may be grown while larger ones cannot be shown: nothing a person or agent creates on this copy takes it
//! past a limit, and a drawing already past one (two writers at once, an older file) opens, stays editable and shrinkable.
//! Replay, remote edits and document loads are never judged.

use crate::snapshot::DrawingSnapshot;
use crate::DrawingLayerNode;

/// 🔢️ The most layers, nested ones included, a drawing is grown to: what one prepared scene holds.
pub const SHOWN_LAYERS: usize = 1_024;
/// 🖼️ The most assets a drawing is grown to: what one prepared scene holds.
pub const SHOWN_ASSETS: usize = 1_024;
/// 〰️ The most authored path segments a drawing is grown to: what one prepared scene holds.
pub const SHOWN_SEGMENTS: usize = 65_536;
/// 🧮️ The most top-level layers and assets together a drawing is grown to: what one edit is prepared over.
pub const EDITABLE_ITEMS: usize = 4_096;

/// 📏️ What the limits count of a drawing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawingSize {
    pub layers: usize,
    pub roots: usize,
    pub assets: usize,
    pub segments: usize,
}

/// 🚨️ The limit a change would pass, with the count it would reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingExcess {
    pub code: &'static str,
    pub count: usize,
    pub limit: usize,
}

impl DrawingExcess {
    fn said(self, code: &'static str) -> semio_plugin::Fault {
        semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), code)
            .with_param("count", self.count.to_string())
            .with_param("limit", self.limit.to_string())
    }

    /// 📣️ The refusal of a change that would grow the drawing.
    pub fn fault(self) -> semio_plugin::Fault {
        self.said(self.code)
    }

    /// 📤️ The refusal of an export that needs the whole drawing prepared.
    pub fn export_fault(self) -> semio_plugin::Fault {
        self.said(match self.code {
            "drawing.asset.too-many" => "drawing.export.too-many-assets",
            "drawing.path.too-many-segments" => "drawing.export.too-many-segments",
            _ => "drawing.export.too-many-layers",
        })
    }
}

impl DrawingSize {
    /// 📏️ The size of `document`.
    pub fn of(document: &DrawingSnapshot) -> Self {
        let mut size = Self { assets: document.assets.len(), ..Self::default() };
        for layer in document.layers.iter() {
            size.enter(layer, true);
        }
        size
    }

    /// ➕️ Counts `node` and everything nested in it, as a top-level layer when `root`.
    pub fn enter(&mut self, node: &DrawingLayerNode, root: bool) {
        self.roots += usize::from(root);
        let mut pending = vec![node];
        while let Some(node) = pending.pop() {
            self.layers += 1;
            match node {
                DrawingLayerNode::Group(group) => pending.extend(group.children.iter()),
                DrawingLayerNode::Path(path) => self.segments += path.segments.len(),
                _ => {}
            }
        }
    }

    /// 🚨️ The first limit that going from `self` to `after` passes: a count may reach its limit or stay where it already is.
    pub fn excess(self, after: Self) -> Option<DrawingExcess> {
        [
            ("drawing.layer.too-many", self.layers, after.layers, SHOWN_LAYERS),
            ("drawing.asset.too-many", self.assets, after.assets, SHOWN_ASSETS),
            ("drawing.path.too-many-segments", self.segments, after.segments, SHOWN_SEGMENTS),
            ("drawing.layer.too-many-items", self.roots + self.assets, after.roots + after.assets, EDITABLE_ITEMS),
        ]
        .into_iter()
        .find(|(_, held, count, limit)| count > held.max(limit))
        .map(|(code, _, count, limit)| DrawingExcess { code, count, limit })
    }

    /// 🔭️ The first limit this size is already past, so that a drawing of it cannot be prepared whole.
    pub fn beyond(self) -> Option<DrawingExcess> {
        Self::default().excess(self).filter(|excess| excess.code != "drawing.layer.too-many-items")
    }

    /// 🛂️ Admits a new change from `self` to `after`, or answers the refusal to show.
    pub fn admit(self, after: Self) -> Result<(), semio_plugin::Fault> {
        match self.excess(after) {
            None => Ok(()),
            Some(excess) => Err(excess.fault()),
        }
    }
}
