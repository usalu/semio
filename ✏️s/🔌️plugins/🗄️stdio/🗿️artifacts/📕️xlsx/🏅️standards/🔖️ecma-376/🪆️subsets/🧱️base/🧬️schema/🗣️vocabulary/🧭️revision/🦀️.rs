//! 🧮 Canonical XLSX target revision framing over immutable XML.

use semio_s_artifact_stdio_xml::schema::diff::{XmlPatchNode, XmlPatchView};
pub use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

#[path = "🌿️stable-traversal/🦀️.rs"]
mod stable;
#[path = "🧭️stable-address/🦀️.rs"]
mod address;
#[path = "📚️frame-pages/🦀️.rs"]
mod pages;
#[path = "🧷️original-poll/🦀️.rs"]
mod pinned;

#[path = "removal.rs"]
mod removal;
#[path = "insertion.rs"]
mod insertion;
#[path = "replacement.rs"]
mod replacement;

pub use removal::{WorksheetChildRemoval, WorksheetRemovalView};
pub use insertion::{WorksheetChildInsertion, WorksheetInsertionView};
pub use replacement::WorksheetCellReplacementView;
pub use pinned::{RevisionPollTurn, WorksheetReplacementSources, poll_original_replaced_insertion_revision_seeded_guarded, poll_original_insertion_revision_seeded_guarded, poll_original_removal_revision_seeded_guarded, poll_original_revision_seeded_guarded};

impl<'a> XmlRevisionView for XmlPatchView<'a> {
    type Node = XmlPatchNode<'a>;

    fn root(&self) -> Self::Node { XmlPatchView::root(self) }

    fn header(&self, node: Self::Node) -> (&XmlNode, Option<usize>) { XmlPatchView::header(self, node) }

    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node> { XmlPatchView::child(self, node, index) }
}

/// 🧮️ Incremental byte stream for the canonical revision hash; ownership and scheduling remain with the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RevisionHashStream { hash: u64 }

impl Default for RevisionHashStream {
    fn default() -> Self { Self { hash: 0xcbf29ce484222325 } }
}

impl RevisionHashStream {
    /// ⏭️ Consumes at most `maximum_bytes` from a caller-owned slice and returns the amount consumed.
    pub fn advance(&mut self, bytes: &[u8], maximum_bytes: usize) -> usize {
        let count = bytes.len().min(maximum_bytes);
        for byte in &bytes[..count] {
            self.hash ^= u64::from(*byte);
            self.hash = self.hash.wrapping_mul(0x100000001b3);
        }
        count
    }

    /// 🧭 Appends the addressed subtree from the original borrowed handles.
    pub fn append_address_in<V: XmlRevisionView>(&mut self, view: &V, path: &[usize]) -> Result<(), &'static str> {
        let mut node = view.root();
        for &index in path {
            let (_, children) = view.header(node);
            let count = children.ok_or("revision address descends through a non-element")?;
            if index >= count { return Err("revision address child is missing"); }
            RevisionNodeHeaderCursor::default().advance_view(self, view, node, children, usize::MAX)?;
            self.advance(&(index as u64).to_le_bytes(), usize::MAX);
            let mut selected = None;
            for sibling in 0..count {
                let child = view.child(node, sibling).ok_or("revision address siblings changed")?;
                let (_, children) = view.header(child);
                RevisionNodeHeaderCursor::default().advance_view(self, view, child, children, usize::MAX)?;
                if sibling == index { selected = Some(child); }
            }
            node = selected.ok_or("revision address child is missing")?;
        }

        let mut inline = [None; 16];
        let mut depth = 0;
        let mut overflow = Vec::new();
        let mut next = Some(node);
        loop {
            if let Some(node) = next.take() {
                let (_, children) = view.header(node);
                RevisionNodeHeaderCursor::default().advance_view(self, view, node, children, usize::MAX)?;
                if let Some(count @ 1..) = children {
                    let frame = (node, 0, count);
                    if depth < inline.len() {
                        inline[depth] = Some(frame);
                        depth += 1;
                    } else {
                        overflow.try_reserve(1).map_err(|_| "revision traversal storage unavailable")?;
                        overflow.push(frame);
                    }
                }
            }

            let frame = if let Some(frame) = overflow.last_mut() {
                frame
            } else if depth > 0 {
                inline[depth - 1].as_mut().ok_or("revision frame missing")?
            } else { return Ok(()); };
            if frame.1 < frame.2 {
                next = Some(view.child(frame.0, frame.1).ok_or("revision child missing")?);
                frame.1 += 1;
            } else if overflow.pop().is_none() {
                depth -= 1;
                inline[depth] = None;
            }
        }
    }

    /// 🔢 Returns the canonical stream value for incremental hexadecimal output.
    pub fn hash_value(&self) -> u64 { self.hash }

    /// 🔍 Compares the canonical hexadecimal token without allocating an owned string.
    pub fn matches_revision(&self, revision: &str) -> bool {
        const DIGITS: &[u8; 16] = b"0123456789abcdef";
        let bytes = revision.as_bytes();
        bytes.len() == 16 && bytes.chunks_exact(2).zip(self.hash.to_be_bytes()).all(|(pair, byte)| {
            pair == [DIGITS[usize::from(byte >> 4)], DIGITS[usize::from(byte & 0x0f)]]
        })
    }

    /// 🔐️ Returns the canonical sixteen-digit hexadecimal token for the completed stream.
    pub fn revision(&self) -> String { format!("{:016x}", self.hash) }
}

/// 🌿️ Immutable XML node headers and child coordinates used by the revision cursors. Each access must be constant work.
pub trait XmlRevisionView {
    type Node: Copy;

    fn root(&self) -> Self::Node;
    fn header(&self, node: Self::Node) -> (&XmlNode, Option<usize>);
    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node>;

    /// 📏 Reports the projected attribute count without materializing a node.
    fn attribute_count(&self, node: Self::Node) -> Option<usize> { match self.header(node).0 { XmlNode::Element { attrs, .. } => Some(attrs.len()), _ => None } }

    /// 🏷 Borrows a projected attribute at its materialized order.
    fn attribute(&self, node: Self::Node, index: usize) -> Option<(&str, &str)> { match self.header(node).0 { XmlNode::Element { attrs, .. } => attrs.get(index).map(|a| (a.name.as_str(), a.value.as_str())), _ => None } }
}

/// 🌳 Borrows the original materialized XML root for revision traversal.
pub struct MaterializedRevisionView<'a>(&'a XmlNode);

impl<'a> MaterializedRevisionView<'a> {
    /// 📌 Retains a read-only reference to the original XML node.
    pub fn new(node: &'a XmlNode) -> Self { Self(node) }
}

impl<'a> XmlRevisionView for MaterializedRevisionView<'a> {
    type Node = &'a XmlNode;

    fn root(&self) -> Self::Node { self.0 }

    fn header(&self, node: Self::Node) -> (&XmlNode, Option<usize>) {
        (node, match node { XmlNode::Element { children, .. } => Some(children.len()), _ => None })
    }

    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node> {
        match node { XmlNode::Element { children, .. } => children.get(index), _ => None }
    }
}

/// 🔤️ A resumable length-prefixed UTF-8 field in the canonical revision stream; the caller must keep the source snapshot unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RevisionFieldCursor { length: usize, offset: usize }

impl RevisionFieldCursor {
    /// 📏️ Binds the cursor to a field's byte length without copying it.
    pub fn new(length: usize) -> Self { Self { length, offset: 0 } }

    /// ⏭️ Hashes at most `maximum_bytes` of the length prefix and field contents.
    pub fn advance(&mut self, stream: &mut RevisionHashStream, value: &str, maximum_bytes: usize) -> Result<usize, &'static str> {
        if value.len() != self.length { return Err("revision field length changed"); }
        let start = self.offset;
        let mut budget = maximum_bytes;
        if self.offset < 8 {
            let prefix = (self.length as u64).to_le_bytes();
            let count = stream.advance(&prefix[self.offset..], budget);
            self.offset += count;
            budget -= count;
        }
        if self.offset >= 8 && budget > 0 {
            self.offset += stream.advance(&value.as_bytes()[self.offset - 8..], budget);
        }
        Ok(self.offset - start)
    }

    /// ✅️ Reports whether both prefix and field bytes have been consumed.
    pub fn is_complete(&self) -> bool { self.offset.saturating_sub(8) == self.length && self.offset >= 8 }
}

/// 🌳️ Resumable shallow-node framing, using a caller-owned immutable XML node.
#[derive(Clone, Copy, Debug, Default)]
pub struct RevisionNodeHeaderCursor { phase: u8, attribute: usize, offset: usize, field: Option<RevisionFieldCursor> }

impl RevisionNodeHeaderCursor {
    /// ⏭️ Hashes no more than `maximum_bytes` of one node header.
    pub fn advance(&mut self, stream: &mut RevisionHashStream, node: &XmlNode, maximum_bytes: usize) -> Result<usize, &'static str> {
        let view = MaterializedRevisionView(node);
        let (_, children) = view.header(view.root());
        self.advance_view(stream, &view, view.root(), children, maximum_bytes)
    }

    fn advance_view<V: XmlRevisionView>(&mut self, stream: &mut RevisionHashStream, view: &V, handle: V::Node, children: Option<usize>, maximum_bytes: usize) -> Result<usize, &'static str> {
        let node = view.header(handle).0;
        let mut used = 0;
        while used < maximum_bytes && !self.is_complete() {
            let budget = maximum_bytes - used;
            let fixed = |cursor: &mut Self, stream: &mut RevisionHashStream, bytes: &[u8], next: u8| {
                let count = stream.advance(&bytes[cursor.offset..], budget);
                cursor.offset += count;
                if cursor.offset == bytes.len() { cursor.offset = 0; cursor.phase = next; }
                count
            };
            let field = |cursor: &mut Self, stream: &mut RevisionHashStream, value: &str, next: u8| -> Result<usize, &'static str> {
                let state = cursor.field.get_or_insert_with(|| RevisionFieldCursor::new(value.len()));
                let count = state.advance(stream, value, budget)?;
                if state.is_complete() { cursor.field = None; cursor.phase = next; }
                Ok(count)
            };
            used += match (self.phase, node) {
                (0, XmlNode::Element { .. }) => fixed(self, stream, &[0], 1),
                (0, XmlNode::Text { .. } | XmlNode::CData { .. } | XmlNode::Comment { .. }) => { self.phase = 10; 0 },
                (0, XmlNode::ProcessingInstruction { .. }) => { self.phase = 11; 0 },
                (1, XmlNode::Element { name, .. }) => field(self, stream, name, 2)?,
                (2, XmlNode::Element { .. }) => fixed(self, stream, &(view.attribute_count(handle).ok_or("revision attributes missing")? as u64).to_le_bytes(), 3),
                (3, XmlNode::Element { .. }) if self.attribute == view.attribute_count(handle).ok_or("revision attributes missing")? => { self.phase = 5; 0 },
                (3, XmlNode::Element { .. }) => { let (name, _) = view.attribute(handle, self.attribute).ok_or("revision node attributes changed")?; field(self, stream, name, 4)? },
                (4, XmlNode::Element { .. }) => {
                    let (_, value) = view.attribute(handle, self.attribute).ok_or("revision node attributes changed")?;
                    let count = field(self, stream, value, 3)?;
                    if self.phase == 3 { self.attribute += 1; }
                    count
                },
                (5, XmlNode::Element { .. }) => fixed(self, stream, &(children.ok_or("revision element child count is missing")? as u64).to_le_bytes(), 255),
                (10, XmlNode::Text { text } | XmlNode::CData { text } | XmlNode::Comment { text }) => field(self, stream, text, 255)?,
                (11, XmlNode::ProcessingInstruction { target, .. }) => field(self, stream, target, 12)?,
                (12, XmlNode::ProcessingInstruction { data, .. }) => field(self, stream, data, 255)?,
                _ => return Err("revision node changed"),
            };
        }
        Ok(used)
    }

    /// ✅️ Reports whether the complete shallow node has been consumed.
    pub fn is_complete(&self) -> bool { self.phase == 255 }
}

/// 🌿️ Caller-owned position and header state for one level of revision traversal.
#[derive(Clone, Copy, Debug, Default)]
pub struct RevisionTreeFrame { child_index: usize, next_child: usize, header: RevisionNodeHeaderCursor }

/// 🚦️ Outcome of one grant-limited revision traversal turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RevisionTreeStatus { Complete, Progress, NeedBudget(usize), NeedFrames(usize) }

/// 🌳️ Resumable XML revision traversal; the caller owns frames and keeps the source unchanged.
#[derive(Clone, Copy, Debug)]
pub struct RevisionTreeCursor { depth: usize, recursive: bool, started: bool, complete: bool }

impl RevisionTreeCursor {
    /// 🌱️ Starts at the supplied root, including descendants only when requested.
    pub fn new(recursive: bool) -> Self { Self { depth: 0, recursive, started: false, complete: false } }

    /// ⏭️ Charges a unit for each path node visited and each hashed byte; frames are supplied by the caller.
    pub fn advance(&mut self, stream: &mut RevisionHashStream, root: &XmlNode, frames: &mut [RevisionTreeFrame], maximum_work: usize) -> Result<(usize, RevisionTreeStatus), &'static str> {
        self.advance_in(stream, &MaterializedRevisionView(root), root, frames, maximum_work)
    }

    fn advance_in<V: XmlRevisionView>(&mut self, stream: &mut RevisionHashStream, view: &V, root: V::Node, frames: &mut [RevisionTreeFrame], maximum_work: usize) -> Result<(usize, RevisionTreeStatus), &'static str> {
        if self.complete { return Ok((0, RevisionTreeStatus::Complete)); }
        if frames.is_empty() { return Ok((0, RevisionTreeStatus::NeedFrames(1))); }
        if self.started && frames.len() <= self.depth { return Ok((0, RevisionTreeStatus::NeedFrames(self.depth + 1))); }
        if !self.started { frames[0] = RevisionTreeFrame::default(); self.started = true; }
        let mut used = 0;
        loop {
            let required = self.depth.checked_add(2).ok_or("revision traversal depth overflow")?;
            if maximum_work - used < required { return Ok((used, if used == 0 { RevisionTreeStatus::NeedBudget(required) } else { RevisionTreeStatus::Progress })); }
            let mut node = root;
            for frame in &frames[1..=self.depth] {
                node = view.child(node, frame.child_index).ok_or("revision traversal source changed")?;
            }
            used += self.depth + 1;
            let frame_capacity = frames.len();
            let frame = &mut frames[self.depth];
            let (_, children) = view.header(node);
            used += frame.header.advance_view(stream, view, node, children, maximum_work - used)?;
            if !frame.header.is_complete() { return Ok((used, RevisionTreeStatus::Progress)); }
            if let Some(children) = children {
                if self.recursive && frame.next_child < children {
                    if self.depth + 1 == frame_capacity { return Ok((used, RevisionTreeStatus::NeedFrames(self.depth + 2))); }
                    let index = frame.next_child;
                    frame.next_child += 1;
                    self.depth += 1;
                    frames[self.depth] = RevisionTreeFrame { child_index: index, ..Default::default() };
                    continue;
                }
            }
            if self.depth == 0 { self.complete = true; return Ok((used, RevisionTreeStatus::Complete)); }
            self.depth -= 1;
        }
    }
}

/// 🧭️ Resumable canonical root-to-target framing and target subtree traversal.
#[derive(Clone, Copy, Debug)]
pub struct RevisionAddressCursor { depth: usize, sibling: usize, offset: usize, phase: u8, header: RevisionNodeHeaderCursor, tree: RevisionTreeCursor }

impl Default for RevisionAddressCursor {
    fn default() -> Self { Self { depth: 0, sibling: 0, offset: 0, phase: 0, header: RevisionNodeHeaderCursor::default(), tree: RevisionTreeCursor::new(true) } }
}

impl RevisionAddressCursor {
    /// ⏭️ Hashes an unchanged root and path with caller-owned descendant frames and a bounded work grant.
    pub fn advance(&mut self, stream: &mut RevisionHashStream, root: &XmlNode, path: &[usize], frames: &mut [RevisionTreeFrame], maximum_work: usize) -> Result<(usize, RevisionTreeStatus), &'static str> {
        self.advance_in(stream, &MaterializedRevisionView(root), path, frames, maximum_work)
    }

    /// ⏭️ Hashes an unchanged borrowed XML view with the same framing and work accounting as a materialized node.
    pub fn advance_in<V: XmlRevisionView>(&mut self, stream: &mut RevisionHashStream, view: &V, path: &[usize], frames: &mut [RevisionTreeFrame], maximum_work: usize) -> Result<(usize, RevisionTreeStatus), &'static str> {
        let mut used = 0;
        loop {
            if self.phase == 5 { return Ok((used, RevisionTreeStatus::Complete)); }
            if self.phase == 0 && self.depth == path.len() { self.phase = 4; continue; }
            let navigation = self.depth.checked_add(if self.phase == 2 { 2 } else { 1 }).ok_or("revision address depth overflow")?;
            let required = navigation.checked_add(1).ok_or("revision address budget overflow")?;
            if maximum_work - used < required { return Ok((used, if used == 0 { RevisionTreeStatus::NeedBudget(required) } else { RevisionTreeStatus::Progress })); }
            let mut node = view.root();
            for &index in path.get(..self.depth).ok_or("revision address path changed")? {
                node = view.child(node, index).ok_or("revision address child is missing")?;
            }
            used += navigation;
            match self.phase {
                0 => {
                    let (_, children) = view.header(node);
                    let children = children.ok_or("revision address descends through a non-element")?;
                    if path[self.depth] >= children { return Err("revision address child is missing"); }
                    used += self.header.advance_view(stream, view, node, Some(children), maximum_work - used)?;
                    if self.header.is_complete() { self.header = RevisionNodeHeaderCursor::default(); self.phase = 1; }
                }
                1 => {
                    let index = (path[self.depth] as u64).to_le_bytes();
                    let count = stream.advance(&index[self.offset..], maximum_work - used);
                    used += count; self.offset += count;
                    if self.offset == index.len() { self.offset = 0; self.phase = 2; }
                }
                2 => {
                    let (_, children) = view.header(node);
                    let children = children.ok_or("revision address descends through a non-element")?;
                    if self.sibling == children { self.phase = 3; continue; }
                    let child = view.child(node, self.sibling).ok_or("revision address siblings changed")?;
                    let (_, children) = view.header(child);
                    used += self.header.advance_view(stream, view, child, children, maximum_work - used)?;
                    if self.header.is_complete() { self.header = RevisionNodeHeaderCursor::default(); self.sibling += 1; }
                }
                3 => { self.depth += 1; self.sibling = 0; self.phase = 0; }
                4 => {
                    let (work, status) = self.tree.advance_in(stream, view, node, frames, maximum_work - used)?;

                    used += work;
                    return Ok((used, match status {
                        RevisionTreeStatus::Complete => { self.phase = 5; RevisionTreeStatus::Complete },
                        RevisionTreeStatus::NeedBudget(needed) => if used == navigation { RevisionTreeStatus::NeedBudget(navigation.saturating_add(needed)) } else { RevisionTreeStatus::Progress },
                        other => other,
                    }));
                }
                _ => return Err("invalid revision address cursor"),
            }
        }
    }
}
