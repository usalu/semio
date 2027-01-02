//! 🧭️ Funded traversal of a solid's original planar and axial faces.

use semio_framework_3d_brep_representation::{arena::{FaceId, SolidId}, topology::Body};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

/// 🏷️ Face producers supported by the composite preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositeFaceKind { Planar, Axial }

/// 📬️ One bounded transition through the original topology.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositeFaceEvent { Pending, Face(FaceId, CompositeFaceKind), Unsupported(FaceId), End }

/// 🧭️ Tracks one solid's shell and face frontier without allocating.
pub struct CompositeFaceWalk { solid: SolidId, revision: u64, shell: usize, face: usize, done: bool }
semio_framework_value::artifact_retire_leaf!(CompositeFaceWalk);

impl CompositeFaceWalk {
    /// 🌱️ Admits a stable source identity without visiting topology.
    pub fn new(solid: SolidId, revision: u64) -> Self { Self { solid, revision, shell: 0, face: 0, done: false } }

    /// 🏁️ Reports whether traversal reached its terminal frontier.
    pub fn is_done(&self) -> bool { self.done }

    /// 📏️ Quotes the original arena reads of the next frontier.
    pub fn demand(&self, body: &Body) -> Result<RetirementDemand, ValueError> {
        if self.done { return Ok(RetirementDemand::default()); }
        let solid = body.solids.get(self.solid).ok_or_else(|| ValueError::invariant("composite preview solid is absent"))?;
        let mut depth = body.solids.next_remove_depth_demand(self.solid)?.max(1);
        let shell = if self.shell == 0 { Some(solid.outer) } else { solid.inners.get(self.shell - 1).copied() };
        if let Some(id) = shell {
            depth = depth.max(body.shells.next_remove_depth_demand(id)?);
            let shell = body.shells.get(id).ok_or_else(|| ValueError::invariant("composite preview shell is absent"))?;
            if let Some(&id) = shell.faces.get(self.face) {
                depth = depth.max(body.faces.next_remove_depth_demand(id)?);
                let face = body.faces.get(id).ok_or_else(|| ValueError::invariant("composite preview face is absent"))?;
                depth = depth.max(body.surfaces.next_remove_depth_demand(face.surface)?);
            }
        }
        Ok(RetirementDemand { depth, ..Default::default() })
    }

    /// ⏱️ Visits one face or advances one shell after its source read is funded.
    pub fn step(&mut self, body: &Body, solid: SolidId, revision: u64, grant: RetainedCloneGrant) -> Result<(CompositeFaceEvent, RetainedCloneProgress), ValueError> {
        if self.solid != solid || self.revision != revision { return Err(ValueError::invariant("composite preview source changed")); }
        if self.done { return Ok((CompositeFaceEvent::End, Default::default())); }
        let demand = self.demand(body)?;
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) { return Ok((CompositeFaceEvent::Pending, Default::default())); }
        let solid = body.solids.get(self.solid).ok_or_else(|| ValueError::invariant("composite preview solid is absent"))?;
        let shell = if self.shell == 0 { Some(solid.outer) } else { solid.inners.get(self.shell - 1).copied() };
        let event = if let Some(id) = shell {
            let shell = body.shells.get(id).ok_or_else(|| ValueError::invariant("composite preview shell is absent"))?;
            if let Some(&id) = shell.faces.get(self.face) {
                let face = body.faces.get(id).ok_or_else(|| ValueError::invariant("composite preview face is absent"))?;
                let surface = body.surfaces.get(face.surface).ok_or_else(|| ValueError::invariant("composite preview surface is absent"))?;
                self.face += 1;
                match surface {
                    Surface::Plane { .. } => CompositeFaceEvent::Face(id, CompositeFaceKind::Planar),
                    Surface::Cylinder { .. } => CompositeFaceEvent::Face(id, CompositeFaceKind::Axial),
                    _ => { self.done = true; CompositeFaceEvent::Unsupported(id) },
                }
            } else {
                self.shell += 1;
                self.face = 0;
                CompositeFaceEvent::Pending
            }
        } else {
            self.done = true;
            CompositeFaceEvent::End
        };
        Ok((event, RetainedCloneProgress { copied_items: 1, ..Default::default() }))
    }
}
