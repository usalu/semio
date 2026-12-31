//! 🫴️ Checks components and occurrences before a paged snapshot can be taken.

use semio_os_kernel::os_store::SnapshotValidationPolicy;
use super::{identifier, REMODELING_COMPONENT_ASSEMBLY_SCHEMA};
use super::super::{mesh_handles::MeshDurableValidation, RemodelingSnapshot};
use semio_framework_dsl_record::receiving::{owned::{allocate_empty_vec, OwnedAdvanceSelection}, OwnedSlot};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::sort::{HeapSortCursor, HeapSortWork};
use semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary;
use std::mem::size_of;

#[derive(Default)]
enum Stage {
    #[default]
    Schema,
    Components(usize),
    Mesh { component: usize, leaf: usize },
    ComponentIds(HeapSortCursor),
    UniqueComponents(usize),
    Instances(usize),
    InstanceComponent { row: usize, first: usize, end: usize },
    InstanceIds(HeapSortCursor),
    UniqueInstances(usize),
    Verified,
}

#[derive(Default)]
pub(crate) struct AssemblyValidation {
    stage: Stage,
    components: OwnedSlot<Vec<usize>>,
    instances: OwnedSlot<Vec<usize>>,
    mesh: MeshDurableValidation,
}

fn invalid(reason: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, reason) }

fn sort_turn<'a>(cursor: &mut HeapSortCursor, order: &mut [usize], id: impl Fn(usize) -> &'a str) -> Result<bool, ValueError> {
    let compared = match cursor.next() {
        HeapSortWork::Advance => None,
        HeapSortWork::Compare { left, right } => Some(id(order[left]).cmp(id(order[right]))),
        HeapSortWork::Swap { left, right } => { order.swap(left, right); None }
        HeapSortWork::Complete => return Ok(true),
    };
    cursor.advance(compared).map_err(|_| ValueError::invariant("assembly sort action lost its cursor"))?;
    Ok(false)
}

impl SnapshotValidationPolicy<RemodelingSnapshot> for AssemblyValidation {
    type Config = ();

    fn empty(_: ()) -> Self { Self::default() }

    fn demands(&self, scene: &RemodelingSnapshot, _: usize) -> Result<RetirementDemand, ValueError> {
        let count = scene.component_assembly.as_ref().and_then(|assembly| match self.stage {
            Stage::Schema => Some(assembly.components.len()),
            Stage::UniqueComponents(row) if row >= assembly.components.len() => Some(assembly.instances.len()),
            _ => None,
        });
        let capacity_bytes = count.unwrap_or(0).checked_mul(size_of::<usize>()).filter(|bytes| *bytes <= isize::MAX as usize).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "component assembly index is too large"))?;
        let copy_bytes = size_of::<Stage>() + match self.stage {
            Stage::Schema | Stage::UniqueComponents(_) => size_of::<Vec<usize>>(),
            Stage::Components(_) | Stage::Mesh { .. } => size_of::<MeshDurableValidation>() + size_of::<usize>(),
            Stage::ComponentIds(_) | Stage::InstanceIds(_) => 2 * size_of::<usize>(),
            Stage::Instances(_) | Stage::InstanceComponent { .. } => size_of::<usize>(),
            _ => 0,
        };
        Ok(RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() })
    }

    fn select_advance(&self, _: &RemodelingSnapshot, _: usize, _: u64) -> Result<OwnedAdvanceSelection, ValueError> { Ok(OwnedAdvanceSelection::Local { work: 1 }) }

    fn step_local(&mut self, scene: &RemodelingSnapshot, _: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<RetainedCloneProgress, OriginalReceivingPrimary> {
        let result = self.advance(scene, effect).map_err(Into::into);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    }

    fn is_verified(&self) -> bool { matches!(self.stage, Stage::Verified) }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.instances.terminal_is_empty() { self.components.close_demands(body) } else { self.instances.close_demands(body) }
    }

    fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if self.instances.terminal_is_empty() { self.components.close_work_demand(body) } else { self.instances.close_work_demand(body) }
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let poll = if self.instances.terminal_is_empty() { self.components.close_step(effect) } else { self.instances.close_step(effect) };
        match poll {
            RetainedWorkPoll::Pending { work } => RetainedWorkPoll::Pending { work },
            RetainedWorkPoll::Complete(turn) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(semio_framework_value::RetainedCloneStep::Progress), work: turn.work }),
        }
    }

    fn terminal_is_empty(&self) -> bool { self.components.terminal_is_empty() && self.instances.terminal_is_empty() }
}

impl AssemblyValidation {
    fn advance(&mut self, scene: &RemodelingSnapshot, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let demand = self.demands(scene, effect.grant().maximum_copy_bytes)?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_depth < demand.depth || effect.maximum_work_units() == 0 || !effect.performed(1)? {
            return Ok(Default::default());
        }
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let Some(assembly) = &scene.component_assembly else { self.stage = Stage::Verified; return Ok(progress); };
        let component_id = |index: usize| assembly.components[index].id.as_str();
        let instance_id = |index: usize| assembly.instances[index].id.as_str();
        self.stage = match &mut self.stage {
            Stage::Schema => {
                if assembly.schema != REMODELING_COMPONENT_ASSEMBLY_SCHEMA { return Err(invalid("invalid assembly schema")); }
                *self.components.value = Some(allocate_empty_vec(assembly.components.len(), effect.actual())?);
                Stage::Components(0)
            }
            Stage::Components(row) => {
                let Some(component) = assembly.components.get(*row) else {
                    self.stage = Stage::ComponentIds(HeapSortCursor::new(assembly.components.len()));
                    return Ok(progress);
                };
                if !identifier(&component.id) || !identifier(&component.name) { return Err(invalid("invalid component identifier")); }
                component.mesh_artifact(&scene.durable_artifacts).map_err(invalid)?;
                self.components.value.as_mut().expect("assembly checked its schema").push(*row);
                self.mesh = MeshDurableValidation::default();
                Stage::Mesh { component: *row, leaf: 0 }
            }
            Stage::Mesh { component, leaf } => {
                let artifact = assembly.components[*component].mesh_artifact(&scene.durable_artifacts).map_err(invalid)?;
                match artifact.chunks.get(*leaf) {
                    Some(chunk) => {
                        self.mesh.accept_leaf(chunk).ok_or_else(|| invalid("invalid component mesh leaf"))?;
                        Stage::Mesh { component: *component, leaf: *leaf + 1 }
                    }
                    None if self.mesh.is_valid() => Stage::Components(*component + 1),
                    None => return Err(invalid("incomplete component mesh")),
                }
            }
            Stage::ComponentIds(cursor) => {
                if !sort_turn(cursor, self.components.value.as_mut().expect("assembly checked its components"), component_id)? { return Ok(progress); }
                Stage::UniqueComponents(1)
            }
            Stage::UniqueComponents(row) => {
                let order = self.components.value.as_ref().expect("assembly sorted its components");
                match order.get(*row) {
                    Some(&right) => {
                        if component_id(order[*row - 1]) == component_id(right) { return Err(invalid("duplicate component identifier")); }
                        Stage::UniqueComponents(*row + 1)
                    }
                    None => {
                        *self.instances.value = Some(allocate_empty_vec(assembly.instances.len(), effect.actual())?);
                        Stage::Instances(0)
                    }
                }
            }
            Stage::Instances(row) => {
                let Some(instance) = assembly.instances.get(*row) else {
                    self.stage = Stage::InstanceIds(HeapSortCursor::new(assembly.instances.len()));
                    return Ok(progress);
                };
                if !identifier(&instance.id) || !identifier(&instance.component_id) {
                    return Err(invalid("invalid occurrence identifier"));
                }
                instance.validate_transform().map_err(invalid)?;
                Stage::InstanceComponent { row: *row, first: 0, end: assembly.components.len() }
            }
            Stage::InstanceComponent { row, first, end } => {
                if first == end { return Err(invalid("occurrence refers to an unknown component")); }
                let order = self.components.value.as_ref().expect("assembly sorted its components");
                let middle = *first + (*end - *first) / 2;
                let wanted = assembly.instances[*row].component_id.as_str();
                match component_id(order[middle]).cmp(wanted) {
                    std::cmp::Ordering::Less => Stage::InstanceComponent { row: *row, first: middle + 1, end: *end },
                    std::cmp::Ordering::Greater => Stage::InstanceComponent { row: *row, first: *first, end: middle },
                    std::cmp::Ordering::Equal => {
                        self.instances.value.as_mut().expect("assembly admitted its occurrences").push(*row);
                        Stage::Instances(*row + 1)
                    }
                }
            }
            Stage::InstanceIds(cursor) => {
                if !sort_turn(cursor, self.instances.value.as_mut().expect("assembly checked its occurrences"), instance_id)? { return Ok(progress); }
                Stage::UniqueInstances(1)
            }
            Stage::UniqueInstances(row) => {
                let order = self.instances.value.as_ref().expect("assembly sorted its occurrences");
                match order.get(*row) {
                    Some(&right) => {
                        if instance_id(order[*row - 1]) == instance_id(right) { return Err(invalid("duplicate occurrence identifier")); }
                        Stage::UniqueInstances(*row + 1)
                    }
                    None => Stage::Verified,
                }
            }
            Stage::Verified => Stage::Verified,
        };
        progress.retained_capacity_bytes = effect.actual().unwrap_or(0);
        Ok(progress)
    }
}
