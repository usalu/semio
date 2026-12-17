//! 🧭 Incrementally resolve a borrowed DockPath using the staged axis iterator.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DockProbeStep<'a> { Blocked, Pending, Complete(Option<(&'a DockNode, Rect)>) }

impl Copy for DockAxisSlots<'_> {}
impl Clone for DockAxisSlots<'_> { fn clone(&self) -> Self { *self } }

#[derive(Clone, Copy)]
enum DockProbePhase<'a> {
    Branch,
    Sum { children: &'a [(DockNode, f32)], horizontal: bool, index: usize, total: f32 },
    Slots(DockAxisSlots<'a>),
    Done(Option<(&'a DockNode, Rect)>),
}

/// 🧷 Keeps the unchanged dock tree and requested path borrowed for every turn.
#[derive(Clone, Copy)]
pub struct DockPathProbe<'a> {
    node: &'a DockNode,
    path: &'a [usize],
    depth: usize,
    bounds: Rect,
    separator: f32,
    phase: DockProbePhase<'a>,
}

impl<'a> DockPathProbe<'a> {
    /// 🌱 Creates an unscanned probe with caller-provided geometry.
    pub fn new(node: &'a DockNode, bounds: Rect, path: &'a [usize], separator: f32) -> Self {
        Self { node, path, depth: 0, bounds, separator, phase: DockProbePhase::Branch }
    }

    /// 💳 Pays before one branch, sibling weight, or exact axis-slot inspection.
    pub fn step<E>(&mut self, pay: impl FnOnce() -> Result<bool, E>) -> Result<DockProbeStep<'a>, E> {
        if let DockProbePhase::Done(result) = self.phase { return Ok(DockProbeStep::Complete(result)); }
        if !pay()? { return Ok(DockProbeStep::Blocked); }
        match &mut self.phase {
            DockProbePhase::Branch => {
                let Some(&target) = self.path.get(self.depth) else {
                    let result = Some((self.node, self.bounds));
                    self.phase = DockProbePhase::Done(result);
                    return Ok(DockProbeStep::Complete(result));
                };
                let (children, horizontal) = match self.node {
                    DockNode::Row(children) => (children.as_slice(), true),
                    DockNode::Column(children) => (children.as_slice(), false),
                    DockNode::Stack { .. } => { self.phase = DockProbePhase::Done(None); return Ok(DockProbeStep::Complete(None)); }
                };
                if target >= children.len() { self.phase = DockProbePhase::Done(None); return Ok(DockProbeStep::Complete(None)); }
                self.phase = DockProbePhase::Sum { children, horizontal, index: 0, total: -0.0 };
            }
            DockProbePhase::Sum { children, horizontal, index, total } => {
                if let Some((_, weight)) = children.get(*index) {
                    *total += if weight.is_finite() { weight.max(0.0) } else { 0.0 };
                    *index += 1;
                } else {
                    let extent = if *horizontal { self.bounds.w } else { self.bounds.h };
                    let separator = axis_separator_extent(extent, children.len(), self.separator);
                    self.phase = DockProbePhase::Slots(DockAxisSlots {
                        children, bounds: self.bounds, horizontal: *horizontal, separator,
                        distributable: axis_distributable_extent(extent, children.len(), self.separator),
                        total_weight: *total, cursor: if *horizontal { self.bounds.x } else { self.bounds.y }, index: 0,
                    });
                }
            }
            DockProbePhase::Slots(slots) => {
                let slot = slots.next().expect("validated child index");
                if slot.index == self.path[self.depth] {
                    self.node = slot.node;
                    self.bounds = slot.rect;
                    self.depth += 1;
                    self.phase = DockProbePhase::Branch;
                }
            }
            DockProbePhase::Done(_) => unreachable!(),
        }
        Ok(DockProbeStep::Pending)
    }
}

/// 🪟 Resolves the exact full-bleed stack body, including maximized paths.
#[derive(Clone, Copy)]
pub struct DockStackBodyProbe<'a> {
    path: &'a [usize],
    maximized: Option<&'a [usize]>,
    compared: usize,
    bounds: Rect,
    node: DockPathProbe<'a>,
    finish: Option<Option<(&'a DockNode, Rect)>>,
    done: Option<Option<(&'a [DockStackTab], &'a str, Rect)>>,
}

impl<'a> DockStackBodyProbe<'a> {
    /// 🌱 Borrows the dock and requested path without scanning either.
    pub fn new(dock: &'a DockState, bounds: Rect, path: &'a [usize]) -> Self {
        Self { path, maximized: dock.maximized_stack.as_deref(), compared: 0, bounds, node: DockPathProbe::new(&dock.root, bounds, path, 0.0), finish: None, done: None }
    }

    /// 💳 Pays for each path comparison, axis inspection, and final stack check.
    pub fn step<E>(&mut self, pay: impl FnOnce() -> Result<bool, E>) -> Result<DockBodyProbeStep<'a>, E> {
        if let Some(result) = self.done { return Ok(DockBodyProbeStep::Complete(result)); }
        if let Some(maximized) = self.maximized {
            if self.compared <= maximized.len() {
                if !pay()? { return Ok(DockBodyProbeStep::Blocked); }
                if maximized.len() != self.path.len() { self.done = Some(None); return Ok(DockBodyProbeStep::Complete(None)); }
                if self.compared < maximized.len() {
                    if maximized[self.compared] != self.path[self.compared] { self.done = Some(None); return Ok(DockBodyProbeStep::Complete(None)); }
                    self.compared += 1;
                } else { self.compared += 1; }
                return Ok(DockBodyProbeStep::Pending);
            }
        }
        if let Some(node) = self.finish {
            if !pay()? { return Ok(DockBodyProbeStep::Blocked); }
            let result = node.and_then(|(node, rect)| match node {
                DockNode::Stack { windows, active } => Some((windows.as_slice(), active.as_str(), WindowFrame::content_bounds(if self.maximized.is_some() { self.bounds } else { rect }))),
                _ => None,
            });
            self.done = Some(result);
            return Ok(DockBodyProbeStep::Complete(result));
        }
        match self.node.step(pay)? {
            DockProbeStep::Blocked => Ok(DockBodyProbeStep::Blocked),
            DockProbeStep::Pending => Ok(DockBodyProbeStep::Pending),
            DockProbeStep::Complete(node) => { self.finish = Some(node); Ok(DockBodyProbeStep::Pending) }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DockBodyProbeStep<'a> { Blocked, Pending, Complete(Option<(&'a [DockStackTab], &'a str, Rect)>) }
