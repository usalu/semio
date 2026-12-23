//! 🧱️ A STEP document with several solids: one publication per certified solid, then one compound.

use std::mem::size_of;

use semio_framework_3d_brep_engine::{SolidGroupPublication, SolidPublication};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress as Progress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_artifact_stdio_step_geometry::geometry::{StepSolid, StepSolidDecode};
use semio_s_spatial_kernel_semio_session::Session;

use super::item;

/// 🧱️ Plans the publication of one certified STEP solid.
pub fn plan_solid(session: &Session, decoder: &StepSolidDecode, index: usize) -> Result<SolidPublication, ValueError> {
    let proof = decoder.ready(index).ok_or_else(|| ValueError::invariant("STEP certification did not produce a solid recipe"))?;
    if let Some(primitive) = proof.nurbs_cuboid() { session.plan_nurbs_cuboid_primitive(primitive) }
    else if let Some(primitive) = proof.analytic_primitive() { session.plan_solid_primitive(primitive) }
    else if let Some(prism) = proof.prism_boundary() { session.plan_exchange_boundary(semio_framework_3d_brep_engine::SolidExchangeBoundary::Prism(prism)) }
    else if let Some(shape) = proof.rounded_box() { session.plan_exchange_boundary(semio_framework_3d_brep_engine::SolidExchangeBoundary::RoundedBox(shape)) }
    else if let StepSolid::Orthogonal { axes, cells } = proof { session.plan_orthogonal_cells(axes, cells) }
    else { Err(ValueError::invariant("STEP certification did not produce a solid recipe")) }
}

fn plan_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<StepSolid>(), depth: 1, ..Default::default() } }

/// 🎟️ Quotes the next group turn.
pub fn demand(session: &Session, group: &SolidGroupPublication, copy: usize) -> Result<RetirementDemand, ValueError> {
    match group.pending() {
        Some(solid) => session.solid_primitive_demand(solid, false, copy),
        None => Ok(plan_demand()),
    }
}

/// ⏱️ Advances one member, or plans the next one.
pub fn step(session: &Session, decoder: &StepSolidDecode, group: &mut SolidGroupPublication, effect: &mut RetainedAllocationEffect<'_>) -> Result<Progress, ValueError> {
    if let Some(solid) = group.unfinished() { return session.step_solid_primitive_topology(solid, effect); }
    let demand = plan_demand();
    if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Progress::default()); }
    group.push(plan_solid(session, decoder, group.len())?);
    Ok(Progress { copied_bytes: demand.copy_bytes, ..item() })
}

/// ♻️ The bytes a closed group and its decoder release.
pub fn release_bytes(members: usize) -> usize { size_of::<StepSolidDecode>() + SolidGroupPublication::capacity_bytes(members) }
