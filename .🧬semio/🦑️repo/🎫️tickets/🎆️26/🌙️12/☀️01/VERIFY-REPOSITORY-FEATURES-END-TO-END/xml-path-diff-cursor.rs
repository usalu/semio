/// 🧭 Retains path lowering while the caller supplies each admitted one-entry allocation.
pub struct XmlPathDiffCursor<'a> {
    path: &'a [usize],
    remaining: usize,
    wrapped: usize,
    node: Option<XmlNodeDiff>,
    closing: bool,
}

impl<'a> XmlPathDiffCursor<'a> {
    /// 🪡 Binds a leaf and its immutable base-coordinate path.
    pub fn new(path: &'a [usize], leaf: XmlNodeDiff) -> Self {
        Self { path, remaining: path.len(), wrapped: 0, node: Some(leaf), closing: false }
    }

    /// 📦 Requests one empty, allocation with room for one entry for the next path segment.
    pub fn needs_slot(&self) -> bool { !self.closing && self.remaining != 0 }

    /// ⏭ Wraps at most one segment; zero fuel leaves the cursor unchanged.
    pub fn advance(&mut self, fuel: usize, mut slot: Vec<XmlChildModified>) -> Result<Vec<XmlChildModified>, (&'static str, Vec<XmlChildModified>)> {
        if self.closing || self.remaining == 0 { return Err(("path cursor cannot advance", slot)); }
        if fuel == 0 { return Ok(slot); }
        if !slot.is_empty() || slot.capacity() == 0 { return Err(("an empty admitted slot is required", slot)); }
        let index = self.path[self.remaining - 1];
        slot.push(XmlChildModified { index, diff: self.node.take().expect("path cursor node") });
        self.node = Some(XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { removed: Vec::new(), modified: slot, added: Vec::new() }) }));
        self.remaining -= 1;
        self.wrapped += 1;
        Ok(Vec::new())
    }

    /// 🛑 Prevents further construction and enables one-allocation-at-a-time retirement.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// ♻ Unwraps one owned path segment and returns its allocation for admitted retirement.
    pub fn release_one(&mut self, fuel: usize) -> Option<Vec<XmlChildModified>> {
        if !self.closing || fuel == 0 || self.wrapped == 0 { return None; }
        let XmlNodeDiff::Element(XmlElementDiff { children: Some(XmlChildrenDiff { mut modified, .. }), .. }) = self.node.take().expect("path cursor node") else { unreachable!("owned path wrapper") };
        let child = modified.pop().expect("owned path child");
        self.node = Some(child.diff);
        self.wrapped -= 1;
        Some(modified)
    }

    /// 📤 Transfers the leaf only after all wrappers have been retired.
    pub fn take_closed_leaf(&mut self) -> Option<XmlNodeDiff> {
        if !self.closing || self.wrapped != 0 { return None; }
        self.node.take()
    }

    /// 🧾 Transfers a completed XML diff without copying its path or leaf.
    pub fn finish(mut self) -> Result<XmlDiff, Self> {
        if self.closing || self.remaining != 0 { return Err(self); }
        Ok(XmlDiff { root: self.node.take(), ..Default::default() })
    }
}

