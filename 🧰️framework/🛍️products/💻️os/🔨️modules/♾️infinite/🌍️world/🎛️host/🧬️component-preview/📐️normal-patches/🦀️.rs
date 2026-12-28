//! 📐️ Paid sparse component-preview adjacency and absolute motion patches.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_os_infinite_world_bridge::WorldComponentPreviewMotion;
use ui_scene::math::{Mat4, Mesh3dFault, Mesh3dLease, Vec3};

const PAGE: usize = 64;

#[derive(Clone, Copy, Default)]
struct Vertex { source: u32, rest: [f32; 3], normal: [f32; 3], position: [f32; 3], sum: [f32; 3], selected: bool, affected: bool, incident: bool }

type Directory<T> = [Option<Box<[T; PAGE]>>; PAGE];
struct Pages<T: Copy + Default> { directories: Vec<Box<Directory<T>>>, count: usize, maximum: usize, reserved: bool }
impl<T: Copy + Default> Pages<T> {
    fn new(maximum: usize) -> Self { Self { directories: Vec::new(), count: 0, maximum, reserved: false } }
    fn reserve(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.reserved { return Ok(None); }
        let groups = self.maximum.div_ceil(PAGE * PAGE);
        let bytes = groups.checked_mul(std::mem::size_of::<Box<Directory<T>>>()).ok_or_else(|| ValueError::invariant("preview directory capacity overflow"))?;
        let demand = RetirementDemand { capacity_bytes: bytes, depth: 1, ..Default::default() };
        if !pay(effect, demand)? { return Ok(Some(RetainedCloneProgress::default())); }
        if bytes != 0 {
            if effect.actual().is_some() { return Err(ValueError::invariant("preview allocation marker occupied")); }
            *effect.actual() = Some(0);
        }
        self.directories.try_reserve_exact(groups).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "preview directory reservation failed"))?;
        let actual = self.directories.capacity() * std::mem::size_of::<Box<Directory<T>>>();
        if bytes != 0 { *effect.actual() = Some(actual); }
        self.reserved = true;
        let progress = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: actual, ..Default::default() };
        if actual > effect.grant().maximum_capacity_bytes { return Err(ValueError::invariant("preview allocator exceeded capacity grant").with_retained_progress(progress)); }
        Ok(Some(progress))
    }
    fn extend(&mut self, items: &[T], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.count >= self.maximum || items.is_empty() { return Err(ValueError::invariant("preview page capacity exceeded")); }
        let group = self.count / (PAGE * PAGE);let page = (self.count / PAGE) % PAGE;
        if group == self.directories.len() {
            let bytes = std::mem::size_of::<Directory<T>>();
            if !pay(effect, RetirementDemand { capacity_bytes: bytes, depth: 1, ..Default::default() })? { return Ok(RetainedCloneProgress::default()); }
            self.directories.push(allocate(std::array::from_fn(|_| None), effect)?);
            return Ok(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: bytes, ..Default::default() });
        }
        if self.directories[group][page].is_none() {
            let bytes = std::mem::size_of::<[T; PAGE]>();
            if !pay(effect, RetirementDemand { capacity_bytes: bytes, depth: 1, ..Default::default() })? { return Ok(RetainedCloneProgress::default()); }
            self.directories[group][page] = Some(allocate([T::default(); PAGE], effect)?);
            return Ok(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: bytes, ..Default::default() });
        }
        let item_bytes = std::mem::size_of::<T>();
        let count = items.len().min(PAGE - self.count % PAGE).min(self.maximum - self.count).min(effect.grant().maximum_copy_bytes / item_bytes);
        if count == 0 { return Ok(RetainedCloneProgress::default()); }
        let bytes = count * item_bytes;
        if !pay(effect, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() })? { return Ok(RetainedCloneProgress::default()); }
        let offset = self.count % PAGE;
        self.directories[group][page].as_mut().unwrap()[offset..offset + count].copy_from_slice(&items[..count]);
        self.count += count;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })
    }
    fn get(&self, index: usize) -> Option<&T> {
        if index >= self.count { return None; }
        self.directories.get(index / (PAGE * PAGE))?.get((index / PAGE) % PAGE)?.as_ref()?.get(index % PAGE)
    }
    fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index >= self.count { return None; }
        self.directories.get_mut(index / (PAGE * PAGE))?.get_mut((index / PAGE) % PAGE)?.as_mut()?.get_mut(index % PAGE)
    }
    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if let Some(directory) = self.directories.last_mut() {
            if let Some(page) = directory.iter().rposition(Option::is_some) {
                let bytes = std::mem::size_of::<[T; PAGE]>();
                if !pay(effect, RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() })? { return Ok(RetainedCloneProgress::default()); }
                drop(directory[page].take());self.count = self.count.min(((self.directories.len() - 1) * PAGE + page) * PAGE);
                return Ok(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() });
            }
            let bytes = std::mem::size_of::<Directory<T>>();
            if !pay(effect, RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() })? { return Ok(RetainedCloneProgress::default()); }
            drop(self.directories.pop());
            return Ok(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() });
        }
        let bytes = self.directories.capacity() * std::mem::size_of::<Box<Directory<T>>>();
        if !pay(effect, RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() })? { return Ok(RetainedCloneProgress::default()); }
        self.directories = Vec::new();self.reserved = false;
        Ok(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() })
    }
    fn capacity_demand(&self) -> usize {
        if !self.reserved { return self.maximum.div_ceil(PAGE * PAGE).saturating_mul(std::mem::size_of::<Box<Directory<T>>>()); }
        let group = self.count / (PAGE * PAGE);let page = (self.count / PAGE) % PAGE;
        if group == self.directories.len() { std::mem::size_of::<Directory<T>>() } else if self.directories[group][page].is_none() { std::mem::size_of::<[T; PAGE]>() } else { 0 }
    }
    fn release_demand(&self) -> usize {
        if let Some(directory) = self.directories.last() { if directory.iter().any(Option::is_some) { std::mem::size_of::<[T; PAGE]>() } else { std::mem::size_of::<Directory<T>>() } } else { self.directories.capacity() * std::mem::size_of::<Box<Directory<T>>>() }
    }
    fn empty(&self) -> bool { self.directories.is_empty() && self.directories.capacity() == 0 }
}
impl<T: Copy + Default> Drop for Pages<T> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.empty(), "component preview pages require funded retirement"); }
}

fn pay(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
    if (demand.capacity_bytes != 0 || demand.release_bytes != 0) && effect.actual().is_some() { return Err(ValueError::invariant("preview physical action has an occupied allocation marker")); }
    if effect.performed_work() != 0 { return effect.funds(demand, 0); }
    if !effect.funds(demand, 1)? { return Ok(false); }
    if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview page exceeded original work")); }
    Ok(true)
}

fn record_extra(effect: &mut RetainedAllocationEffect<'_>, index: usize) -> Result<(), ValueError> {
    if index != 0 && !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview scan exceeded original work")); }
    Ok(())
}

fn allocate<T>(value: T, effect: &mut RetainedAllocationEffect<'_>) -> Result<Box<T>, ValueError> {
    if effect.actual().is_some() { return Err(ValueError::invariant("preview allocation marker occupied")); }
    let layout = std::alloc::Layout::new::<T>();
    *effect.actual() = Some(0);
    let pointer = std::ptr::NonNull::new(unsafe { std::alloc::alloc(layout) }.cast::<T>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::AllocationFailed, "preview page allocation failed"))?;
    *effect.actual() = Some(layout.size());
    unsafe { pointer.as_ptr().write(value); Ok(Box::from_raw(pointer.as_ptr())) }
}

/// ⚠️ Preserves either a mesh fault or the original allocation-effect refusal.
#[derive(Debug)]
pub enum WorldComponentPreviewMeshError { Mesh(Mesh3dFault), Funding(ValueError) }
impl From<Mesh3dFault> for WorldComponentPreviewMeshError { fn from(value: Mesh3dFault) -> Self { Self::Mesh(value) } }
impl From<ValueError> for WorldComponentPreviewMeshError { fn from(value: ValueError) -> Self { Self::Funding(value) } }

/// 🧾️ A sorted packed render-vertex position and normal patch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldComponentPreviewPatch { pub vertex: u32, pub position: [f32; 3], pub normal: [f32; 3] }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { ReserveVertices, Vertices, MarkFaces, ReserveAffected, Affected, ReserveFaces, Faces, Ready, SampleVertices, SampleFaces, SamplePatches, SampleReady, Closing }

/// 🧬️ A retained, bounded component mesh preparation and absolute-motion sampler.
pub struct WorldComponentPreviewMesh {
    lease: Mesh3dLease, selection_revision: u64, sample_revision: u64,
    vertices: Pages<Vertex>, affected: Pages<u32>, faces: Pages<[u32; 3]>,
    vertex_total: u32, triangle_total: u32, cursor: usize, phase: Phase,
    model: Mat4, inverse: Mat4, rest_bounds: ([f32; 3], [f32; 3]), bounds: ([f32; 3], [f32; 3]),
}

/// 🪜️ Reports one preparation, sampling or retirement turn.
pub struct WorldComponentPreviewMeshStep { pub complete: bool, pub advanced: bool, pub work: u64, pub progress: RetainedCloneProgress }

impl WorldComponentPreviewMesh {
    /// 📥️ Starts preparation from the original render-mesh lease.
    pub fn new(lease: Mesh3dLease, selection_revision: u64) -> Result<Self, Mesh3dFault> {
        let schema = lease.schema()?;
        if schema.vertex_ids != schema.vertices || schema.indices % 3 != 0 { return Err(Mesh3dFault::Schema); }
        let rest_bounds = lease.aabb()?;
        Ok(Self { lease, selection_revision, sample_revision: 0, vertices: Pages::new(schema.vertices as usize), affected: Pages::new(schema.vertices as usize), faces: Pages::new((schema.indices / 3) as usize), vertex_total: schema.vertices, triangle_total: schema.indices / 3, cursor: 0, phase: Phase::ReserveVertices, model: Mat4::identity(), inverse: Mat4::identity(), rest_bounds, bounds: rest_bounds })
    }

    /// 🪜️ Builds selected vertices, their adjacent vertices and every incident triangle.
    pub fn prepare_step(&mut self, mask: &[u32], selection_revision: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<WorldComponentPreviewMeshStep, WorldComponentPreviewMeshError> {
        if self.selection_revision != selection_revision { return Err(Mesh3dFault::Stale.into()); }
        if matches!(self.phase, Phase::Ready | Phase::SampleReady) { return Ok(WorldComponentPreviewMeshStep { complete: true, advanced: false, work: 0, progress: RetainedCloneProgress::default() }); }
        if !pay(effect, RetirementDemand { depth: 1, ..Default::default() })? { return Ok(WorldComponentPreviewMeshStep { complete: false, advanced: false, work: 0, progress: RetainedCloneProgress::default() }); }
        let grant = effect.grant();
        let mut progress = RetainedCloneProgress::default();let mut work = 0u64;
        let before_phase = self.phase;let before_cursor = self.cursor;
        match self.phase {
            Phase::ReserveVertices => { if let Some(p) = self.vertices.reserve(effect)? { progress = p; if self.vertices.reserved { self.phase = Phase::Vertices; } } }
            Phase::Vertices => {
                if self.cursor == self.vertex_total as usize { self.cursor = 0;self.phase = Phase::MarkFaces; } else if grant.maximum_items > 0 && grant.maximum_depth > 0 {
                    if self.vertices.capacity_demand() > 0 { progress = self.vertices.extend(&[Vertex::default()], effect)?; } else {
                        let count = PAGE.min(self.vertex_total as usize - self.cursor).min(PAGE - self.vertices.count % PAGE).min(grant.maximum_copy_bytes / std::mem::size_of::<Vertex>()).min(effect.remaining_work_units()?.saturating_add(1).min(PAGE as u64) as usize);
                        let mut batch = [Vertex::default(); PAGE];
                        for (offset, vertex) in batch.iter_mut().take(count).enumerate() {
                            record_extra(effect, offset)?;
                            let original = self.lease.vertex_with_source((self.cursor + offset) as u32)?;
                            let selected = mask.binary_search(&original.source_id).is_ok();
                            *vertex = Vertex { source: original.source_id, rest: original.position, normal: original.normal, position: original.position, selected, affected: selected, ..Default::default() };
                        }
                        if count > 0 { let before = self.vertices.count;progress = self.vertices.extend(&batch[..count], effect)?;let copied = self.vertices.count - before;self.cursor += copied;work = copied as u64; }
                    }
                }
            }
            Phase::MarkFaces => {
                if self.cursor == self.triangle_total as usize { self.cursor = 0;self.phase = Phase::ReserveAffected; } else {
                    let count = PAGE.min(self.triangle_total as usize - self.cursor).min(effect.remaining_work_units()?.saturating_add(1).min(PAGE as u64) as usize);let mut batch = [[0u32; 3]; PAGE];
                    for (offset, corners) in batch.iter_mut().take(count).enumerate() { record_extra(effect, offset)?; *corners = self.triangle(self.cursor + offset)?; }
                    for corners in batch.iter().take(count) {
                        if corners.iter().any(|i| self.vertices.get(*i as usize).is_some_and(|vertex| vertex.selected)) {
                            for corner in corners { self.vertices.get_mut(*corner as usize).ok_or(Mesh3dFault::Schema)?.affected = true; }
                        }
                    }
                    self.cursor += count;work = count as u64;
                }
            }
            Phase::ReserveAffected => { if let Some(p) = self.affected.reserve(effect)? { progress = p;if self.affected.reserved { self.phase = Phase::Affected; } } }
            Phase::Affected => {
                if self.cursor == self.vertex_total as usize { self.cursor = 0;self.phase = Phase::ReserveFaces; } else {
                    let limit = (PAGE - self.affected.count % PAGE).min((grant.maximum_copy_bytes / std::mem::size_of::<u32>()).max(1));
                    let mut batch = [0u32; PAGE];let mut count = 0;let mut scanned = 0;
                    let work_limit = effect.remaining_work_units()?.saturating_add(1).min(PAGE as u64) as usize;
                    while scanned < work_limit && self.cursor + scanned < self.vertex_total as usize {
                        record_extra(effect, scanned)?;
                        let index = self.cursor + scanned;scanned += 1;
                        if self.vertices.get(index).unwrap().affected { batch[count] = index as u32;count += 1;if count == limit { break; } }
                    }
                    if count == 0 { self.cursor += scanned;work = scanned as u64; } else {
                        let before = self.affected.count;progress = self.affected.extend(&batch[..count], effect)?;
                        if self.affected.count - before == count { self.cursor += scanned;work = scanned as u64; }
                    }
                }
            }
            Phase::ReserveFaces => { if let Some(p) = self.faces.reserve(effect)? { progress = p;if self.faces.reserved { self.phase = Phase::Faces; } } }
            Phase::Faces => {
                if self.cursor == self.triangle_total as usize { self.cursor = 0;self.phase = Phase::Ready; } else {
                    let limit = (PAGE - self.faces.count % PAGE).min((grant.maximum_copy_bytes / std::mem::size_of::<[u32; 3]>()).max(1));
                    let mut batch = [[0u32; 3]; PAGE];let mut count = 0;let mut scanned = 0;
                    let work_limit = effect.remaining_work_units()?.saturating_add(1).min(PAGE as u64) as usize;
                    while scanned < work_limit && self.cursor + scanned < self.triangle_total as usize {
                        record_extra(effect, scanned)?;
                        let corners = self.triangle(self.cursor + scanned)?;scanned += 1;
                        if corners.iter().any(|i| self.vertices.get(*i as usize).is_some_and(|vertex| vertex.affected)) { batch[count] = corners;count += 1;if count == limit { break; } }
                    }
                    if count == 0 { self.cursor += scanned;work = scanned as u64; } else {
                        let before = self.faces.count;progress = self.faces.extend(&batch[..count], effect)?;
                        if self.faces.count - before == count { self.cursor += scanned;work = scanned as u64; }
                    }
                }
            }
            Phase::Ready | Phase::SampleReady => return Ok(WorldComponentPreviewMeshStep { complete: true, advanced: false, work: 0, progress }),
            _ => return Err(Mesh3dFault::Order.into()),
        }
        Ok(WorldComponentPreviewMeshStep { complete: self.phase == Phase::Ready, advanced: progress.copied_items != 0 || self.phase != before_phase || self.cursor != before_cursor, work, progress })
    }

    fn triangle(&self, index: usize) -> Result<[u32; 3], Mesh3dFault> {
        let index = u32::try_from(index).map_err(|_| Mesh3dFault::ItemCapacity)?;
        let corners = self.lease.triangle_indices(index)?;
        if corners.iter().any(|corner| *corner >= self.vertex_total) { return Err(Mesh3dFault::Schema); }
        Ok(corners)
    }

    /// ✅️ Whether adjacency is retained and a motion sample may begin.
    pub fn ready(&self) -> bool { matches!(self.phase, Phase::Ready | Phase::SampleReady) }

    /// 📊️ Returns monotone prepared and total source vertex/triangle visits.
    pub fn preparation_progress(&self) -> (u64, u64) {
        let vertices = u64::from(self.vertex_total);let triangles = u64::from(self.triangle_total);
        let total = 2 * vertices + 2 * triangles;
        let done = match self.phase {
            Phase::ReserveVertices => 0,
            Phase::Vertices => self.cursor as u64,
            Phase::MarkFaces => vertices + self.cursor as u64,
            Phase::ReserveAffected => vertices + triangles,
            Phase::Affected => vertices + triangles + self.cursor as u64,
            Phase::ReserveFaces => 2 * vertices + triangles,
            Phase::Faces => 2 * vertices + triangles + self.cursor as u64,
            _ => total,
        };
        if total == 0 { (u64::from(done == total && self.ready()), 1) } else { (done, total) }
    }

    /// 🧮️ Upper bound for the next preparation turn's retained allocation.
    pub fn preparation_capacity_demand(&self) -> usize {
        match self.phase {
            Phase::ReserveVertices | Phase::Vertices => self.vertices.capacity_demand(),
            Phase::ReserveAffected | Phase::Affected => self.affected.capacity_demand(),
            Phase::ReserveFaces | Phase::Faces => self.faces.capacity_demand(),
            _ => 0,
        }
    }

    /// ♻️ Physical release bytes required by the next retirement turn.
    pub fn release_byte_demand(&self) -> usize {
        if !self.faces.empty() { self.faces.release_demand() } else if !self.affected.empty() { self.affected.release_demand() } else if !self.vertices.empty() { self.vertices.release_demand() } else { 0 }
    }

    /// 🎬️ Starts an absolute sample against the unchanged source positions.
    pub fn begin_sample(&mut self, sample_revision: u64, model: Mat4) -> Result<(), Mesh3dFault> {
        if !matches!(self.phase, Phase::Ready | Phase::SampleVertices | Phase::SampleFaces | Phase::SamplePatches | Phase::SampleReady) { return Err(Mesh3dFault::Order); }
        self.sample_revision = sample_revision;self.model = model;self.inverse = model.inverse();self.bounds = self.rest_bounds;self.cursor = 0;self.phase = Phase::SampleVertices;Ok(())
    }

    /// 📍️ Applies one bounded sample turn using the same motion and revision throughout.
    pub fn sample_step(&mut self, motion: WorldComponentPreviewMotion<'_>, sample_revision: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<WorldComponentPreviewMeshStep, WorldComponentPreviewMeshError> {
        if self.sample_revision != sample_revision { return Err(Mesh3dFault::Stale.into()); }
        if self.phase == Phase::SampleReady { return Ok(WorldComponentPreviewMeshStep { complete: true, advanced: false, work: 0, progress: RetainedCloneProgress::default() }); }
        if !pay(effect, RetirementDemand { depth: 1, ..Default::default() })? { return Ok(WorldComponentPreviewMeshStep { complete: false, advanced: false, work: 0, progress: RetainedCloneProgress::default() }); }
        let progress = RetainedCloneProgress::default();
        let before_phase = self.phase;let before_cursor = self.cursor;
        match self.phase {
            Phase::SampleVertices => {
                if self.cursor == self.affected.count { self.cursor = 0;self.phase = Phase::SampleFaces; } else {
                    let index = *self.affected.get(self.cursor).unwrap() as usize;let vertex = self.vertices.get_mut(index).unwrap();
                    vertex.sum = [0.0; 3];vertex.incident = false;vertex.position = vertex.rest;
                    if vertex.selected {
                        let world = self.model.transform_point(Vec3::new(vertex.rest[0], vertex.rest[1], vertex.rest[2]));
                        let local = self.inverse.transform_point(motion.point(vertex.source, world));vertex.position = [local.x, local.y, local.z];
                        if vertex.position.iter().any(|x| !x.is_finite()) { return Err(Mesh3dFault::Schema.into()); }
                        for axis in 0..3 { self.bounds.0[axis] = self.bounds.0[axis].min(vertex.position[axis]);self.bounds.1[axis] = self.bounds.1[axis].max(vertex.position[axis]); }
                    }
                    self.cursor += 1;
                }
            }
            Phase::SampleFaces => {
                if self.cursor == self.faces.count { self.cursor = 0;self.phase = Phase::SamplePatches; } else {
                    let corners = *self.faces.get(self.cursor).unwrap();
                    let p = corners.map(|index| self.vertices.get(index as usize).unwrap().position);
                    let a = [p[1][0]-p[0][0],p[1][1]-p[0][1],p[1][2]-p[0][2]];let b = [p[2][0]-p[0][0],p[2][1]-p[0][1],p[2][2]-p[0][2]];
                    let n = [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
                    for index in corners { let vertex = self.vertices.get_mut(index as usize).unwrap();if vertex.affected { for axis in 0..3 { vertex.sum[axis] += n[axis]; }vertex.incident = true; } }
                    self.cursor += 1;
                }
            }
            Phase::SamplePatches => {
                if self.cursor == self.affected.count { self.cursor = 0;self.phase = Phase::SampleReady; } else {
                    let index = *self.affected.get(self.cursor).unwrap() as usize;let vertex = self.vertices.get_mut(index).unwrap();
                    if vertex.incident { let [x,y,z] = vertex.sum;let length = (x*x+y*y+z*z).sqrt();vertex.normal = if length > 0.0 { [x/length,y/length,z/length] } else { [0.0; 3] }; }
                    self.cursor += 1;
                }
            }
            Phase::SampleReady => return Ok(WorldComponentPreviewMeshStep { complete: true, advanced: false, work: 0, progress }),
            _ => return Err(Mesh3dFault::Order.into()),
        }
        Ok(WorldComponentPreviewMeshStep { complete: self.phase == Phase::SampleReady, advanced: self.phase != before_phase || self.cursor != before_cursor, work: u64::from(self.phase != before_phase || self.cursor != before_cursor), progress })
    }

    /// 📊️ Counts completed sparse operations within the current absolute sample.
    pub fn sample_progress(&self) -> Option<(u64, u64)> {
        let vertices = self.affected.count as u64;
        let faces = self.faces.count as u64;
        let cursor = self.cursor as u64;
        let completed = match self.phase {
            Phase::SampleVertices => cursor,
            Phase::SampleFaces => vertices + cursor,
            Phase::SamplePatches => vertices + faces + cursor,
            _ => return None,
        };
        Some((completed, vertices * 2 + faces))
    }

    /// 🪪️ Returns the revision only while its complete patch rows remain readable.
    pub fn ready_revision(&self) -> Option<u64> { (self.phase == Phase::SampleReady).then_some(self.sample_revision) }

    /// 🔢️ The number of sorted patch rows in a complete sample.
    pub fn patch_count(&self) -> Option<usize> { (self.phase == Phase::SampleReady).then_some(self.affected.count) }

    /// 📦️ Reads one sorted patch row without allocating.
    pub fn patch(&self, index: usize) -> Option<WorldComponentPreviewPatch> {
        if self.phase != Phase::SampleReady { return None; }
        let vertex = *self.affected.get(index)?;let value = self.vertices.get(vertex as usize)?;
        Some(WorldComponentPreviewPatch { vertex, position: value.position, normal: value.normal })
    }

    /// 📐️ Conservative local bounds include the rest mesh and every selected moved position.
    pub fn bounds(&self) -> Option<([f32; 3], [f32; 3])> { (self.phase == Phase::SampleReady).then_some(self.bounds) }

    /// ♻️ Releases at most one retained page or pointer table per turn.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<WorldComponentPreviewMeshStep, ValueError> {
        self.phase = Phase::Closing;
        let progress = if !self.faces.empty() { self.faces.close_step(effect)? } else if !self.affected.empty() { self.affected.close_step(effect)? } else if !self.vertices.empty() { self.vertices.close_step(effect)? } else { RetainedCloneProgress::default() };
        Ok(WorldComponentPreviewMeshStep { complete: self.faces.empty() && self.affected.empty() && self.vertices.empty(), advanced: progress.copied_items != 0, work: u64::from(progress.copied_items != 0), progress })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{close_original_retained_effect_step, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep};

    fn clock() -> Option<u64> { Some(1) }
    fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 1 } }
    fn turn(caller: &mut OriginalJobFixtureCaller, grant: RetainedCloneGrant, demand: RetirementDemand, operation: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError>) -> RetainedCloneProgress {
        caller.turn(grant, |context| {
            let mut progress = RetainedCloneProgress::default();
            close_original_retained_effect_step(context, demand, |effect| {
                let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| operation(effect));
                progress = result?;
                assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
                Ok::<_, ValueError>(RetainedCloneStep::Progress(progress))
            })?;
            Ok(progress)
        }).unwrap()
    }
    fn caller() -> OriginalJobFixtureCaller {
        let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16 * 1024 * 1024, maximum_capacity_bytes: 16 * 1024 * 1024, maximum_release_bytes: 16 * 1024 * 1024, maximum_depth: 256 };
        OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), stock, clock, 1000, 100000)
    }
    fn finish(caller: &mut OriginalJobFixtureCaller) {
        let grant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 16 * 1024 * 1024, maximum_capacity_bytes: 16 * 1024 * 1024, maximum_release_bytes: 16 * 1024 * 1024, maximum_depth: 256 };
        for _ in 0..4096 { if caller.terminal_is_empty() { return; } caller.retire_step(grant).unwrap(); }
        panic!("fixture caller did not retire");
    }

    #[test]
    fn fixed_pages_preserve_ownership_under_denied_birth_and_retirement() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️funding.json")).unwrap();
        let maximum = fixture["capacity"].as_u64().unwrap() as usize;
        let count = fixture["values"].as_u64().unwrap() as usize;
        assert_eq!(fixture["turnBytes"].as_u64().unwrap() as usize, grant().maximum_capacity_bytes);
        let mut caller = caller();
        let mut values = Pages::<u32>::new(maximum);
        let capacity = values.capacity_demand();
        let demand = RetirementDemand { capacity_bytes: capacity, depth: 1, ..Default::default() };
        caller.turn(grant(), |context| context.with_original_work_loan(0, 1000, |context| {
            let step = close_original_retained_effect_step(context, demand, |effect| Ok::<_, ValueError>(RetainedCloneStep::Progress(values.reserve(effect)?.unwrap())))?;
            assert_eq!(step.progress(), RetainedCloneProgress::default());
            Ok(())
        })).unwrap();
        assert!(!values.reserved);
        let denied = RetainedCloneGrant { maximum_capacity_bytes: capacity - 1, ..grant() };
        assert_eq!(turn(&mut caller, denied, demand, |effect| Ok(values.reserve(effect)?.unwrap())), RetainedCloneProgress::default());
        assert!(!values.reserved);
        turn(&mut caller, grant(), demand, |effect| Ok(values.reserve(effect)?.unwrap()));
        for _ in 0..2 {
            let demand = RetirementDemand { capacity_bytes: values.capacity_demand(), depth: 1, ..Default::default() };
            turn(&mut caller, grant(), demand, |effect| values.extend(&[0], effect));
        }
        let demand = RetirementDemand { copy_bytes: 4, depth: 1, ..Default::default() };
        let denied = RetainedCloneGrant { maximum_copy_bytes: 3, ..grant() };
        assert_eq!(turn(&mut caller, denied, demand, |effect| values.extend(&[0], effect)), RetainedCloneProgress::default());
        assert_eq!(values.count, 0);
        while values.count < count {
            let start = values.count;
            let batch = std::array::from_fn::<_, PAGE, _>(|offset| (start + offset) as u32);
            let size = PAGE.min(count - start);
            let demand = RetirementDemand { capacity_bytes: values.capacity_demand(), copy_bytes: size * 4, depth: 1, ..Default::default() };
            assert_ne!(turn(&mut caller, grant(), demand, |effect| values.extend(&batch[..size], effect)), RetainedCloneProgress::default());
        }
        assert_eq!(values.directories.len(), fixture["expectedDirectories"].as_u64().unwrap() as usize);
        for index in 0..count { assert_eq!(values.get(index), Some(&(index as u32))); }
        let bytes = values.release_demand();
        let demand = RetirementDemand { release_bytes: bytes, depth: 1, ..Default::default() };
        let denied = RetainedCloneGrant { maximum_release_bytes: bytes - 1, ..grant() };
        assert_eq!(turn(&mut caller, denied, demand, |effect| values.close_step(effect)), RetainedCloneProgress::default());
        assert_eq!(values.get(count - 1), Some(&((count - 1) as u32)));
        while !values.empty() {
            let demand = RetirementDemand { release_bytes: values.release_demand(), depth: 1, ..Default::default() };
            assert_ne!(turn(&mut caller, grant(), demand, |effect| values.close_step(effect)), RetainedCloneProgress::default());
        }
        finish(&mut caller);
    }

    #[test]
    fn maximum_mesh_directories_fit_a_four_kibibyte_turn() {
        let owner_bytes = 16 * 1024 * 1024usize;
        let vertices = Pages::<Vertex>::new(owner_bytes / 24);
        let faces = Pages::<[u32; 3]>::new(owner_bytes / 12);
        assert!(vertices.capacity_demand() <= 4096 && faces.capacity_demand() <= 4096);
        assert!(std::mem::size_of::<[Vertex; PAGE]>() <= 4096);
        assert!(std::mem::size_of::<[[u32; 3]; PAGE]>() <= 4096);
    }

    #[test]
    fn sparse_sample_survives_denied_turns_and_retires() {
        use semio_os_infinite_world_components::WorldComponentTransform;
        let _gate = crate::world_test_gate();
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let positions: Vec<f32> = serde_json::from_value(fixture["positions"].clone()).unwrap();
        let indices: Vec<u32> = serde_json::from_value(fixture["indices"].clone()).unwrap();
        let selected: Vec<u32> = serde_json::from_value(fixture["selected"].clone()).unwrap();
        let translation: [f32; 3] = serde_json::from_value(fixture["translation"].clone()).unwrap();
        let mut data = crate::mesh_oracle_from_buffers(positions, [0.0, 0.0, 1.0].repeat(6), indices);
        data.vertex_ids = (0..6).collect();
        let lease = crate::publish_oracle_mesh(data);
        let mut mesh = WorldComponentPreviewMesh::new(lease, 1).unwrap();
        let mut caller = caller();
        for _ in 0..128 {
            let demand = RetirementDemand { capacity_bytes: mesh.preparation_capacity_demand(), depth: 1, ..Default::default() };
            if demand.capacity_bytes != 0 {
                let denied = RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes - 1, ..grant() };
                assert_eq!(turn(&mut caller, denied, demand, |effect| Ok(mesh.prepare_step(&selected, 1, effect).unwrap().progress)), RetainedCloneProgress::default());
            }
            let mut complete = false;
            turn(&mut caller, grant(), demand, |effect| {
                let step = mesh.prepare_step(&selected, 1, effect).unwrap();
                complete = step.complete;
                Ok(step.progress)
            });
            if complete { break; }
        }
        assert!(mesh.ready());
        mesh.begin_sample(1, Mat4::identity()).unwrap();
        let target = WorldComponentTransform { instance_id: "fixture".into(), vertex_ids: selected };
        for _ in 0..128 {
            let mut complete = false;
            turn(&mut caller, grant(), RetirementDemand { depth: 1, ..Default::default() }, |effect| {
                let motion = WorldComponentPreviewMotion { target: &target, pivot: Vec3::ZERO, translation: Vec3::new(translation[0], translation[1], translation[2]), axis: Vec3::ZERO, angle: 0.0, scale: Vec3::new(1.0, 1.0, 1.0), scale_frame: [0.0, 0.0, 0.0, 1.0] };
                let step = mesh.sample_step(motion, 1, effect).unwrap();
                complete = step.complete;
                Ok(step.progress)
            });
            if complete { break; }
        }
        assert_eq!(mesh.patch_count(), Some(3));
        let normal = 5.0_f32.sqrt().recip();
        let expected = [([1.0, 2.0, 0.0], [0.0, 0.0, -1.0]), ([1.0, 0.0, 0.0], [normal, 0.0, -2.0 * normal]), ([0.0, 1.0, 0.0], [0.0, 0.0, -1.0])];
        for (index, (position, normal)) in expected.into_iter().enumerate() {
            let patch = mesh.patch(index).unwrap();
            assert_eq!(patch.vertex as usize, index);
            assert!(patch.position.into_iter().zip(position).all(|(a, b)| (a - b).abs() < 1e-5));
            assert!(patch.normal.into_iter().zip(normal).all(|(a, b)| (a - b).abs() < 1e-5));
        }
        while mesh.release_byte_demand() != 0 {
            let demand = RetirementDemand { release_bytes: mesh.release_byte_demand(), depth: 1, ..Default::default() };
            let denied = RetainedCloneGrant { maximum_release_bytes: demand.release_bytes - 1, ..grant() };
            assert_eq!(turn(&mut caller, denied, demand, |effect| Ok(mesh.close_step(effect)?.progress)), RetainedCloneProgress::default());
            turn(&mut caller, grant(), demand, |effect| Ok(mesh.close_step(effect)?.progress));
        }
        finish(&mut caller);
    }
}
