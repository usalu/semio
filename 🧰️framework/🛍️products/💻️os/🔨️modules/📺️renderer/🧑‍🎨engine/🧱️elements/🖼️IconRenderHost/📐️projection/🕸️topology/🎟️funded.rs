//! 🎟️ Funded extraction of closed welded triangles into retained polygon rings.

use super::{MeshTopology, TrianglePolygonInput};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use std::{borrow::Borrow, mem::size_of};

/// 🪜️ One admitted polygon-input preparation event.
pub enum FundedTriangleStep { Working, Done(TrianglePolygonInput) }

/// 🧵️ Captures a closed oriented topology with exact retained allocation and copy receipts.
pub struct FundedTriangleInput<T: Borrow<MeshTopology>> {
    topology: T,
    output: TrianglePolygonInput,
    ring: Vec<u32>,
    cursor: usize,
    corner: usize,
    phase: u8,
    cancelled: bool,
    receipt: [usize; 4],
}

fn invalid(reason: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, reason) }
fn empty() -> TrianglePolygonInput { TrianglePolygonInput { vertices: Vec::new(), faces: Vec::new(), source_faces: Vec::new() } }
fn bytes<T>(len: usize) -> Result<usize, ValueError> { len.checked_mul(size_of::<T>()).ok_or_else(|| invalid("triangle input allocation extent overflow")) }
fn reserve<T>(vector: &mut Vec<T>, len: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<usize, ValueError> {
    if len == 0 { return Ok(0); }
    if vector.capacity() != 0 || effect.actual().is_some() { return Err(ValueError::invariant("triangle input allocation frontier changed")); }
    let allocation = vector.try_reserve_exact(len);
    let actual = bytes::<T>(vector.capacity())?;
    *effect.actual() = Some(actual);
    allocation.map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "triangle input allocation refused"))?;
    if actual != bytes::<T>(len)? { return Err(ValueError::invariant("triangle input allocation differed from its quote")); }
    Ok(actual)
}

impl<T: Borrow<MeshTopology>> FundedTriangleInput<T> {
    /// 🌱️ Takes an owned or borrowed topology without traversing it.
    pub fn new(topology: T) -> Self {
        Self { topology, output: empty(), ring: Vec::new(), cursor: 0, corner: 0, phase: 0, cancelled: false, receipt: [0; 4] }
    }

    /// 📈️ Reports the current phase and its completed and total rows.
    pub fn progress(&self) -> (u8, usize, usize) {
        let mesh = self.topology.borrow();
        let total = match self.phase { 0 => mesh.edges.len(), 4..=6 => mesh.faces.len(), 7 => mesh.positions.len(), _ => 1 };
        (self.phase, self.cursor.min(total), total)
    }

    /// 🛑️ Prevents publication and leaves every allocation in this owner.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// 📦️ Returns topology and unfinished buffers to their owner for controlled retirement.
    pub fn into_parts(self) -> (T, TrianglePolygonInput, Vec<u32>) { (self.topology, self.output, self.ring) }

    /// 🎟️ Quotes the next allocation or copied span.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.cancelled { return Ok(Default::default()); }
        let mesh = self.topology.borrow();
        let mut d = RetirementDemand { depth: 1, ..Default::default() };
        match self.phase {
            1 => d.capacity_bytes = bytes::<Vec<u32>>(mesh.faces.len())?,
            2 => d.capacity_bytes = bytes::<u32>(mesh.faces.len())?,
            3 => d.capacity_bytes = bytes::<[f32;3]>(mesh.positions.len())?,
            4 if self.cursor < mesh.faces.len() => d.capacity_bytes = bytes::<u32>(3)?,
            5 => d.copy_bytes = size_of::<u32>(),
            6 => d.copy_bytes = size_of::<Vec<u32>>() + size_of::<u32>(),
            7 if self.cursor < mesh.positions.len() => d.copy_bytes = size_of::<[f32;3]>(),
            _ => {}
        }
        Ok(d)
    }

    /// 🧾️ Transfers the last event's observed copy and allocation receipt.
    pub fn take_progress(&mut self) -> RetainedCloneProgress {
        let [copied_items, copied_bytes, retained_capacity_bytes, released_bytes] = std::mem::take(&mut self.receipt);
        RetainedCloneProgress { copied_items, copied_bytes, retained_capacity_bytes, released_bytes }
    }

    /// 🪜️ Advances one admitted event, publishing a complete polygon input once.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<FundedTriangleStep, ValueError> {
        self.receipt = [0; 4];
        if self.cancelled { return Err(ValueError::literal(ValueRefusalKind::Canceled, "triangle input cancelled")); }
        let mesh = self.topology.borrow();
        if mesh.faces.is_empty() || mesh.faces.len() > 100_000 || mesh.positions.len() > 100_000 { return Err(invalid("triangle input extent is invalid")); }
        let demand = self.demand()?;
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(FundedTriangleStep::Working); }
        let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let result = (|| {
            match self.phase {
                0 => {
                    if self.cursor < mesh.edges.len() {
                        let entries = &mesh.incident[mesh.start[self.cursor] as usize..mesh.start[self.cursor + 1] as usize];
                        if entries.len() != 2 || entries[0] / 2 == entries[1] / 2 || entries[0] % 2 == entries[1] % 2 { return Err(invalid("triangle input is not closed and oriented")); }
                        self.cursor += 1;
                    } else { self.phase = 1; self.cursor = 0; }
                }
                1 => { receipt.retained_capacity_bytes = reserve(&mut self.output.faces, mesh.faces.len(), effect)?; self.phase = 2; }
                2 => { receipt.retained_capacity_bytes = reserve(&mut self.output.source_faces, mesh.faces.len(), effect)?; self.phase = 3; }
                3 => { receipt.retained_capacity_bytes = reserve(&mut self.output.vertices, mesh.positions.len(), effect)?; self.phase = 4; }
                4 => {
                    if let Some(face) = mesh.faces.get(self.cursor) {
                        if face.normal == [0.0;3] { return Err(invalid("triangle input has a degenerate face")); }
                        receipt.retained_capacity_bytes = reserve(&mut self.ring, 3, effect)?;
                        self.corner = 0;
                        self.phase = 5;
                    } else { self.cursor = 0; self.phase = 7; }
                }
                5 => {
                    self.ring.push(mesh.faces[self.cursor].corners[self.corner]);
                    self.corner += 1;
                    if self.corner == 3 { self.phase = 6; }
                }
                6 => {
                    self.output.faces.push(std::mem::take(&mut self.ring));
                    self.output.source_faces.push(self.cursor as u32);
                    self.cursor += 1;
                    self.phase = 4;
                }
                7 => {
                    if let Some(point) = mesh.positions.get(self.cursor) {
                        if point.iter().any(|value| !value.is_finite()) { return Err(invalid("triangle input has a non-finite vertex")); }
                        self.output.vertices.push(*point);
                        self.cursor += 1;
                    } else { self.phase = 8; }
                }
                8 => { self.phase = 9; return Ok(FundedTriangleStep::Done(std::mem::replace(&mut self.output, empty()))); }
                _ => return Err(invalid("triangle input already settled")),
            }
            Ok(FundedTriangleStep::Working)
        })();
        self.receipt = [receipt.copied_items, receipt.copied_bytes, receipt.retained_capacity_bytes, receipt.released_bytes];
        result
    }
}

use semio_framework_mesh_engine::HistoryFoldIndex;

/// 🪜️ One admitted solid-topology event.
pub enum FundedSolidStep { Working, Done(TrianglePolygonInput) }

/// 🧱️ Builds a welded, closed triangle source with funded retained indexes and buffers.
#[derive(semio_framework_value_derive::RetireOwned)]
pub struct FundedSolidTopology {
    vertices: HistoryFoldIndex<[u32;3], u32>,
    edges: HistoryFoldIndex<[u32;2], [u32;2]>,
    output: TrianglePolygonInput,
    pending: [[f32;3];3],
    ids: [u32;3],
    ring: Vec<u32>,
    expected: usize,
    accepted: usize,
    cursor: usize,
    phase: u8,
    cancelled: bool,
    receipt: [usize;4],
}

impl FundedSolidTopology {
    /// 🌱️ Starts an empty source with a fixed maximum number of triangles.
    pub fn new(triangles: usize) -> Result<Self, ValueError> {
        if !(1..=100_000).contains(&triangles) { return Err(invalid("solid triangle extent is invalid")); }
        Ok(Self { vertices: HistoryFoldIndex::new(), edges: HistoryFoldIndex::new(), output: empty(), pending: [[0.0;3];3], ids: [0;3], ring: Vec::new(), expected: triangles, accepted: 0, cursor: 0, phase: 0, cancelled: false, receipt: [0;4] })
    }

    /// 🔎️ Whether one triangle can be offered.
    pub fn needs_triangle(&self) -> bool { self.phase == 3 && !self.cancelled }

    /// 📈️ Reports the current phase and its completed rows.
    pub fn progress(&self) -> (u8, usize, usize) { (self.phase, self.accepted, self.cursor) }

    /// 🛑️ Stops publication while retaining the complete owner for controlled retirement.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// 🧾️ Transfers the last admitted event's physical receipt.
    pub fn take_progress(&mut self) -> RetainedCloneProgress {
        let [copied_items,copied_bytes,retained_capacity_bytes,released_bytes] = std::mem::take(&mut self.receipt);
        RetainedCloneProgress { copied_items,copied_bytes,retained_capacity_bytes,released_bytes }
    }

    /// 🎟️ Quotes accepting one triangle into the fixed input slot.
    pub fn offer_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<[[f32;3];3]>(), depth: 1, ..Default::default() } }

    /// 📥️ Accepts one nondegenerate finite triangle, or leaves the owner unchanged under a short grant.
    pub fn offer(&mut self, points: [[f32;3];3], effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        self.receipt = [0;4];
        if self.cancelled { return Err(ValueError::literal(ValueRefusalKind::Canceled, "solid topology cancelled")); }
        if !self.needs_triangle() { return Err(invalid("solid topology is not accepting a triangle")); }
        let demand = Self::offer_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(false); }
        if points.iter().flatten().any(|value| !value.is_finite()) { return Err(invalid("solid triangle is not finite")); }
        let points = points.map(|point| point.map(|value| if value == 0.0 { 0.0 } else { value }));
        let [a,b,c] = points.map(|point| point.map(f64::from));
        let u: [f64;3] = std::array::from_fn(|i| b[i]-a[i]);
        let v: [f64;3] = std::array::from_fn(|i| c[i]-a[i]);
        let cross = [u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];
        if cross == [0.0;3] { return Err(invalid("solid triangle is degenerate")); }
        self.pending = points;
        self.cursor = 0;
        self.phase = 4;
        self.receipt = [1,demand.copy_bytes,0,0];
        Ok(true)
    }

    fn point_key(&self) -> [u32;3] { self.pending[self.cursor].map(f32::to_bits) }
    fn edge_key(&self) -> ([u32;2], bool) {
        let from = self.ids[self.cursor];
        let to = self.ids[(self.cursor+1)%3];
        if from < to { ([from,to], true) } else { ([to,from], false) }
    }

    /// 🎟️ Quotes the next retained table, vector or copied-span event.
    pub fn demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.cancelled { return Ok(Default::default()); }
        let mut d = RetirementDemand { depth: 1, ..Default::default() };
        match self.phase {
            0 => d.capacity_bytes = bytes::<Vec<u32>>(self.expected)?,
            1 => d.capacity_bytes = bytes::<u32>(self.expected)?,
            2 => d.capacity_bytes = bytes::<[f32;3]>(self.expected.saturating_mul(3).min(100_000))?,
            4 => {
                let key = self.point_key();
                if self.vertices.get(&key).is_some() { d.copy_bytes = size_of::<u32>(); d.depth = self.vertices.next_contains_depth_demand(&key)?; }
                else {
                    d.capacity_bytes = self.vertices.next_insert_capacity_byte_demand(&key, copy)?;
                    d.depth = self.vertices.next_insert_depth_demand(&key)?;
                    if d.capacity_bytes == 0 { d.copy_bytes = size_of::<[f32;3]>() + size_of::<u32>(); }
                }
            }
            5 => d.capacity_bytes = bytes::<u32>(3)?,
            6 => d.copy_bytes = size_of::<u32>(),
            7 => d.copy_bytes = size_of::<Vec<u32>>() + size_of::<u32>(),
            8 => {
                let (key,_) = self.edge_key();
                if self.edges.get(&key).is_some() { d.copy_bytes = size_of::<[u32;2]>(); d.depth = self.edges.next_contains_depth_demand(&key)?; }
                else { d.capacity_bytes = self.edges.next_insert_capacity_byte_demand(&key, copy)?; d.depth = self.edges.next_insert_depth_demand(&key)?; }
            }
            9 if self.cursor < self.edges.len() => d.depth = self.edges.next_rank_depth_demand(self.cursor)?,
            _ => {}
        }
        Ok(d)
    }

    /// 🪜️ Advances one admitted table or topology event.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<FundedSolidStep, ValueError> {
        self.receipt = [0;4];
        if self.cancelled { return Err(ValueError::literal(ValueRefusalKind::Canceled, "solid topology cancelled")); }
        if self.phase == 3 { return Ok(FundedSolidStep::Working); }
        let grant = effect.grant();
        let demand = self.demand(grant.maximum_copy_bytes)?;
        if !retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(FundedSolidStep::Working); }
        let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let result = (|| {
            match self.phase {
                0 => { receipt.retained_capacity_bytes = reserve(&mut self.output.faces, self.expected, effect)?; self.phase = 1; }
                1 => { receipt.retained_capacity_bytes = reserve(&mut self.output.source_faces, self.expected, effect)?; self.phase = 2; }
                2 => { receipt.retained_capacity_bytes = reserve(&mut self.output.vertices, self.expected.saturating_mul(3).min(100_000), effect)?; self.phase = 3; }
                4 => {
                    let key = self.point_key();
                    if let Some(id) = self.vertices.get(&key).copied() { self.ids[self.cursor] = id; self.cursor += 1; }
                    else if demand.capacity_bytes != 0 {
                        receipt = match self.vertices.reserve_insert_step(&key, grant) {
                            Ok(progress) => progress, Err((error,progress)) => { receipt = progress; return Err(error.with_retained_progress(progress)); }
                        };
                    } else {
                        if self.output.vertices.len() == self.output.vertices.capacity() { return Err(invalid("solid vertex capacity exceeded")); }
                        let id = self.output.vertices.len() as u32;
                        let (old, progress) = self.vertices.insert_reserved(key, id, grant).map_err(|(error,_,_)| error)?;
                        if old.is_some() { return Err(ValueError::invariant("solid vertex insertion replaced a row")); }
                        receipt = progress; receipt.copied_bytes = demand.copy_bytes;
                        self.output.vertices.push(self.pending[self.cursor]);
                        self.ids[self.cursor] = id; self.cursor += 1;
                    }
                    if self.cursor == 3 { self.phase = 5; self.cursor = 0; }
                }
                5 => { receipt.retained_capacity_bytes = reserve(&mut self.ring, 3, effect)?; self.phase = 6; }
                6 => { self.ring.push(self.ids[self.cursor]); self.cursor += 1; if self.cursor == 3 { self.phase = 7; } }
                7 => {
                    self.output.faces.push(std::mem::take(&mut self.ring));
                    self.output.source_faces.push(self.accepted as u32);
                    self.cursor = 0; self.phase = 8;
                }
                8 => {
                    let (key,forward) = self.edge_key();
                    if let Some(count) = self.edges.get_mut(&key) {
                        if count[0] != 1 || count[1] == u32::from(forward) { return Err(invalid("solid triangle edges are not closed and oriented")); }
                        count[0] += 1; count[1] += u32::from(forward); self.cursor += 1;
                    } else if demand.capacity_bytes != 0 {
                        receipt = match self.edges.reserve_insert_step(&key, grant) {
                            Ok(progress) => progress, Err((error,progress)) => { receipt = progress; return Err(error.with_retained_progress(progress)); }
                        };
                    } else {
                        let (old, progress) = self.edges.insert_reserved(key, [1,u32::from(forward)], grant).map_err(|(error,_,_)| error)?;
                        if old.is_some() { return Err(ValueError::invariant("solid edge insertion replaced a row")); }
                        receipt = progress; self.cursor += 1;
                    }
                    if self.cursor == 3 {
                        self.accepted += 1; self.cursor = 0; self.phase = if self.accepted == self.expected { 9 } else { 3 };
                    }
                }
                9 => {
                    if let Some((_, count)) = self.edges.ranked(self.cursor) {
                        if *count != [2,1] { return Err(invalid("solid triangle edges are not closed and oriented")); }
                        self.cursor += 1;
                    } else { self.phase = 10; return Ok(FundedSolidStep::Done(std::mem::replace(&mut self.output, empty()))); }
                }
                _ => return Err(invalid("solid topology already settled")),
            }
            Ok(FundedSolidStep::Working)
        })();
        self.receipt = [receipt.copied_items,receipt.copied_bytes,receipt.retained_capacity_bytes,receipt.released_bytes];
        result
    }
}
