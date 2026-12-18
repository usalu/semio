//! 🎞️ Exact deterministic pairing between retained solid meshes and draw records.
use super::*;

/// 📄️ Existing symbol and field lanes in their published order, after the symbol header.
pub const FEM3D_SYMBOL_PAGE_ORDER: [usize; 18] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19];

/// 🌐️ Surface vertices are already in world space.
pub const FEM3D_SURFACE_IDENTITY_TRANSFORM: [f64; 10] = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];

/// 🗝️ A bounded ASCII mesh key shared by resource donation and draw publication.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fem3dSurfaceKey { bytes: [u8; 32], len: u8 }
impl Fem3dSurfaceKey {
    pub fn from_mesh_index(index: usize) -> Option<Self> {
        if index >= MAXIMUM_REGIONS { return None; }
        let mut bytes = [0; 32];
        let prefix = b"fem3d.surface.";
        bytes[..prefix.len()].copy_from_slice(prefix);
        let mut digits = [0u8; 20];
        let mut value = index;
        let mut used = 0;
        loop { digits[used] = b'0' + (value % 10) as u8; used += 1; value /= 10; if value == 0 { break; } }
        for offset in 0..used { bytes[prefix.len() + offset] = digits[used - 1 - offset]; }
        Some(Self { bytes, len: (prefix.len() + used) as u8 })
    }
    pub fn as_str(&self) -> &str { std::str::from_utf8(&self.bytes[..usize::from(self.len)]).expect("ASCII surface key") }
}

/// 📍️ One mesh resource and its exact authored solid in deterministic draw order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fem3dSurfaceDraw { pub mesh_index: usize, pub solid_index: usize, pub ordinal: u32, pub key: Fem3dSurfaceKey }
impl Fem3dSurfaceDraw {
    pub fn resource_identity(self, base: semio_ui_scene::math::Mesh3dResourceIdentity) -> semio_ui_scene::math::Mesh3dResourceIdentity {
        semio_ui_scene::math::Mesh3dResourceIdentity { source_slot: self.mesh_index, ..base }
    }
}

/// 🧮️ Sorts retained meshes by authored solid ID with one bounded comparison per turn.
pub struct Fem3dSurfaceDrawOrder {
    source: (usize, usize), count: usize, order: [usize; MAXIMUM_REGIONS], len: usize, next: usize, scan: usize, insertion: usize, sorting: bool,
}
impl Fem3dSurfaceDrawOrder {
    pub fn matches_child(&self, child: &Fem3dNumericalChild, doc: &Fem3dSnapshot) -> bool {
        self.source == (child as *const Fem3dNumericalChild as usize, doc as *const Fem3dSnapshot as usize) && self.count == child.surface_solid_count() && self.count == doc.solids.len()
    }
    pub fn from_child(child: &Fem3dNumericalChild, doc: &Fem3dSnapshot) -> Option<Self> {
        let count = child.surface_solid_count();
        if count != doc.solids.len() { return None; }
        Self::new((child as *const Fem3dNumericalChild as usize, doc as *const Fem3dSnapshot as usize), count)
    }
    pub fn advance_child(&mut self, child: &Fem3dNumericalChild, doc: &Fem3dSnapshot, cx: &mut StepContext<'_>) -> Result<Fem3dSurfaceAdvance, semio_framework_job::OriginalTurnFailure> {
        let source = (child as *const Fem3dNumericalChild as usize, doc as *const Fem3dSnapshot as usize);
        self.advance(source, child.surface_solid_count(), |index| { let solid = child.surface_solid_source_index(index)?; Some((solid, doc.solids.get(solid)?.id.as_str())) }, cx)
    }
    pub fn draw_child(&self, child: &Fem3dNumericalChild, doc: &Fem3dSnapshot, ordinal: usize) -> Option<Fem3dSurfaceDraw> {
        let source = (child as *const Fem3dNumericalChild as usize, doc as *const Fem3dSnapshot as usize);
        self.draw(source, ordinal, |index| { let solid = child.surface_solid_source_index(index)?; Some((solid, doc.solids.get(solid)?.id.as_str())) })
    }
    pub fn new(source: (usize, usize), count: usize) -> Option<Self> {
        (source.0 != 0 && source.1 != 0 && count <= MAXIMUM_REGIONS).then_some(Self { source, count, order: [0; MAXIMUM_REGIONS], len: 0, next: 0, scan: 0, insertion: 0, sorting: false })
    }
    pub fn advance<'a>(&mut self, source: (usize, usize), count: usize, mut lookup: impl FnMut(usize) -> Option<(usize, &'a str)>, cx: &mut StepContext<'_>) -> Result<Fem3dSurfaceAdvance, semio_framework_job::OriginalTurnFailure> {
        if source != self.source || count != self.count { return Err(ValueError::invariant("surface draw source changed").into()); }
        if cx.is_cancelled() { return Ok(Fem3dSurfaceAdvance::Cancelled); }
        if cx.should_yield() { return Ok(Fem3dSurfaceAdvance::Pending); }
        if self.next == count { return Ok(Fem3dSurfaceAdvance::Done); }
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < 3 * size_of::<usize>() + size_of::<bool>() { return Ok(Fem3dSurfaceAdvance::Pending); }
        let read = |lookup: &mut dyn FnMut(usize) -> Option<(usize, &'a str)>, index| -> Result<(usize, &'a str), ValueError> {
            let (solid, id) = lookup(index).ok_or_else(|| ValueError::invariant("surface draw source missing"))?;
            if solid >= count || id.is_empty() || id.len() > WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY { return Err(ValueError::invariant("surface draw source invalid")); }
            Ok((solid, id))
        };
        let bytes;
        if !self.sorting && self.scan < self.len {
            let (candidate, _) = read(&mut lookup, self.next)?;
            let (previous, _) = read(&mut lookup, self.order[self.scan])?;
            if candidate == previous { return Err(ValueError::invariant("surface draw source duplicated").into()); }
            self.scan += 1; bytes = size_of::<usize>();
        } else if !self.sorting {
            read(&mut lookup, self.next)?;
            self.order[self.len] = self.next; self.insertion = self.len; self.len += 1; self.sorting = true; bytes = 3 * size_of::<usize>() + size_of::<bool>();
        } else if self.insertion != 0 {
            let (_, left) = read(&mut lookup, self.order[self.insertion - 1])?;
            let (_, right) = read(&mut lookup, self.order[self.insertion])?;
            if left == right { return Err(ValueError::invariant("surface draw solid identity duplicated").into()); }
            if left > right { self.order.swap(self.insertion - 1, self.insertion); self.insertion -= 1; bytes = 3 * size_of::<usize>(); }
            else { self.next += 1; self.scan = 0; self.sorting = false; bytes = 2 * size_of::<usize>() + size_of::<bool>(); }
        } else { self.next += 1; self.scan = 0; self.sorting = false; bytes = 2 * size_of::<usize>() + size_of::<bool>(); }
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        Ok(Fem3dSurfaceAdvance::Progress)
    }
    pub fn draw<'a>(&self, source: (usize, usize), ordinal: usize, mut lookup: impl FnMut(usize) -> Option<(usize, &'a str)>) -> Option<Fem3dSurfaceDraw> {
        if source != self.source || self.next != self.count || ordinal >= self.len { return None; }
        let mesh_index = self.order[ordinal];
        let (solid_index, _) = lookup(mesh_index)?;
        Some(Fem3dSurfaceDraw { mesh_index, solid_index, ordinal: u32::try_from(ordinal + 1).ok()?, key: Fem3dSurfaceKey::from_mesh_index(mesh_index)? })
    }
}

/// 📄️ Emits an interleaved mesh header and world-space instance for one owned solid resource.
pub struct Fem3dSurfaceDrawPage {
    draw: Fem3dSurfaceDraw,
    base: semio_ui_scene::math::Mesh3dResourceIdentity,
    totals: (u32, u32, u32),
    phase: u8,
    span: Option<semio_ui_scene::World3dSnapshotSpan>,
}
impl Fem3dSurfaceDrawPage {
    pub fn new(draw: Fem3dSurfaceDraw, base: semio_ui_scene::math::Mesh3dResourceIdentity, total_draws: u32, total_instances: u32, total_bytes: u32) -> Option<Self> {
        (draw.ordinal != 0 && draw.ordinal < total_draws && total_instances != 0).then_some(Self { draw, base, totals: (total_draws, total_instances, total_bytes), phase: 0, span: None })
    }
    pub fn advance(&mut self, work: &mut Fem3dFundedSnapshotWork, order: &Fem3dSurfaceDrawOrder, child: &Fem3dNumericalChild, doc: &Fem3dSnapshot, resource: &semio_ui_scene::math::Mesh3dResourceOwner, target: &str, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.base.operation != cx.operation().0 || self.base.generation != cx.generation().0 || !resource.is_available() || resource.identity() != self.draw.resource_identity(self.base) || order.draw_child(child, doc, self.draw.ordinal as usize - 1) != Some(self.draw) { return Err(ValueError::invariant("surface draw resource changed").into()); }
        let solid = doc.solids.get(self.draw.solid_index).ok_or_else(|| ValueError::invariant("surface draw solid missing"))?;
        let mut segments = 0;
        let mut matches = true;
        semio_os_kernel::wire::visit_scoped_identity_segments(target, |segment| { matches &= match segments { 0 => segment == "solid", 1 => segment == solid.id.as_str(), _ => false }; segments += 1; }).map_err(|_| ValueError::invariant("surface draw target invalid"))?;
        if !matches || segments != 2 || target.len() > WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY { return Err(ValueError::invariant("surface draw target changed").into()); }
        let own_bytes = u32::try_from(self.draw.key.as_str().len().checked_add(target.len()).ok_or_else(|| ValueError::invariant("surface draw bytes overflow"))?).map_err(|_| ValueError::invariant("surface draw bytes overflow"))?;
        match self.phase {
            0 => { if work.begin_page(World3dSnapshotPageKind::Mesh, cx)? { self.phase = 1; } }
            1 => { if work.allocate_page(cx)? { self.phase = 2; } }
            2 => { if let Some(span) = work.push_string(self.draw.key.as_str(), cx)? { self.span = Some(span); self.phase = 3; } }
            3 => {
                let header = World3dSnapshotItem::draw_header(self.span.ok_or_else(|| ValueError::invariant("surface draw key missing"))?, 1, own_bytes, self.draw.ordinal, self.totals.0, self.totals.1, self.totals.2).map_err(|_| ValueError::invariant("surface draw header invalid"))?;
                if work.push_item(header, cx)? { self.span = None; self.phase = 4; }
            }
            4 => { if work.finish_page(cx)? { self.phase = 5; } }
            5 => { if work.begin_page(World3dSnapshotPageKind::Instance, cx)? { self.phase = 6; } }
            6 => { if work.allocate_page(cx)? { self.phase = 7; } }
            7 => { if let Some(span) = work.push_string(target, cx)? { self.span = Some(span); self.phase = 8; } }
            8 => {
                let mut item = World3dSnapshotItem::default();
                item.strings[0] = self.span;
                item.numbers[..10].copy_from_slice(&FEM3D_SURFACE_IDENTITY_TRANSFORM);
                item.numbers[10..14].copy_from_slice(&[0.35, 0.75, 0.95, 1.0]);
                item.number_len = 14; item.flags = 1;
                if work.push_item(item, cx)? { self.span = None; self.phase = 9; }
            }
            9 => { if work.finish_page(cx)? { self.phase = 10; } }
            10 => return Ok(true),
            _ => return Err(ValueError::invariant("surface draw phase invalid").into()),
        }
        Ok(false)
    }
}
