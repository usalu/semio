//! 🧭️ Retained canonical address framing over an immutable indexed XML owner.
use super::{XmlRevisionView, RevisionHashStream, RevisionNodeHeaderCursor, stable::{RevisionFrameStorage, StableRevisionStatus, StableRevisionTreeCursor, StableRevisionView}};
use std::sync::Arc;

#[derive(Clone, Copy)]
enum AddressPhase { Ancestor, ChildIndex, Siblings, Descend, Subtree, Complete, Closing }

struct Subtree<'a, V: StableRevisionView> { source: &'a V, root: V::Node }

impl<V: StableRevisionView> XmlRevisionView for Subtree<'_, V> {
    type Node = V::Node;
    fn root(&self) -> Self::Node { self.root }
    fn header(&self, node: Self::Node) -> (&super::XmlNode, Option<usize>) { self.source.header(node) }
    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node> { self.source.child(node, index) }
    fn attribute_count(&self, node: Self::Node) -> Option<usize> { self.source.attribute_count(node) }
    fn attribute(&self, node: Self::Node, index: usize) -> Option<(&str, &str)> { self.source.attribute(node, index) }
}
impl<V: StableRevisionView> StableRevisionView for Subtree<'_, V> {}
impl<V: StableRevisionView> XmlRevisionView for Arc<V> {
    type Node = V::Node;
    fn root(&self) -> Self::Node { self.as_ref().root() }
    fn header(&self, node: Self::Node) -> (&super::XmlNode, Option<usize>) { self.as_ref().header(node) }
    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node> { self.as_ref().child(node, index) }
    fn attribute_count(&self, node: Self::Node) -> Option<usize> { self.as_ref().attribute_count(node) }
    fn attribute(&self, node: Self::Node, index: usize) -> Option<(&str, &str)> { self.as_ref().attribute(node, index) }
}
impl<V: StableRevisionView> StableRevisionView for Arc<V> {}

impl<V: StableRevisionView> XmlRevisionView for &V {
    type Node = V::Node;
    fn root(&self) -> Self::Node { (*self).root() }
    fn header(&self, node: Self::Node) -> (&super::XmlNode, Option<usize>) { (*self).header(node) }
    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node> { (*self).child(node, index) }
    fn attribute_count(&self, node: Self::Node) -> Option<usize> { (*self).attribute_count(node) }
    fn attribute(&self, node: Self::Node, index: usize) -> Option<(&str, &str)> { (*self).attribute(node, index) }
}
impl<V: StableRevisionView> StableRevisionView for &V {}


/// 📦 Carries one original alias to the caller's retirement owner.
pub enum RevisionAddressRetirement<V, P> { Path(P), Source(V) }

/// 🧷 Retains the exact admitted view and path while selecting and hashing the target.
pub struct StableRevisionAddressCursor<V: StableRevisionView, P: AsRef<[usize]> = Arc<[usize]>> {
    source: Option<V>,
    path: Option<P>,
    current: Option<V::Node>,
    sibling_node: Option<V::Node>,
    depth: usize,
    sibling: usize,
    index_offset: usize,
    phase: AddressPhase,
    header: RevisionNodeHeaderCursor,
    tree: StableRevisionTreeCursor,
}

impl<V: StableRevisionView, P: AsRef<[usize]>> StableRevisionAddressCursor<V, P> {
    /// 🌱 Takes already funded immutable aliases to the view and path.
    pub fn new(source: V, path: P) -> Self {
        Self {
            source: Some(source), path: Some(path), current: None, sibling_node: None, depth: 0, sibling: 0, index_offset: 0,
            phase: AddressPhase::Ancestor, header: RevisionNodeHeaderCursor::default(),
            tree: StableRevisionTreeCursor::new(true),
        }
    }

    /// 📏 Quotes the address and subtree close flags.
    pub fn begin_close_copy_bytes(&self) -> usize {
        std::mem::size_of::<AddressPhase>() + std::mem::size_of::<bool>()
    }

    /// 🛑 Seals the address and its subtree before any original owner is moved.
    pub fn begin_close(&mut self) {
        self.phase = AddressPhase::Closing;
        self.tree.begin_close();
    }

    /// 📐 Quotes the retained address and frame state for one traversal step.
    pub fn next_step_copy_bytes(&self, frames: &(impl RevisionFrameStorage<V::Node> + ?Sized)) -> Result<usize, &'static str> {
        use std::mem::size_of;
        use AddressPhase as A;
        let phase = size_of::<AddressPhase>();
        if matches!(self.phase, A::Complete | A::Closing) { return Err("revision address has no next traversal step"); }
        let Some(node) = self.current else { return Ok(size_of::<Option<V::Node>>()); };
        let node_slot = size_of::<Option<V::Node>>();
        let header = size_of::<RevisionNodeHeaderCursor>() + size_of::<RevisionHashStream>();
        let index = size_of::<usize>();
        Ok(match self.phase {
            A::Ancestor => {
                let path = self.path.as_ref().map(AsRef::as_ref).ok_or("revision address path missing")?;
                if self.depth == path.len() { phase } else { header + phase }
            }
            A::ChildIndex => index + size_of::<RevisionHashStream>() + phase,
            A::Siblings if self.sibling_node.is_some() => header + node_slot + index,
            A::Siblings => phase + node_slot,
            A::Descend => node_slot + 2 * index + phase,
            A::Subtree => {
                let source = self.source.as_ref().ok_or("revision address source missing")?;
                let bytes = self.tree.next_frame_copy_bytes(&Subtree { source, root: node }, frames)?;
                if bytes == 0 { 0 } else { bytes + phase }
            }
            A::Complete | A::Closing => unreachable!("checked above"),
        })
    }

    /// 📏 Quotes the next frame or source alias transfer.
    pub fn next_close_bytes(&self, frames: &(impl RevisionFrameStorage<V::Node> + ?Sized)) -> Result<Option<usize>, &'static str> {
        use std::mem::size_of;
        if !matches!(self.phase, AddressPhase::Closing) { return Err("revision address close was not started"); }
        if let Some(bytes) = self.tree.next_frame_close_bytes(frames) { return Ok(Some(bytes)); }
        let output = size_of::<Option<RevisionAddressRetirement<V, P>>>();
        if self.path.is_some() { return Ok(Some(output + size_of::<Option<P>>())); }
        if self.source.is_some() {
            return Ok(Some(output + size_of::<Option<V>>() + 2 * size_of::<Option<V::Node>>()));
        }
        Ok(None)
    }

    /// ♻ Advances one frame release or moves one original alias to the caller.
    pub fn close_one(
        &mut self, frames: &mut (impl RevisionFrameStorage<V::Node> + ?Sized), fuel: usize, copy_bytes: usize,
        output: &mut Option<RevisionAddressRetirement<V, P>>,
    ) -> Result<(usize, usize), &'static str> {
        let Some(bytes) = self.next_close_bytes(frames)? else { return Ok((0, 0)); };
        if fuel == 0 || copy_bytes < bytes || output.is_some() { return Ok((0, 0)); }
        if self.tree.next_frame_close_bytes(frames).is_some() {
            return self.tree.close_frame(frames, fuel, copy_bytes);
        }
        if let Some(path) = self.path.take() { *output = Some(RevisionAddressRetirement::Path(path)); }
        else {
            self.current = None;
            self.sibling_node = None;
            *output = self.source.take().map(RevisionAddressRetirement::Source);
        }
        Ok((1, bytes))
    }

    /// ⏭ Performs one header byte, path index byte, handle read or phase transition.
    pub fn advance(&mut self, stream: &mut RevisionHashStream, frames: &mut (impl RevisionFrameStorage<V::Node> + ?Sized), fuel: usize) -> Result<(usize, StableRevisionStatus), &'static str> {
        use AddressPhase as A;
        use StableRevisionStatus as S;
        if matches!(self.phase, A::Closing) { return Err("revision address is closing"); }
        if matches!(self.phase, A::Complete) { return Ok((0, S::Complete)); }
        if fuel == 0 { return Ok((0, S::Progress)); }
        let source = self.source.as_ref().ok_or("revision address source missing")?;
        let path = self.path.as_ref().map(AsRef::as_ref).ok_or("revision address path missing")?;
        let Some(node) = self.current else {
            self.current = Some(source.root());
            return Ok((1, S::Progress));
        };
        match self.phase {
            A::Ancestor => {
                if self.depth == path.len() { self.phase = A::Subtree; return Ok((1, S::Progress)); }
                let (_, children) = source.header(node);
                let children = children.ok_or("revision address descends through a non-element")?;
                if path[self.depth] >= children { return Err("revision address child is missing"); }
                self.header.advance_view(stream, source, node, Some(children), 1)?;
                if self.header.is_complete() {
                    self.header = RevisionNodeHeaderCursor::default();
                    self.phase = A::ChildIndex;
                }
            }
            A::ChildIndex => {
                let bytes = (path[self.depth] as u64).to_le_bytes();
                self.index_offset += stream.advance(&bytes[self.index_offset..], 1);
                if self.index_offset == bytes.len() { self.index_offset = 0; self.phase = A::Siblings; }
            }
            A::Siblings => {
                if let Some(sibling) = self.sibling_node {
                    let (_, children) = source.header(sibling);
                    self.header.advance_view(stream, source, sibling, children, 1)?;
                    if self.header.is_complete() {
                        self.header = RevisionNodeHeaderCursor::default();
                        self.sibling_node = None;
                        self.sibling += 1;
                    }
                } else {
                    let (_, children) = source.header(node);
                    let count = children.ok_or("revision address descends through a non-element")?;
                    if self.sibling == count { self.phase = A::Descend; }
                    else { self.sibling_node = Some(source.child(node, self.sibling).ok_or("revision address siblings changed")?); }
                }
            }
            A::Descend => {
                self.current = Some(source.child(node, path[self.depth]).ok_or("revision address child is missing")?);
                self.sibling = 0;
                self.depth += 1;
                self.phase = A::Ancestor;
            }
            A::Subtree => {
                let view = Subtree { source, root: node };
                let receipt = self.tree.advance(stream, &view, frames, fuel)?;
                if receipt.1 == S::Complete { self.phase = A::Complete; }
                return Ok(receipt);
            }
            A::Complete | A::Closing => unreachable!("checked above"),
        }
        Ok((1, S::Progress))
    }
}
