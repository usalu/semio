//! 🎟️ Bounded exact credits for the mounted surface snapshot.
use super::*;

/// 📋️ Exact retained snapshot and symbol draw credits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fem3dSurfaceSnapshotPlan {
    pub descriptor: World3dSnapshotDescriptor,
    pub symbol_instances: u32,
    pub symbol_bytes: u32,
}

/// 🧮️ Counts one source record or compares one solid per original turn.
pub struct Fem3dSurfaceSnapshotPreflight {
    source: World3dSnapshotLease,
    operation: u64,
    revision: u64,
    generation: u64,
    order: Fem3dSurfaceDrawOrder,
    page: u16,
    item: usize,
    solids: usize,
    items: u32,
    bytes: u32,
    symbol_instances: u32,
    symbol_bytes: u32,
    solid_bytes: u32,
    phase: u8,
}
semio_framework_value::artifact_retire_leaf!(Fem3dSurfaceSnapshotPreflight);
impl Fem3dSurfaceSnapshotPreflight {
    pub fn new(child: &Fem3dNumericalChild, doc: &Fem3dSnapshot, source: World3dSnapshotLease, revision: u64, operation: u64, generation: u64) -> Option<Self> {
        if source.page_count != 21 || operation == 0 || generation == 0 { return None; }
        Some(Self { source, operation, revision, generation, order: Fem3dSurfaceDrawOrder::from_child(child, doc)?, page: 2, item: 0, solids: 0, items: 1, bytes: 3, symbol_instances: 0, symbol_bytes: 3, solid_bytes: 0, phase: 0 })
    }
    pub fn order(&self) -> Option<&Fem3dSurfaceDrawOrder> { (self.phase == 3).then_some(&self.order) }
    pub fn source(&self) -> World3dSnapshotLease { self.source }
    pub fn plan(&self) -> Option<Fem3dSurfaceSnapshotPlan> {
        if self.phase != 3 { return None; }
        let draws = u16::try_from(self.solids.checked_add(1)?).ok()?;
        let pages = u16::try_from(20usize.checked_add(self.solids.checked_mul(2)?)?).ok()?;
        Some(Fem3dSurfaceSnapshotPlan { descriptor: World3dSnapshotDescriptor { revision: self.revision, generation: self.generation, page_count: pages, item_count: self.items, byte_count: self.bytes, draw_count: draws, draw_instance_count: self.symbol_instances.checked_add(u32::try_from(self.solids).ok()?)?, draw_byte_count: self.symbol_bytes.checked_add(self.solid_bytes)? }, symbol_instances: self.symbol_instances, symbol_bytes: self.symbol_bytes })
    }
    pub fn advance(&mut self, child: &Fem3dNumericalChild, doc: &Fem3dSnapshot, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if cx.operation().0 != self.operation || cx.generation().0 != self.generation { return Err(ValueError::invariant("surface snapshot operation changed").into()); }
        if !self.order.matches_child(child, doc) { return Err(ValueError::invariant("surface snapshot source changed").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        semio_ui_scene::world3d_snapshot_with_page(self.source, 0, |_| ()).map_err(|_| ValueError::invariant("surface snapshot source stale"))?;
        if self.phase == 0 {
            match self.order.advance_child(child, doc, cx)? {
                Fem3dSurfaceAdvance::Done => {
                    let grant = cx.retained_grant();
                    if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < size_of::<u8>() { return Ok(false); }
                    self.phase = 1; cx.consume_fuel(1); cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u8>(), ..Default::default() })?;
                }
                Fem3dSurfaceAdvance::Cancelled | Fem3dSurfaceAdvance::Pending | Fem3dSurfaceAdvance::Progress => {}
                Fem3dSurfaceAdvance::Triangle(_) => return Err(ValueError::invariant("surface draw ordering emitted geometry").into()),
            }
            return Ok(false);
        }
        if self.phase == 3 { return Ok(true); }
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < size_of::<usize>() + 4 * size_of::<u32>() { return Ok(false); }
        if self.phase == 1 {
            if self.page == 21 {
                self.phase = 2; cx.consume_fuel(1); cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u8>(), ..Default::default() })?; return Ok(false);
            }
            let (kind, count, record) = semio_ui_scene::world3d_snapshot_with_page(self.source, self.page, |page| {
                let record = page.item(self.item).copied().map(|item| {
                    let mut bytes = 0usize;
                    for span in item.strings.iter().flatten() { page.string(*span)?; bytes = bytes.checked_add(usize::from(span.len))?; }
                    Some((item, bytes))
                }).flatten();
                (page.kind(), page.item_count(), record)
            }).map_err(|_| ValueError::invariant("surface symbol source stale"))?;
            let expected = if self.page <= 9 { World3dSnapshotPageKind::Instance } else { World3dSnapshotPageKind::Status };
            if kind != expected { return Err(ValueError::invariant("surface symbol page kind changed").into()); }
            if self.item == count {
                self.page += 1; self.item = 0; cx.consume_fuel(1); cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u16>() + size_of::<usize>(), ..Default::default() })?; return Ok(false);
            }
            let (record, bytes) = record.ok_or_else(|| ValueError::invariant("surface symbol record invalid"))?;
            let draw = kind == World3dSnapshotPageKind::Instance || (10..=14).contains(&record.flags);
            if draw && record.number_len < 14 { return Err(ValueError::invariant("surface symbol transform missing").into()); }
            let id_bytes = if draw { usize::from(record.strings[0].filter(|span| span.len != 0).ok_or_else(|| ValueError::invariant("surface symbol identity missing"))?.len) } else { 0 };
            let next_items = self.items.checked_add(1).ok_or_else(|| ValueError::invariant("surface item count overflow"))?;
            let next_bytes = self.bytes.checked_add(u32::try_from(bytes).map_err(|_| ValueError::invariant("surface bytes overflow"))?).ok_or_else(|| ValueError::invariant("surface bytes overflow"))?;
            let next_instances = self.symbol_instances.checked_add(u32::from(draw)).ok_or_else(|| ValueError::invariant("surface draw count overflow"))?;
            let next_draw_bytes = self.symbol_bytes.checked_add(u32::try_from(id_bytes).map_err(|_| ValueError::invariant("surface draw bytes overflow"))?).ok_or_else(|| ValueError::invariant("surface draw bytes overflow"))?;
            self.items = next_items; self.bytes = next_bytes; self.symbol_instances = next_instances; self.symbol_bytes = next_draw_bytes; self.item += 1;
            cx.consume_fuel(1); cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<usize>() + 4 * size_of::<u32>(), ..Default::default() })?; return Ok(false);
        }
        if self.phase == 2 {
            if self.solids == doc.solids.len() {
                let (kind, count) = semio_ui_scene::world3d_snapshot_with_page(self.source, 1, |page| (page.kind(), page.item_count())).map_err(|_| ValueError::invariant("surface solid page stale"))?;
                if kind != World3dSnapshotPageKind::Instance || count != self.solids { return Err(ValueError::invariant("surface solid page count changed").into()); }
                self.phase = 3; cx.consume_fuel(1); cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u8>(), ..Default::default() })?; return Ok(false);
            }
            let draw = self.order.draw_child(child, doc, self.solids).ok_or_else(|| ValueError::invariant("surface draw order missing"))?;
            let solid = doc.solids.get(draw.solid_index).ok_or_else(|| ValueError::invariant("surface solid missing"))?;
            let (count, target_bytes, matches) = semio_ui_scene::world3d_snapshot_with_page(self.source, 1, |page| {
                let Some(item) = page.item(self.solids) else { return (page.item_count(), 0, false) };
                let Some(target) = item.strings[0].and_then(|span| page.string(span)) else { return (page.item_count(), 0, false) };
                let mut index = 0; let mut matches = true;
                let valid = semio_os_kernel::wire::visit_scoped_identity_segments(target, |segment| { matches &= match index { 0 => segment == "solid", 1 => segment == solid.id.as_str(), _ => false }; index += 1; }).is_ok();
                (page.item_count(), target.len(), valid && matches && index == 2)
            }).map_err(|_| ValueError::invariant("surface solid page stale"))?;
            if count != doc.solids.len() || !matches { return Err(ValueError::invariant("surface solid page does not match mesh order").into()); }
            let bytes = u32::try_from(target_bytes.checked_add(draw.key.as_str().len()).ok_or_else(|| ValueError::invariant("surface solid bytes overflow"))?).map_err(|_| ValueError::invariant("surface solid bytes overflow"))?;
            let next_items = self.items.checked_add(2).ok_or_else(|| ValueError::invariant("surface item count overflow"))?;
            let next_bytes = self.bytes.checked_add(bytes).ok_or_else(|| ValueError::invariant("surface bytes overflow"))?;
            let next_solid_bytes = self.solid_bytes.checked_add(bytes).ok_or_else(|| ValueError::invariant("surface draw bytes overflow"))?;
            self.items = next_items; self.bytes = next_bytes; self.solid_bytes = next_solid_bytes; self.solids += 1;
            cx.consume_fuel(1); cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<usize>() + 3 * size_of::<u32>(), ..Default::default() })?; return Ok(false);
        }
        Err(ValueError::invariant("surface snapshot preflight phase invalid").into())
    }
}
