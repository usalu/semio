//! 🧱️ Resumable mesh owner for validated snapshot geometry records.

use super::World3dMeshRecordOrder;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand};
use crate::{World3dSnapshotFault, World3dSnapshotItem, World3dSnapshotPageKind};
use crate::math::{mesh3d_abort, mesh3d_abort_demands, mesh3d_abort_step, mesh3d_allocate_capacity_byte_demand, mesh3d_allocate_step, mesh3d_begin, mesh3d_begin_close, mesh3d_close_demands, mesh3d_close_step, mesh3d_seal, mesh3d_write_u32, mesh3d_write_vec3, Mesh3dFault, Mesh3dField, Mesh3dLease, Mesh3dOwnershipStep, Mesh3dResourceIdentity, Mesh3dResourceOwner, Mesh3dSchema, Mesh3dWriteToken};

#[derive(Clone, Copy)]
enum Pending { None, Vertex { position: [f32; 3], normal: [f32; 3], phase: u8 }, Triangle { vertices: [u32; 3], face: u32, phase: u8 } }

#[derive(Clone, Copy)]
enum Owner { Writing(Mesh3dWriteToken), Ready(Mesh3dLease), Empty }

/// 🧱️ Owns one mesh through allocation, record writes, sealing and funded cancellation.
pub struct World3dPagedMeshWriter { order: World3dMeshRecordOrder, owner: Owner, allocated: bool, closing: bool, pending: Pending }

impl World3dPagedMeshWriter {
    /// 📦️ Reserves the exact mesh schema described by a validated header.
    pub fn begin(header: &World3dSnapshotItem, generation: u64, revision: u64, grant: RetainedCloneGrant) -> Result<(Self, RetainedCloneProgress), Mesh3dFault> {
        let (_, _, vertices, triangles) = header.read_mesh_header(World3dSnapshotPageKind::Mesh).map_err(|_| Mesh3dFault::Schema)?;
        let order = World3dMeshRecordOrder::from_header(header).map_err(|_| Mesh3dFault::Schema)?;
        let mut schema = Mesh3dSchema::triangle_mesh(vertices, triangles.checked_mul(3).ok_or(Mesh3dFault::Schema)?);
        schema.face_ids = triangles;
        let (token, progress) = mesh3d_begin(generation, revision, schema, grant)?;
        Ok((Self { order, owner: Owner::Writing(token), allocated: false, closing: false, pending: Pending::None }, progress))
    }

    fn token(&self) -> Result<Mesh3dWriteToken, Mesh3dFault> {
        match self.owner { Owner::Writing(token) if !self.closing => Ok(token), _ => Err(Mesh3dFault::Schema) }
    }

    /// 🎟️ Quotes the next allocation page before the caller opens its retained effect.
    pub fn allocation_demands(&self) -> Result<RetirementDemand, Mesh3dFault> {
        Ok(RetirementDemand { capacity_bytes: mesh3d_allocate_capacity_byte_demand(self.token()?)?, depth: 1, ..Default::default() })
    }

    /// 🎟️ Quotes one staged record or one pending field write.
    pub fn record_copy_bytes() -> usize { size_of::<Pending>() + size_of::<u32>() }
    pub fn pending_write_bytes(&self) -> usize { match self.pending { Pending::None => 0, Pending::Vertex { .. } => 12, Pending::Triangle { .. } => 4 } }

    pub fn terminal_is_empty(&self) -> bool { matches!(self.owner, Owner::Empty) }

    /// 🎟️ Quotes the selected abort or sealed-owner retirement frontier.
    pub fn close_demands(&self, work: usize) -> Result<RetirementDemand, Mesh3dFault> {
        match self.owner {
            Owner::Empty => Ok(Default::default()),
            Owner::Writing(token) if self.closing => mesh3d_abort_demands(token, work),
            Owner::Ready(lease) if self.closing => mesh3d_close_demands(lease, work),
            _ => Ok(RetirementDemand { depth: 1, ..Default::default() }),
        }
    }
    /// 🧱️ Pays for at most one allocation page.
    pub fn allocate_step(&mut self, grant: RetainedCloneGrant) -> Result<Mesh3dOwnershipStep, Mesh3dFault> {
        let step = mesh3d_allocate_step(self.token()?, grant)?;
        self.allocated = step.complete;
        Ok(step)
    }

    /// 📥️ Validates and stages one record before any geometry write.
    pub fn accept(&mut self, kind: World3dSnapshotPageKind, item: &World3dSnapshotItem) -> Result<(), World3dSnapshotFault> {
        if !self.allocated || self.closing || !matches!(self.pending, Pending::None) { return Err(World3dSnapshotFault::PageState); }
        self.pending = match kind {
            World3dSnapshotPageKind::MeshVertex => { let (position, normal) = self.order.vertex(item)?; Pending::Vertex { position: position.map(|x| x as f32), normal: normal.map(|x| x as f32), phase: 0 } }
            World3dSnapshotPageKind::MeshTriangle => { let (vertices, face) = self.order.triangle(item)?; Pending::Triangle { vertices, face, phase: 0 } }
            _ => return Err(World3dSnapshotFault::PageState),
        };
        Ok(())
    }

    /// ✍️ Writes at most one mesh field item; a busy owner leaves progress unchanged.
    pub fn write_step(&mut self) -> Result<bool, Mesh3dFault> {
        let token = self.token()?;
        match self.pending {
            Pending::None => return Ok(true),
            Pending::Vertex { position, normal, phase } => {
                mesh3d_write_vec3(token, if phase == 0 { Mesh3dField::Positions } else { Mesh3dField::Normals }, if phase == 0 { position } else { normal })?;
                self.pending = if phase == 0 { Pending::Vertex { position, normal, phase: 1 } } else { Pending::None };
            }
            Pending::Triangle { vertices, face, phase } => {
                mesh3d_write_u32(token, if phase < 3 { Mesh3dField::Indices } else { Mesh3dField::FaceIds }, if phase < 3 { vertices[usize::from(phase)] } else { face })?;
                self.pending = if phase < 3 { Pending::Triangle { vertices, face, phase: phase + 1 } } else { Pending::None };
            }
        }
        Ok(matches!(self.pending, Pending::None))
    }

    /// 🔒️ Seals only after all declared records and pending writes complete.
    pub fn seal(&mut self) -> Result<Mesh3dLease, Mesh3dFault> {
        if !self.order.complete() || !matches!(self.pending, Pending::None) { return Err(Mesh3dFault::Incomplete); }
        let lease = mesh3d_seal(self.token()?)?;
        self.owner = Owner::Ready(lease);
        Ok(lease)
    }

    /// 📤️ Transfers a sealed lease after its recipient accepts ownership.
    pub fn claim_resource(&mut self, identity: Mesh3dResourceIdentity, grant: RetainedCloneGrant) -> Result<Option<(Mesh3dResourceOwner, RetainedCloneProgress)>, Mesh3dFault> {
        let Owner::Ready(lease) = self.owner else { return Err(Mesh3dFault::Order) };
        if self.closing { return Err(Mesh3dFault::Closing); }
        let mut source = Some(lease);
        let result = Mesh3dResourceOwner::admit(&mut source, identity, grant)?;
        if result.is_some() { self.owner = Owner::Empty; }
        Ok(result)
    }
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Result<Mesh3dOwnershipStep, Mesh3dFault> {
        if matches!(self.owner, Owner::Empty) { return Ok(Mesh3dOwnershipStep { complete: true, ..Default::default() }); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(Default::default()); }
        if !self.closing {
            match self.owner { Owner::Writing(token) => mesh3d_abort(token)?, Owner::Ready(lease) => mesh3d_begin_close(lease)?, Owner::Empty => unreachable!() }
            self.closing = true;
            return Ok(Mesh3dOwnershipStep { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() }, ..Default::default() });
        }
        let step = match self.owner { Owner::Writing(token) => mesh3d_abort_step(token, grant)?, Owner::Ready(lease) => mesh3d_close_step(lease, grant)?, Owner::Empty => unreachable!() };
        if step.complete { self.owner = Owner::Empty; }
        Ok(step)
    }
}
impl Drop for World3dPagedMeshWriter {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "mesh writer dropped before paid close or donation"); }
}
