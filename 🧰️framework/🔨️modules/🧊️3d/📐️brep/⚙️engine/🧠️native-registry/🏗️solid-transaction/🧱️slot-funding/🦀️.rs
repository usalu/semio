//! 🧱️ Funded insertion and removal of single unpublished topology slots.

use semio_framework_3d_brep_representation::arena::{ArenaId, Store};
use semio_framework_3d_brep_representation::topology::{Body, EntityRef};
use semio_framework_value::{RetainedCloneGrant as Grant, RetainedCloneProgress as Progress, RetirementDemand, ValueError};

pub fn store_demand<T, Id: ArenaId>(store: &Store<T, Id>) -> Result<RetirementDemand, ValueError> {
    Ok(RetirementDemand {
        capacity_bytes: store.next_insert_capacity_byte_demand(0)?,
        depth: store.next_insert_depth_demand()?,
        ..Default::default()
    })
}

pub fn store_insert<T, Id: ArenaId>(store: &mut Store<T, Id>, grant: Grant, value: impl FnOnce() -> T) -> Result<(Option<Id>, Progress), ValueError> {
    if store.next_insert_capacity_byte_demand(0)? != 0 {
        return store.reserve_insert_step(grant).map(|receipt| (None, receipt))
            .map_err(|(error, receipt)| error.with_retained_progress(receipt));
    }
    store.insert_reserved(value(), grant).map(|(id, receipt)| (Some(id), receipt)).map_err(|(error, _)| error)
}

macro_rules! each_entity {
    ($entity:expr, $action:ident) => {
        match $entity {
            EntityRef::Vertex(id) => $action!(vertices, id),
            EntityRef::Edge(id) => $action!(edges, id),
            EntityRef::Coedge(id) => $action!(coedges, id),
            EntityRef::Loop(id) => $action!(loops, id),
            EntityRef::Face(id) => $action!(faces, id),
            EntityRef::Shell(id) => $action!(shells, id),
            EntityRef::Solid(id) => $action!(solids, id),
            EntityRef::Curve3(id) => $action!(curves3, id),
            EntityRef::Curve2(id) => $action!(curves2, id),
            EntityRef::Surface(id) => $action!(surfaces, id),
        }
    };
}

pub fn topology_slot_depth(body: &Body, entity: EntityRef) -> Result<usize, ValueError> {
    macro_rules! depth { ($store:ident, $id:ident) => { body.$store.next_remove_depth_demand($id) }; }
    each_entity!(entity, depth)
}

pub fn remove_topology_slot(body: &mut Body, entity: EntityRef) {
    macro_rules! remove { ($store:ident, $id:ident) => { drop(body.$store.remove($id).expect("unpublished topology arena entry")) }; }
    each_entity!(entity, remove)
}
