//! 📄️ Bounded transfer of one retained symbol page into a funded snapshot.
use super::*;

/// 📋️ Copies page records and their exact string spans without detaching source allocations.
pub struct Fem3dSymbolPageCopy {
    source: World3dSnapshotLease,
    page: u16,
    kind: World3dSnapshotPageKind,
    index: usize,
    field: usize,
    item: Option<World3dSnapshotItem>,
    spans: [Option<semio_ui_scene::World3dSnapshotSpan>; 4],
    phase: u8,
}
impl Fem3dSymbolPageCopy {
    pub fn new(source: World3dSnapshotLease, page: u16, kind: World3dSnapshotPageKind) -> Option<Self> {
        (page < source.page_count && matches!(kind, World3dSnapshotPageKind::Instance | World3dSnapshotPageKind::Status)).then_some(Self { source, page, kind, index: 0, field: 0, item: None, spans: [None; 4], phase: 0 })
    }
    pub fn advance(&mut self, work: &mut Fem3dFundedSnapshotWork, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        semio_ui_scene::world3d_snapshot_with_page(self.source, self.page, |_| ()).map_err(|_| ValueError::invariant("symbol source page stale"))?;
        match self.phase {
            0 => {
                let kind = semio_ui_scene::world3d_snapshot_with_page(self.source, self.page, |page| page.kind()).map_err(|_| ValueError::invariant("symbol source page stale"))?;
                if kind != self.kind { return Err(ValueError::invariant("symbol source page kind changed").into()); }
                let grant = cx.retained_grant();
                if grant.maximum_items < 2 || grant.maximum_copy_bytes < size_of::<Option<Fem3dFundedSnapshotPage>>() + size_of::<u8>() { return Ok(false); }
                if work.begin_page(self.kind, cx)? { self.phase = 1; cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u8>(), ..Default::default() })?; }
            }
            1 => {
                let grant = cx.retained_grant();
                if grant.maximum_items < 2 || grant.maximum_copy_bytes < size_of::<u8>() { return Ok(false); }
                if work.allocate_page(cx)? { self.phase = 2; cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u8>(), ..Default::default() })?; }
            }
            2 => {
                let (count, item) = semio_ui_scene::world3d_snapshot_with_page(self.source, self.page, |page| (page.item_count(), page.item(self.index).copied())).map_err(|_| ValueError::invariant("symbol source page stale"))?;
                let bytes = if self.index == count { size_of::<u8>() } else { size_of::<Option<World3dSnapshotItem>>() + size_of::<usize>() + size_of::<[Option<semio_ui_scene::World3dSnapshotSpan>; 4]>() + size_of::<u8>() };
                let grant = cx.retained_grant();
                if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
                if self.index == count { self.phase = 5; } else { self.item = Some(item.ok_or_else(|| ValueError::invariant("symbol source record missing"))?); self.field = 0; self.spans = [None; 4]; self.phase = 3; }
                cx.consume_fuel(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            }
            3 if self.field == 4 => {
                let grant = cx.retained_grant();
                if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < size_of::<u8>() { return Ok(false); }
                self.phase = 4;
                cx.consume_fuel(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u8>(), ..Default::default() })?;
            }
            3 => {
                let item = self.item.ok_or_else(|| ValueError::invariant("symbol source record absent"))?;
                if let Some(span) = item.strings[self.field] {
                    let copied = semio_ui_scene::world3d_snapshot_with_page(self.source, self.page, |page| {
                        let text = page.string(span).ok_or_else(|| ValueError::invariant("symbol source string missing"))?;
                        let grant = cx.retained_grant();
                        if grant.maximum_items < 2 || grant.maximum_copy_bytes < text.len() + size_of::<Option<semio_ui_scene::World3dSnapshotSpan>>() + size_of::<usize>() { return Ok(None); }
                        work.push_string(text, cx)
                    }).map_err(|_| ValueError::invariant("symbol source page stale"))??;
                    if let Some(span) = copied { self.spans[self.field] = Some(span); self.field += 1; cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<semio_ui_scene::World3dSnapshotSpan>>() + size_of::<usize>(), ..Default::default() })?; }
                } else {
                    let grant = cx.retained_grant();
                    if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < size_of::<usize>() { return Ok(false); }
                    self.field += 1;
                    cx.consume_fuel(1);
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<usize>(), ..Default::default() })?;
                }
            }
            4 => {
                let mut item = self.item.ok_or_else(|| ValueError::invariant("symbol source record absent"))?;
                item.strings = self.spans;
                let bytes = size_of::<Option<World3dSnapshotItem>>() + size_of::<usize>() + size_of::<u8>();
                let grant = cx.retained_grant();
                if grant.maximum_items < 2 || grant.maximum_copy_bytes < size_of::<World3dSnapshotItem>() + bytes { return Ok(false); }
                if work.push_item(item, cx)? { self.item = None; self.index += 1; self.phase = 2; cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; }
            }
            5 => {
                let grant = cx.retained_grant();
                if grant.maximum_items < 2 || grant.maximum_copy_bytes < size_of::<Option<Fem3dFundedSnapshotPage>>() + size_of::<u8>() { return Ok(false); }
                if work.finish_page(cx)? { self.phase = 6; cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<u8>(), ..Default::default() })?; }
            }
            6 => return Ok(true),
            _ => return Err(ValueError::invariant("symbol copy phase invalid").into()),
        }
        Ok(false)
    }
}

/// 🧭️ Copies the retained symbol, field and label pages in their published order.
pub struct Fem3dSymbolPagesCopy {
    source: World3dSnapshotLease,
    next: u16,
    active: Option<Fem3dSymbolPageCopy>,
}
impl Fem3dSymbolPagesCopy {
    pub fn new(source: World3dSnapshotLease) -> Option<Self> {
        (source.page_count >= 21).then_some(Self { source, next: 2, active: None })
    }
    pub fn advance(&mut self, work: &mut Fem3dFundedSnapshotWork, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        let probe = if self.next == 21 { 20 } else { self.next };
        semio_ui_scene::world3d_snapshot_with_page(self.source, probe, |_| ()).map_err(|_| ValueError::invariant("symbol source page stale"))?;
        if self.next == 21 { return Ok(true); }
        if let Some(active) = self.active.as_mut() {
            if active.phase != 6 { active.advance(work, cx)?; return Ok(false); }
            let bytes = size_of::<Option<Fem3dSymbolPageCopy>>() + size_of::<u16>();
            let grant = cx.retained_grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
            self.active = None;
            self.next += 1;
            cx.consume_fuel(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            return Ok(false);
        }
        let bytes = size_of::<Option<Fem3dSymbolPageCopy>>();
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
        let kind = if self.next <= 9 { World3dSnapshotPageKind::Instance } else { World3dSnapshotPageKind::Status };
        self.active = Some(Fem3dSymbolPageCopy::new(self.source, self.next, kind).ok_or_else(|| ValueError::invariant("symbol source page missing"))?);
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        Ok(false)
    }
}
