//! 🌳 Streams exact authored node addresses, including hidden subtrees.

use semio_framework_value::{PagedList, RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, layer_base, snapshot::DrawingSnapshot};

const MAX_DEPTH: usize = 32;
type LayerList = PagedList<DrawingLayerNode, { usize::MAX }>;

#[derive(Clone, Copy)]
struct Frame {
    child: usize,
    ordinal: usize,
    next: usize,
    visible: bool,
    path_work: u64,
    next_work: Option<u64>,
    path_depth: usize,
    next_depth: usize,
}

impl Frame {
    const ROOTS: Self = Self {
        child: 0, ordinal: 0, next: 0, visible: true, path_work: 0, next_work: None, path_depth: 0, next_depth: 0,
    };
}

fn slot_work(list: &LayerList, index: usize) -> Result<Option<u64>, ValueError> {
    (index < list.len()).then(|| list.get_source_work_demand(index).map_err(ValueError::from))
        .transpose()
}

fn read_slot<'a>(list: &'a LayerList, index: usize, work: &mut u64) -> Result<&'a DrawingLayerNode, ValueError> {
    let outcome = list.get_source_step(index, *work);
    let read = u64::try_from(outcome.work).map_err(|_| ValueError::invariant("snapshot raster read work overflow"))?;
    *work = work.checked_sub(read).ok_or_else(|| ValueError::invariant("snapshot raster read exceeded its quote"))?;
    outcome.result.map_err(ValueError::from)?
        .ok_or_else(|| ValueError::invariant("snapshot raster read was underfunded"))
}

pub(crate) enum WalkTurn<'a> {
    Pending,
    Node {
        ordinal: usize,
        parent: Option<usize>,
        sibling: usize,
        route: [u32; MAX_DEPTH],
        route_work: u64,
        route_depth: usize,
        depth: usize,
        visible: bool,
        node: &'a DrawingLayerNode,
    },
    CloseGroup { ordinal: usize, subtree_end: usize },
    Complete,
}

pub(crate) struct AuthoredPreorder {
    frames: [Frame; MAX_DEPTH + 1],
    depth: usize,
    ordinal: usize,
}

impl Default for AuthoredPreorder {
    fn default() -> Self {
        Self { frames: [Frame::ROOTS; MAX_DEPTH + 1], depth: 0, ordinal: 0 }
    }
}

impl AuthoredPreorder {
    fn siblings<'a>(&self, snapshot: &'a DrawingSnapshot, work: &mut u64) -> Result<&'a LayerList, ValueError> {
        let mut siblings = &snapshot.layers;
        for frame in &self.frames[1..self.depth + 1] {
            let DrawingLayerNode::Group(parent) = read_slot(siblings, frame.child, work)? else {
                return Err(ValueError::invariant("snapshot raster scope address changed"));
            };
            siblings = &parent.children;
        }
        Ok(siblings)
    }

    pub(crate) fn step<'a>(
        &mut self,
        snapshot: &'a DrawingSnapshot,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(WalkTurn<'a>, RetainedCloneProgress), ValueError> {
        let depth = self.depth + 1;
        let progress = RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: 2 * std::mem::size_of::<Frame>() + 2 * std::mem::size_of::<usize>() + 2 * std::mem::size_of::<[u32; MAX_DEPTH]>(),
            ..Default::default()
        };
        let grant = effect.grant();
        if !progress.fits(grant) || grant.maximum_depth < depth {
            return Ok((WalkTurn::Pending, Default::default()));
        }

        let Frame { next, ordinal: group, visible: inherited, path_work, next_work, path_depth, next_depth, .. } = self.frames[self.depth];
        let next_work = if self.depth == 0 { slot_work(&snapshot.layers, next)? } else { next_work };
        let next_depth = if self.depth == 0 { snapshot.layers.next_get_depth_demand(next).map_err(ValueError::from)? } else { next_depth };
        let route_depth = path_depth.max(next_depth);
        if grant.maximum_depth < route_depth { return Ok((WalkTurn::Pending, Default::default())); }
        let lookup = match next_work {
            Some(work) => path_work.checked_add(work).ok_or_else(|| ValueError::invariant("snapshot raster path work overflow"))?,
            None => 0,
        };
        let work = lookup.checked_add(1).ok_or_else(|| ValueError::invariant("snapshot raster turn work overflow"))?;
        if effect.remaining_work_units()? < work || !effect.performed(work)? {
            return Ok((WalkTurn::Pending, Default::default()));
        }
        if next_work.is_none() {
            if self.depth == 0 {
                return Ok((WalkTurn::Complete, progress));
            }
            self.depth -= 1;
            return Ok((WalkTurn::CloseGroup { ordinal: group, subtree_end: self.ordinal }, progress));
        }
        if self.depth == MAX_DEPTH {
            return Err(ValueError::invariant("snapshot raster scope depth exceeded"));
        }
        let ordinal = self.ordinal;
        if ordinal >= (u32::MAX >> 1) as usize {
            return Err(ValueError::invariant("snapshot raster scope authored extent exceeded"));
        }

        let mut remaining = lookup;
        let siblings = self.siblings(snapshot, &mut remaining)?;
        let node = read_slot(siblings, next, &mut remaining)?;
        if remaining != 0 {
            return Err(ValueError::invariant("snapshot raster source quote changed"));
        }
        let following = slot_work(siblings, next + 1)?;
        let following_depth = siblings.next_get_depth_demand(next + 1).map_err(ValueError::from)?;
        let children = match node {
            DrawingLayerNode::Group(group) => Some((slot_work(&group.children, 0)?, group.children.next_get_depth_demand(0).map_err(ValueError::from)?)),
            _ => None,
        };
        let mut route = [0u32; MAX_DEPTH];
        for (index, frame) in self.frames[1..self.depth + 1].iter().enumerate() {
            route[index] = u32::try_from(frame.child).map_err(|_| ValueError::invariant("snapshot route sibling overflow"))?;
        }
        route[self.depth] = u32::try_from(next).map_err(|_| ValueError::invariant("snapshot route sibling overflow"))?;
        let parent = (self.depth != 0).then_some(group);
        let visible = inherited && layer_base(node).visible;
        self.frames[self.depth].next = next + 1;
        self.frames[self.depth].next_work = following;
        self.frames[self.depth].next_depth = following_depth;
        self.ordinal += 1;
        if let Some((next_work, next_depth)) = children {
            self.depth += 1;
            self.frames[self.depth] = Frame { child: next, ordinal, next: 0, visible, path_work: lookup, next_work, path_depth: route_depth, next_depth };
        }
        Ok((WalkTurn::Node { ordinal, parent, sibling: next, route, route_work: lookup, route_depth, depth, visible, node }, progress))
    }
}
