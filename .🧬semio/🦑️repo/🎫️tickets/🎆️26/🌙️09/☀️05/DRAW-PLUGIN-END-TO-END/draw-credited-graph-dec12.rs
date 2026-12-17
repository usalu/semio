//! 🗺️ Indexes the exact authored tree and streams Boolean raster dependencies.

use super::dependencies::{RasterDependencyNode, RasterNodeKind};
use super::preorder::{AuthoredPreorder, WalkTurn};
use super::{append, update};
use semio_framework_value::{PagedList, RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use semio_framework_value::paged::Utf8Text;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, layer_base, snapshot::DrawingSnapshot};
use semio_s_artifact_draw_drawing_scene::preparation::DrawingSceneSource;

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
pub(super) struct Address {
    pub(super) dependency: RasterDependencyNode,
    pub(super) sibling: usize,
    pub(super) boolean: bool,
    pub(super) depth: usize,
    pub(super) route: [u32; 32],
    pub(super) route_work: u64,
    pub(super) route_depth: usize,
}

#[derive(Default, semio_framework_value::RetireOwned)]
pub(super) struct GraphShape {
    pub(super) rows: PagedList<Address, { usize::MAX }>,
}

#[derive(Default)]
pub(super) struct GraphWalk {
    preorder: AuthoredPreorder,
    pending: Option<GraphEdit>,
}

#[derive(Clone, Copy)]
enum GraphEdit {
    Insert(Address),
    Close { ordinal: usize, subtree_end: usize },
}

impl GraphWalk {
    pub(super) fn step(
        &mut self,
        shape: &mut GraphShape,
        snapshot: &DrawingSnapshot,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(bool, RetainedCloneProgress), ValueError> {
        if let Some(edit) = self.pending.as_ref() {
            let work = match edit {
                GraphEdit::Insert(_) if shape.rows.has_reserved_slot() => shape.rows.push_reserved_source_work_demand().map_err(ValueError::from)?,
                GraphEdit::Insert(_) => shape.rows.reserve_one_work_demand().map_err(ValueError::from)?,
                GraphEdit::Close { ordinal, .. } => shape.rows.get_source_work_demand(*ordinal).map_err(ValueError::from)?,
            };
            let grant=effect.grant();let gap=std::mem::size_of::<Option<GraphEdit>>();
            let Some(copy)=grant.maximum_copy_bytes.checked_sub(gap) else{return Ok((false,Default::default()))};
            if grant.maximum_items == 0 || effect.remaining_work_units()? < work { return Ok((false, Default::default())); }
            let mut child=effect.nested(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:copy,..grant});
            let (done, mut progress) = match edit {
                GraphEdit::Insert(row) if shape.rows.has_reserved_slot() => {
                    let demand=shape.rows.push_reserved_source_demand().map_err(ValueError::from)?;let g=child.grant();
                    if g.maximum_items==0||g.maximum_depth<demand.depth||g.maximum_copy_bytes<demand.copy_bytes{return Ok((false,Default::default()))}
                    if !child.performed(work)?{return Err(ValueError::invariant("snapshot graph append exceeded Work"))}
                    shape.rows.push_reserved(*row).map_err(|_|ValueError::invariant("snapshot graph slot disappeared"))?;
                    (true,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
                }
                GraphEdit::Insert(_) => {
                    let turn=shape.rows.reserve_one_funded(&mut child);
                    match turn.result.map_err(|error|match error{
                        semio_framework_value::PagedListReservationFailure::Work(error)=>error,
                        semio_framework_value::PagedListReservationFailure::Allocation{error,copied_bytes}=>ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress{copied_items:usize::from(copied_bytes!=0||error.allocated_bytes!=0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default()})
                    })? { semio_framework_value::PagedListReservationOutcome::Denied=>(false,Default::default()),semio_framework_value::PagedListReservationOutcome::Ready(progress)=>(false,progress) }
                }
                GraphEdit::Close { ordinal, subtree_end } => update(&mut shape.rows, *ordinal, &mut child, |row| {
                    row.dependency.subtree_end = *subtree_end;
                })?,
            };
            if done { self.pending = None; progress.copied_bytes+=gap; }
            return Ok((false, progress));
        }
        let grant = effect.grant();
        let gap = std::mem::size_of::<Option<GraphEdit>>();
        let Some(copy) = grant.maximum_copy_bytes.checked_sub(gap) else {
            return Ok((false, Default::default()));
        };
        let (turn, mut progress) = self.preorder.step(snapshot,
            &mut effect.nested(semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: copy, ..grant }))?;
        self.pending = match turn {
            WalkTurn::Pending => return Ok((false, progress)),
            WalkTurn::Complete => return Ok((true, progress)),
            WalkTurn::CloseGroup { ordinal, subtree_end } => Some(GraphEdit::Close { ordinal, subtree_end }),
            WalkTurn::Node { ordinal, parent, sibling, route, route_work, route_depth, visible, node, depth } => {
                let kind = match node {
                    DrawingLayerNode::Group(_) => RasterNodeKind::Group,
                    DrawingLayerNode::Trace(_) => RasterNodeKind::Trace,
                    DrawingLayerNode::Image(_) => RasterNodeKind::Image,
                    _ => RasterNodeKind::Other,
                };
                Some(GraphEdit::Insert(Address {
                    dependency: RasterDependencyNode::new(parent, ordinal + 1, kind, visible),
                    sibling,
                    route, route_work, route_depth,
                    boolean: matches!(node, DrawingLayerNode::Boolean(_)),
                    depth,
                }))
            }
        };
        progress.copied_bytes += gap;
        Ok((false, progress))
    }
}

impl GraphShape {
    pub(super) fn layer<'a>(&self, snapshot: &'a DrawingSnapshot, ordinal: usize) -> Result<&'a DrawingLayerNode, ValueError> {
        let mut path = [0; 32];
        let mut len = 0;
        let mut cursor = Some(ordinal);
        while let Some(index) = cursor {
            let at = path.get_mut(len).ok_or_else(|| ValueError::invariant("snapshot graph depth exceeded"))?;
            let row = self.rows.get(index).ok_or_else(|| ValueError::invariant("snapshot graph ordinal missing"))?;
            *at = row.sibling;
            len += 1;
            cursor = row.dependency.parent;
        }
        let mut address = path[..len].iter().rev();
        let mut node = address.next().and_then(|&root| snapshot.root(root));
        for &sibling in address {
            let Some(DrawingLayerNode::Group(group)) = node else {
                return Err(ValueError::invariant("snapshot graph group changed"));
            };
            node = group.children.get(sibling);
        }
        node.ok_or_else(|| ValueError::invariant("snapshot graph layer changed"))
    }

    pub(super) fn layer_key<'a>(&self, snapshot: &'a DrawingSnapshot, ordinal: usize) -> Result<&'a dyn Utf8Text, ValueError> {
        Ok(&layer_base(self.layer(snapshot, ordinal)?).id)
    }

    pub(super) fn asset_key<'a>(snapshot: &'a DrawingSnapshot, ordinal: usize) -> Result<&'a dyn Utf8Text, ValueError> {
        snapshot.asset_at(ordinal).map(|(key, _)| key)
            .ok_or_else(|| ValueError::invariant("snapshot graph asset changed"))
    }

    pub(super) fn name_work(&self, ordinal: usize) -> Result<u64, ValueError> {
        let row = self.rows.get(ordinal).ok_or_else(|| ValueError::invariant("snapshot graph ordinal missing"))?;
        let row_depth = self.rows.next_get_depth_demand(ordinal).map_err(ValueError::from)?;
        Ok(((row_depth + 1) * row.depth) as u64)
    }
}

pub(super) fn asset_name(node: &DrawingLayerNode) -> Result<&dyn Utf8Text, ValueError> {
    match node {
        DrawingLayerNode::Trace(trace) => Ok(&trace.source_key),
        DrawingLayerNode::Image(image) => Ok(&image.image_key),
        _ => Err(ValueError::invariant("snapshot graph raster kind changed")),
    }
}

/// 🧭️ Owns one paid, fixed-width authored route without retaining a snapshot borrow.
#[derive(Default)]
pub(super) struct CreditedRoute { selected: Option<Address>, ordinal: Option<usize>, source: Option<semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity> }
impl CreditedRoute {
    pub(super) fn ordinal(&self) -> Option<usize> { self.ordinal }
    pub(super) fn boolean(&self) -> Option<bool> { self.selected.as_ref().map(|row| row.boolean) }
    pub(super) fn depth(&self) -> usize { self.selected.as_ref().map_or(0, |row| row.route_depth) }
    /// 📥️ Copies a single graph row only after the actual source-indexed lookup is paid.
    pub(super) fn select(&mut self, shape: &GraphShape, ordinal: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.selected.is_some() { return Err(ValueError::invariant("snapshot raster route already selected")); }
        let source = effect.work_source_turn().ok_or_else(|| ValueError::invariant("snapshot raster route Source missing"))?.issuer();
        let cost = shape.rows.get_source_work_demand(ordinal).map_err(ValueError::from)?;
        let total = cost.checked_add(1).ok_or_else(|| ValueError::invariant("snapshot graph row work overflow"))?;
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * std::mem::size_of::<Option<Address>>() + std::mem::size_of::<Option<usize>>() + std::mem::size_of::<Option<semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity>>(), ..Default::default() };
        let grant = effect.grant();
        if !progress.fits(grant) || grant.maximum_depth < shape.rows.next_get_depth_demand(ordinal).map_err(ValueError::from)? || effect.remaining_work_units()? < total { return Ok(Default::default()); }
        if !effect.performed(total)? { return Err(ValueError::invariant("snapshot graph route exceeded Work")); }
        let turn = shape.rows.get_source_step(ordinal, cost);
        if turn.work != u128::from(cost) { return Err(ValueError::invariant("snapshot graph route row work changed")); }
        let row = turn.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("snapshot graph row unavailable"))?;
        self.selected = Some(*row);
        self.ordinal = Some(ordinal);
        self.source = Some(source);
        Ok(progress)
    }
    /// 📐️ Quotes only authored indexed hops; the graph row was paid separately.
    pub(super) fn work(&self) -> Result<u64, ValueError> {
        self.selected.as_ref().map(|row| row.route_work).ok_or_else(|| ValueError::invariant("snapshot raster route missing"))
    }
    /// 🔎️ Reborrows the original node only after the complete saved source route is funded.
    pub(super) fn resolve<'a>(&self, snapshot: &'a DrawingSnapshot, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<&'a DrawingLayerNode>, ValueError> {
        if effect.work_source_turn().is_none_or(|turn| Some(turn.issuer()) != self.source) { return Err(ValueError::invariant("snapshot raster route Source changed")); }
        let row = self.selected.as_ref().ok_or_else(|| ValueError::invariant("snapshot raster route missing"))?;
        if row.depth == 0 || row.depth > row.route.len() { return Err(ValueError::invariant("snapshot raster route depth invalid")); }
        if effect.grant().maximum_depth < row.route_depth || effect.remaining_work_units()? < row.route_work { return Ok(None); }
        if !effect.performed(row.route_work)? { return Err(ValueError::invariant("snapshot raster route exceeded Work")); }
        let mut remaining = row.route_work;
        let mut siblings = &snapshot.layers;
        for (position, &index) in row.route[..row.depth].iter().enumerate() {
            let turn = siblings.get_source_step(index as usize, remaining);
            let used = u64::try_from(turn.work).map_err(|_| ValueError::invariant("snapshot raster route work overflow"))?;
            remaining = remaining.checked_sub(used).ok_or_else(|| ValueError::invariant("snapshot raster route exceeded quote"))?;
            let node = turn.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("snapshot raster route changed"))?;
            if position + 1 == row.depth {
                if remaining != 0 { return Err(ValueError::invariant("snapshot raster route quote changed")); }
                return Ok(Some(node));
            }
            let DrawingLayerNode::Group(group) = node else { return Err(ValueError::invariant("snapshot raster route group changed")); };
            siblings = &group.children;
        }
        Err(ValueError::invariant("snapshot raster route empty"))
    }
    /// 🧹️ Clears only the inline copied route; this does not retire authored ownership.
    pub(super) fn clear(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.selected.is_none() { return Ok(Default::default()); }
        if effect.work_source_turn().is_none_or(|turn| Some(turn.issuer()) != self.source) { return Err(ValueError::invariant("snapshot raster route Source changed")); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * std::mem::size_of::<Option<Address>>() + std::mem::size_of::<Option<usize>>() + std::mem::size_of::<Option<semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity>>(), ..Default::default() };
        if !progress.fits(effect.grant()) || effect.grant().maximum_depth == 0 || effect.remaining_work_units()? < 1 { return Ok(Default::default()); }
        if !effect.performed(1)? { return Err(ValueError::invariant("snapshot raster route clear exceeded Work")); }
        self.selected = None;
        self.ordinal = None;
        self.source = None;
        Ok(progress)
    }
}

/// 🪢️ Holds an exact paid Boolean-child quote bound to one selected authored route.
#[derive(Default)]
pub(super) struct CreditedOperand { quote: Option<(usize, usize, u64, usize)> }
impl CreditedOperand {
    pub(super) fn prepared(&self) -> bool { self.quote.is_some() }
    pub(super) fn depth(&self, route: &CreditedRoute) -> usize { self.quote.map_or(0, |(_, _, _, depth)| depth).max(route.depth()) }
    /// 📏️ Reads the Boolean under the already selected route to quote its actual child lookup.
    pub(super) fn prepare(&mut self, route: &CreditedRoute, snapshot: &DrawingSnapshot, edge: usize,
        effect: &mut RetainedAllocationEffect<'_>) -> Result<(Option<bool>, RetainedCloneProgress), ValueError> {
        if self.quote.is_some() { return Err(ValueError::invariant("snapshot Boolean operand already selected")); }
        let ordinal = route.ordinal.ok_or_else(|| ValueError::invariant("snapshot Boolean route missing"))?;
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * std::mem::size_of::<Option<(usize, usize, u64, usize)>>(), ..Default::default() };
        let total = route.work()?.checked_add(1).ok_or_else(|| ValueError::invariant("snapshot Boolean work overflow"))?;
        if !progress.fits(effect.grant()) || effect.grant().maximum_depth == 0 || effect.remaining_work_units()? < total { return Ok((None, Default::default())); }
        let Some(node) = route.resolve(snapshot, effect)? else { return Ok((None, Default::default())); };
        if !effect.performed(1)? { return Err(ValueError::invariant("snapshot Boolean quote exceeded Work")); }
        let DrawingLayerNode::Boolean(boolean) = node else { return Err(ValueError::invariant("snapshot Boolean kind changed")); };
        if edge > boolean.children.len() { return Err(ValueError::invariant("snapshot Boolean edge out of range").with_retained_progress(progress)); }
        if edge == boolean.children.len() { return Ok((Some(false), progress)); }
        let work = boolean.children.get_source_work_demand(edge).map_err(ValueError::from)?;
        let depth = boolean.children.next_get_depth_demand(edge).map_err(ValueError::from)?;
        self.quote = Some((ordinal, edge, work, depth));
        Ok((Some(true), progress))
    }
    /// 📐️ Quotes parent reborrow plus the actual paged Boolean-child lookup.
    pub(super) fn work(&self, route: &CreditedRoute) -> Result<u64, ValueError> {
        let (ordinal, _, work, _) = self.quote.ok_or_else(|| ValueError::invariant("snapshot Boolean quote missing"))?;
        if route.ordinal != Some(ordinal) { return Err(ValueError::invariant("snapshot Boolean route changed")); }
        route.work()?.checked_add(work).ok_or_else(|| ValueError::invariant("snapshot Boolean work overflow"))
    }
    /// 🔎️ Borrows the exact operand through its paid original parent and child source steps.
    pub(super) fn resolve<'a>(&self, route: &CreditedRoute, snapshot: &'a DrawingSnapshot,
        effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<&'a dyn Utf8Text>, ValueError> {
        let (_, edge, child_work, child_depth) = self.quote.ok_or_else(|| ValueError::invariant("snapshot Boolean quote missing"))?;
        let total = self.work(route)?;
        if effect.grant().maximum_depth < child_depth || effect.remaining_work_units()? < total { return Ok(None); }
        let Some(node) = route.resolve(snapshot, effect)? else { return Ok(None); };
        let DrawingLayerNode::Boolean(boolean) = node else { return Err(ValueError::invariant("snapshot Boolean kind changed")); };
        if !effect.performed(child_work)? { return Err(ValueError::invariant("snapshot Boolean child exceeded Work")); }
        let turn = boolean.children.get_source_step(edge, child_work);
        if turn.work != u128::from(child_work) { return Err(ValueError::invariant("snapshot Boolean child quote changed")); }
        let child = turn.result.map_err(ValueError::from)?.ok_or_else(|| ValueError::invariant("snapshot Boolean operand changed"))?;
        Ok(Some(child as &dyn Utf8Text))
    }
    /// 🧹️ Clears the paid quote before a different operand or route is selected.
    pub(super) fn clear(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.quote.is_none() { return Ok(Default::default()); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * std::mem::size_of::<Option<(usize, usize, u64, usize)>>(), ..Default::default() };
        if !progress.fits(effect.grant()) || effect.grant().maximum_depth == 0 || effect.remaining_work_units()? < 1 { return Ok(Default::default()); }
        if !effect.performed(1)? { return Err(ValueError::invariant("snapshot Boolean quote clear exceeded Work")); }
        self.quote = None; Ok(progress)
    }
}
