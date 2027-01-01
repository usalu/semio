//! 🧺️ Native B-Rep arena and registry state.

use super::*;

pub use semio_framework_3d_brep_solid_transaction::{PrimitiveProvenance, SolidProvenance};

/// 🧠 One live registry entry. Vertex/Edge/Face/🐚️Shell/Solid wrap the arena id whose own
/// [`semio_framework_3d_brep_representation::topology::history::PersistentLabel`]
/// [`label_of_entity`] resolves through; Wire/Curve/Surface/Compound carry no arena identity of
/// their own (a `Wire` bundles arena ids but isn't itself stored in `Body`; a bare `Curve3`/
/// `Surface` constructed via `register_curve`/`register_surface` never enters `body.curves3`/
/// `body.surfaces` either) so each instance is stamped with its own fresh label at registration
/// time instead.
#[derive(Clone)]
#[derive(semio_framework_value::RetireOwned)]
pub enum Entity {
    Vertex(VertexId),
    Edge(EdgeId),
    Wire(Wire, PersistentLabel),
    Face(FaceId),
    Shell(ShellId),
    Solid(SolidId, Option<SolidProvenance>),
    Compound(Vec<SolidId>, PersistentLabel),
    Curve(Curve3, PersistentLabel),
    Surface(Surface, PersistentLabel),
}


static NEXT_REGISTRY_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

/// 🧠 Live topology and entity handles of one B-Rep session.
pub struct BrepRegistry {
    pub(super) identity: usize,
    pub body: Body,
    pub live: semio_framework_mesh_engine::HistoryFoldIndex<String, Entity>,
    pub pending_mutations: PendingMutations,
    pub unpublished_topology: usize,
    pub live_revision:u64,
    pub shape_mutation_revision:u64,
}

semio_framework_value::artifact_retire_struct!(BrepRegistry {identity,body,live,pending_mutations,unpublished_topology,live_revision,shape_mutation_revision});

impl Default for BrepRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// 🧵️ The edges of `body` that bound no face, chained into wires: a wire runs on while the next edge starts where the
/// one before ends, and is closed when it returns to its first vertex.
fn free_wires(body: &Body) -> Vec<Wire> {
    let bounding: std::collections::HashSet<_> = body.coedges.iter().map(|(_, coedge)| coedge.edge).collect();
    let mut wires: Vec<Wire> = Vec::new();
    for (id, edge) in body.edges.iter().filter(|(id, _)| !bounding.contains(id)) {
        match wires.last_mut() {
            Some(wire) if !wire.closed && wire.vertices.last() == Some(&edge.v0) => {
                wire.members.push((id, true));
                wire.closed = wire.vertices.first() == Some(&edge.v1);
                if !wire.closed {
                    wire.vertices.push(edge.v1);
                }
            }
            _ if edge.v0 == edge.v1 => wires.push(Wire { members: vec![(id, true)], vertices: vec![edge.v0], closed: true }),
            _ => wires.push(Wire { members: vec![(id, true)], vertices: vec![edge.v0, edge.v1], closed: false }),
        }
    }
    wires
}

impl BrepRegistry {
    /// 📸️ Read-only mathematical topology for an owner-supplied format codec.
    pub fn representation(&self) -> &Body { &self.body }
    /// 🧊️ Resolves a live solid without exposing handle registry mutation.
    pub fn geometry_solid(&self, handle: &GeometryHandle) -> Result<SolidId,BrepError> { self.solid_id(handle) }
    /// 🧱️ Resolves a live solid, or every solid root of a live compound.
    pub fn geometry_solids(&self, handle: &GeometryHandle) -> Result<Vec<SolidId>,BrepError> {
        match self.entity(handle)? {
            Entity::Compound(solids, _) => Ok(solids.clone()),
            _ => self.solid_id(handle).map(|solid| vec![solid]),
        }
    }
    /// 📥️ Merges mathematical topology while preserving every prior live handle.
    pub fn merge_representation(&mut self, imported: Body) -> Vec<GeometryHandle> {
        let solids = imported.solids.ids().collect::<Vec<_>>();
        let owned_shells: std::collections::HashSet<_> = imported.solids.iter().flat_map(|(_, solid)| std::iter::once(solid.outer).chain(solid.inners.iter().copied())).collect();
        let shells = imported.shells.ids().filter(|id| !owned_shells.contains(id)).collect::<Vec<_>>();
        let shelled: std::collections::HashSet<_> = imported.shells.iter().flat_map(|(_, shell)| shell.faces.iter().copied()).collect();
        let faces = imported.faces.ids().filter(|id| !shelled.contains(id)).collect::<Vec<_>>();
        let wires = free_wires(&imported);
        let map = self.body.merge(&imported);
        let mut roots = solids.into_iter().map(|id| self.register_solid(map.solids[&id])).collect::<Vec<_>>();
        roots.extend(shells.into_iter().map(|id| self.register_shell(map.shells[&id])));
        roots.extend(faces.into_iter().map(|id| self.register_face(map.faces[&id])));
        for wire in wires {
            let members = wire.members.iter().map(|(edge, forward)| (map.edges[edge], *forward)).collect();
            let vertices = wire.vertices.iter().map(|vertex| map.vertices[vertex]).collect();
            roots.push(self.register_wire(Wire { members, vertices, closed: wire.closed }));
        }
        roots
    }

    /// 🪪️ Enumerates registered handles for explicit session operation claims.
    pub fn live_handles(&self) -> std::collections::HashSet<String> { self.live.keys().cloned().collect() }

    /// 🏗️ Empty native kernel session.
    pub fn new() -> Self {
        Self { identity: NEXT_REGISTRY_ID.fetch_update(std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed, |id| id.checked_add(1)).expect("registry identity exhausted"), body: Body::new(), live: semio_framework_mesh_engine::HistoryFoldIndex::new(), pending_mutations: PendingMutations::default(),unpublished_topology:0,live_revision:0,shape_mutation_revision:0 }
    }
}
// #endregion 🔖️Types

impl BrepRegistry {
    pub fn advance_live_revision(&mut self){self.live_revision=self.live_revision.checked_add(1).expect("original live registry revision overflow");}
    pub fn retention_source_revision(&self)->(u64,u64){(self.live_revision,self.body.labels.next())}
    /// 👀️ Borrows the original live registry without constructing a handle owner.
    pub fn contains_live_handle(&self,handle:&str)->bool{self.live.get(handle).is_some()}
    pub fn original_query_entity(&self, handle: &str) -> Result<&Entity, ValueError> {
        if handle.len() != 64 {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "geometry query requires a canonical live handle"));
        }
        self.live.get(handle).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "geometry query requires a live handle"))
    }

    /// 🧷️ Borrows a registered analytic support and any owning edge's parameter trim.
    pub fn original_intersection_curve(&self, handle: &str) -> Result<(&Curve3, Option<(f64, f64)>), ValueError> {
        match self.original_query_entity(handle)? {
            Entity::Curve(curve, _) => Ok((curve, None)),
            Entity::Edge(id) => {
                let edge = self.body.edges.get(*id).ok_or_else(|| ValueError::invariant("live edge record is missing"))?;
                let curve = self.body.curves3.get(edge.curve).ok_or_else(|| ValueError::invariant("live edge curve is missing"))?;
                Ok((curve, Some(edge.range)))
            }
            _ => Err(ValueError::literal(ValueRefusalKind::InvalidValue, "curve intersection requires original curves or edges")),
        }
    }

    /// 📦️ Borrows what an exact exchange writes: the certified solid, or the solids of a compound.
    pub fn original_exchange_solids(&self, handle: &str) -> Result<&[SolidId], ValueError> {
        match self.original_query_entity(handle)? {
            Entity::Solid(id, Some(_)) => Ok(std::slice::from_ref(id)),
            Entity::Compound(solids, _) if !solids.is_empty() => Ok(solids),
            _ => Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "original exchange requires a certified solid or a compound of solids")),
        }
    }

    /// 🪜️ Quotes the registered handle and any edge and supporting curve arena paths.
    pub fn original_intersection_curve_depth(&self, handle: &str) -> Result<usize, ValueError> {
        let depth = self.tessellation_source_depth_demand(handle)?;
        let Entity::Edge(id) = self.original_query_entity(handle)? else { return Ok(depth); };
        let edge = self.body.edges.get(*id).ok_or_else(|| ValueError::invariant("live edge record is missing"))?;
        Ok(depth.max(self.body.edges.next_remove_depth_demand(*id)?)
            .max(self.body.curves3.next_remove_depth_demand(edge.curve)?))
    }

    /// 🧊️ Quotes the original borrowed handle index before cold query admission.
    pub fn tessellation_source_depth_demand(&self,source:&str)->Result<usize,semio_framework_value::ValueError>{self.live.next_contains_depth_demand(source)}

    /// 🌀️ Borrows a certified exact conic boundary from a live planar face.
    pub fn conic_face_boundary(&self, id:FaceId) -> Option<(&Curve3,EVec3,bool)> {
        semio_framework_3d_brep_solid_topology::complete_conic_boundary(&self.body,id)
    }
}
