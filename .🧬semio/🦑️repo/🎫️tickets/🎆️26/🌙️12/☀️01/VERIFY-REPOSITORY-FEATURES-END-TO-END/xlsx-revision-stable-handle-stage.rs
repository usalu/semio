//! 🌳 Ticket-local one-unit revision traversal over an owner with stable node handles.
use super::*;

/// 🧷 Implement only for immutable, snapshot-bound owners with constant-time handle access.
pub trait StableRevisionView: XmlRevisionView {}

/// 📦 A caller-owned initialized traversal slot, bound to the same immutable owner.
#[derive(Clone, Copy)]
pub struct StableRevisionFrame<N: Copy> { node: N, next_child: usize, header: RevisionNodeHeaderCursor }

/// 📚 Retains caller-admitted traversal frames in a bounded stack.
pub trait RevisionFrameStorage<N: Copy> {
    fn frame_index_write_bytes(&self, _push: bool) -> usize { 0 }
    fn slot_available(&self, depth: usize) -> bool;
    fn frame(&self, depth: usize) -> Option<&StableRevisionFrame<N>>;
    fn frame_mut(&mut self, depth: usize) -> Option<&mut StableRevisionFrame<N>>;
    fn put_frame(&mut self, depth: usize, frame: StableRevisionFrame<N>) -> Result<(), &'static str>;
    fn clear_frame(&mut self, depth: usize) -> Result<(), &'static str>;
}

impl<N: Copy> RevisionFrameStorage<N> for [Option<StableRevisionFrame<N>>] {
    fn slot_available(&self, depth: usize) -> bool { self.get(depth).is_some_and(Option::is_none) }
    fn frame(&self, depth: usize) -> Option<&StableRevisionFrame<N>> { self.get(depth)?.as_ref() }
    fn frame_mut(&mut self, depth: usize) -> Option<&mut StableRevisionFrame<N>> { self.get_mut(depth)?.as_mut() }
    fn put_frame(&mut self, depth: usize, frame: StableRevisionFrame<N>) -> Result<(), &'static str> {
        if !self.slot_available(depth) { return Err("unavailable revision frame slot"); }
        self[depth] = Some(frame);
        Ok(())
    }
    fn clear_frame(&mut self, depth: usize) -> Result<(), &'static str> {
        self.get_mut(depth).and_then(Option::take).map(|_| ()).ok_or("revision frame missing")
    }
}

impl<N: Copy> RevisionFrameStorage<N> for Vec<Option<StableRevisionFrame<N>>> {
    fn slot_available(&self, depth: usize) -> bool { self.as_slice().slot_available(depth) }
    fn frame(&self, depth: usize) -> Option<&StableRevisionFrame<N>> { self.as_slice().frame(depth) }
    fn frame_mut(&mut self, depth: usize) -> Option<&mut StableRevisionFrame<N>> { self.as_mut_slice().frame_mut(depth) }
    fn put_frame(&mut self, depth: usize, frame: StableRevisionFrame<N>) -> Result<(), &'static str> { self.as_mut_slice().put_frame(depth, frame) }
    fn clear_frame(&mut self, depth: usize) -> Result<(), &'static str> { self.as_mut_slice().clear_frame(depth) }
}

impl<N: Copy, const LENGTH: usize> RevisionFrameStorage<N> for [Option<StableRevisionFrame<N>>; LENGTH] {
    fn slot_available(&self, depth: usize) -> bool { self.as_slice().slot_available(depth) }
    fn frame(&self, depth: usize) -> Option<&StableRevisionFrame<N>> { self.as_slice().frame(depth) }
    fn frame_mut(&mut self, depth: usize) -> Option<&mut StableRevisionFrame<N>> { self.as_mut_slice().frame_mut(depth) }
    fn put_frame(&mut self, depth: usize, frame: StableRevisionFrame<N>) -> Result<(), &'static str> { self.as_mut_slice().put_frame(depth, frame) }
    fn clear_frame(&mut self, depth: usize) -> Result<(), &'static str> { self.as_mut_slice().clear_frame(depth) }
}

/// 🚦 Frame allocation and initialization are the caller’s admitted responsibility.
#[derive(Debug, PartialEq, Eq)]
pub enum StableRevisionStatus { Progress, NeedFrames(usize), Complete }

/// 🧭 Retains only stable handles and shallow hash state; no node reference is self-owned.
pub struct StableRevisionTreeCursor { depth: usize, recursive: bool, started: bool, complete: bool, closing: bool }

impl StableRevisionTreeCursor {
    /// 🌱 Begins at the immutable view root.
    pub fn new(recursive: bool) -> Self { Self { depth: 0, recursive, started: false, complete: false, closing: false } }
    /// 🛑 Seals traversal before any frame is retired.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 📋 Quotes the retained frame and indexing writes for the next traversal step.
    pub fn next_frame_copy_bytes<V: StableRevisionView>(&self, view: &V, frames: &(impl RevisionFrameStorage<V::Node> + ?Sized)) -> Result<usize, &'static str> {
        use std::mem::size_of;
        if self.closing { return Err("revision traversal is closing"); }
        if self.complete { return Ok(0); }
        let slot_bytes = size_of::<Option<StableRevisionFrame<V::Node>>>();
        if !self.started {
            return Ok(if frames.slot_available(0) { slot_bytes + frames.frame_index_write_bytes(true) + size_of::<bool>() } else { 0 });
        }
        let frame = frames.frame(self.depth).ok_or("revision frame missing")?;
        if !frame.header.is_complete() { return Ok(size_of::<RevisionNodeHeaderCursor>() + size_of::<RevisionHashStream>()); }
        let (_, children) = view.header(frame.node);
        if self.recursive && children.is_some_and(|count| frame.next_child < count) {
            let depth = self.depth.checked_add(1).ok_or("revision depth overflow")?;
            return Ok(if frames.slot_available(depth) { slot_bytes + frames.frame_index_write_bytes(true) + 2 * size_of::<usize>() } else { 0 });
        }
        Ok(self.frame_pop_copy_bytes(frames))
    }

    fn frame_pop_copy_bytes<N: Copy>(&self, frames: &(impl RevisionFrameStorage<N> + ?Sized)) -> usize {
        use std::mem::size_of;
        size_of::<Option<StableRevisionFrame<N>>>() + frames.frame_index_write_bytes(false)
            + if self.depth == 0 { size_of::<bool>() } else { size_of::<usize>() }
    }

    /// 📏 Reports the next initialized frame's fixed copy extent.
    pub fn next_frame_close_bytes<N: Copy>(&self, frames: &(impl RevisionFrameStorage<N> + ?Sized)) -> Option<usize> {
        (self.closing && self.started && !self.complete).then(|| self.frame_pop_copy_bytes(frames))
    }

    /// ♻ Clears one funded frame in leaf-to-root order.
    pub fn close_frame<N: Copy>(&mut self, frames: &mut (impl RevisionFrameStorage<N> + ?Sized), fuel: usize, copy_bytes: usize) -> Result<(usize, usize), &'static str> {
        if !self.closing { return Err("revision traversal close was not started"); }
        let Some(bytes) = self.next_frame_close_bytes(frames) else { return Ok((0, 0)); };
        if fuel == 0 || copy_bytes < bytes { return Ok((0, 0)); }
        frames.clear_frame(self.depth)?;
        if self.depth == 0 { self.complete = true; } else { self.depth -= 1; }
        Ok((1, bytes))
    }

    /// ⏭ Performs one header byte, one child lookup, or one stack transition.
    pub fn advance<V: StableRevisionView>(&mut self, stream: &mut RevisionHashStream, view: &V, frames: &mut (impl RevisionFrameStorage<V::Node> + ?Sized), fuel: usize) -> Result<(usize, StableRevisionStatus), &'static str> {
        use StableRevisionStatus as S;
        if self.closing { return Err("revision traversal is closing"); }
        if self.complete { return Ok((0, S::Complete)); }
        if fuel == 0 { return Ok((0, S::Progress)); }
        if !self.started {
            if !frames.slot_available(0) { return Ok((0, S::NeedFrames(1))); }
            frames.put_frame(0, StableRevisionFrame { node: view.root(), next_child: 0, header: RevisionNodeHeaderCursor::default() })?;
            self.started = true;
            return Ok((1, S::Progress));
        }
        let frame = frames.frame(self.depth).ok_or("revision frame missing")?;
        let (header, children) = view.header(frame.node);
        if !frame.header.is_complete() {
            let frame = frames.frame_mut(self.depth).ok_or("revision frame missing")?;
            frame.header.advance_header(stream, header, children, 1)?;
            return Ok((1, S::Progress));
        }
        if self.recursive && children.is_some_and(|count| frame.next_child < count) {
            let next_depth = self.depth.checked_add(1).ok_or("revision depth overflow")?;
            if !frames.slot_available(next_depth) { return Ok((0, S::NeedFrames(next_depth.checked_add(1).ok_or("revision depth overflow")?)));  }
            let node = view.child(frame.node, frame.next_child).ok_or("revision child missing")?;
            frames.frame_mut(self.depth).ok_or("revision frame missing")?.next_child += 1;
            frames.put_frame(next_depth, StableRevisionFrame { node, next_child: 0, header: RevisionNodeHeaderCursor::default() })?;
            self.depth = next_depth;
            return Ok((1, S::Progress));
        }
        frames.clear_frame(self.depth)?;
        if self.depth == 0 { self.complete = true; return Ok((1, S::Complete)); }
        self.depth -= 1;
        Ok((1, S::Progress))
    }
}
