//! 🧾️ Conversions and registry: the point and vector conversions with the native direction check, the entity labels and roots and the entity registry of the session. See [`super`].
use super::*;
use semio_framework_3d_brep_mesh_io::PrimitivePreviewJob;
// #region 🧮Convert
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn pnt(v: EVec3) -> Pnt3 {
    Pnt3::new(v[0], v[1], v[2])
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn evec(p: Pnt3) -> EVec3 {
    [p.x, p.y, p.z]
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn vec3(v: EVec3) -> NativeVec3 {
    NativeVec3::new(v[0], v[1], v[2])
}
/// 🧭️ Refuses a direction argument that has no direction (zero or non-finite length) instead of substituting one.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn require_direction(label: &str, value: EVec3) -> Result<(), BrepError> {
    require_finite_vector(label, value)?;
    if vec3(value).normalized().is_some() {
        return Ok(());
    }
    Err(BrepError::InvalidInput(format!("{label} must be a non-zero direction, got {value:?}")))
}
// #endregion 🧮Convert

// #region 🧮Registry
/// 🏷️ The [`PersistentLabel`] a live [`Entity`] resolves to — the identity [`BrepRegistry::mint`] hashes a
/// handle from. Vertex/Edge/Face/🐚️Shell/Solid read it back out of the `Body` arena entry they wrap
/// (stable for the entity's whole lifetime, independent of when/how often it's registered); the
/// other variants carry a label they were stamped with at registration time (see [`Entity`]'s own
/// docstring for why).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn label_of_entity(body: &Body, entity: &Entity) -> Option<PersistentLabel> {
    match entity {
        Entity::Vertex(id) => body.vertices.get(*id).map(|v| v.label),
        Entity::Edge(id) => body.edges.get(*id).map(|e| e.label),
        Entity::Face(id) => body.faces.get(*id).map(|f| f.label),
        Entity::Shell(id) => body.shells.get(*id).map(|s| s.label),
        Entity::Solid(id, _) => body.solids.get(*id).map(|s| s.label),
        Entity::Wire(_, label) | Entity::Compound(_, label) | Entity::Curve(_, label) | Entity::Surface(_, label) => Some(*label),
    }
}

/// 🌐️ Revision-bound ownership of a published transverse sphere difference.
#[derive(Clone, Copy)]
pub struct SphereCutOwnership { owner: usize, revision: u64, solid: SolidId, first_label: u64 }

/// 🧵️ The analytic purpose of a published sphere-difference edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SphereCutEdge { Intersection, Seam, Pole }

impl SphereCutOwnership {
    /// 🧊️ Identifies the solid bound to this proof.
    pub fn solid(&self) -> SolidId { self.solid }

    fn source<'a>(&self, registry: &'a BrepRegistry, handle: &str) -> Option<semio_framework_3d_brep_representation::contract::SphericalCaps> {
        if self.owner != std::ptr::from_ref(registry) as usize || self.revision != registry.shape_mutation_revision { return None; }
        let (solid, SolidProvenance::SphericalCaps(shape, first)) = registry.preview_provenance(handle)? else { return None; };
        (solid == self.solid && *first == self.first_label && !shape.is_disk(1) && shape.is_inward(1) && shape.band(0).2 && shape.band(1).2).then_some(*shape)
    }

    /// 🎨️ Reads the operand ordinal of an owned face label.
    pub fn face_source(&self, registry: &BrepRegistry, handle: &str, label: u64) -> Option<u8> {
        let shape = self.source(registry, handle)?;
        let first = self.first_label.checked_add((shape.vertex_count() + shape.edge_count()) as u64)?;
        match label.checked_sub(first)? { 0 => Some(0), 1 => Some(1), _ => None }
    }

    /// 🧵️ Distinguishes the physical intersection from parametrization edges.
    pub fn edge_kind(&self, registry: &BrepRegistry, handle: &str, label: u64) -> Option<SphereCutEdge> {
        let shape = self.source(registry, handle)?;
        let first = self.first_label.checked_add(shape.vertex_count() as u64)?;
        match label.checked_sub(first)? { 0 => Some(SphereCutEdge::Intersection), 1 | 3 => Some(SphereCutEdge::Seam), 2 | 4 => Some(SphereCutEdge::Pole), _ => None }
    }

    /// ⭕️ Reads the exact circle center, axis and radius from the retained analytic recipe.
    pub fn intersection(&self, registry: &BrepRegistry, handle: &str) -> Option<([f64; 3], [f64; 3], f64)> {
        let shape = self.source(registry, handle)?;
        let frame = shape.rim_frame();
        Some((frame.origin.to_array(), frame.z.to_array(), shape.rim_radius(false)))
    }
}

impl BrepRegistry {
    /// 🏗️ Mints a handle deterministic in `(kind, entity's PersistentLabel)` — never a counter —
    /// so registering the *same* labelled entity again (e.g. two `deconstruct` calls on an
    /// untouched shape) always yields byte-identical handles. Panics only if `entity` carries no
    /// resolvable label, which would mean a caller minted against an id it never actually inserted
    /// into `self.body` — a caller bug, not a runtime condition to recover from.
    pub fn mint(&mut self, kind: GeometryKind, entity: Entity) -> GeometryHandle {
        let label = label_of_entity(&self.body, &entity).expect("entity must carry a resolvable PersistentLabel");
        let payload = format!("{kind:?}:{}", label.0);
        let handle = GeometryHandle(semio_framework_hash::hash_bytes(payload.as_bytes()));
        self.live.insert(handle.as_str().to_string(), entity);
        self.advance_live_revision();
        handle
    }

    pub fn register_solid(&mut self, solid: SolidId) -> GeometryHandle {
        self.mint(GeometryKind::Solid, Entity::Solid(solid, None))
    }
    pub fn register_solid_primitive(&mut self, solid: SolidId, primitive: SolidPrimitive) -> GeometryHandle {
        self.mint(GeometryKind::Solid, Entity::Solid(solid, Some(SolidProvenance::Primitive(PrimitiveProvenance { primitive, preview_first_label: None, nurbs_cuboid: false }))))
    }

    /// 🧷️ Borrows proof that the original live geometry still has its constructor's exact topology.
    pub fn live_solid_primitive(&self, handle: &str) -> Option<SolidPrimitive> {
        let (_,SolidProvenance::Primitive(source))=self.preview_provenance(handle)? else {return None;};
        Some(source.primitive)
    }
    /// ⚖️ Borrows the exact measure certified for the original constructed solid.
    pub fn live_certified_volume(&self, handle: &str) -> Option<f64> {
        self.preview_provenance(handle)?.1.volume()
    }
    /// 🌗️ Returns exact boundary area and world centroid from live curved-solid proofs.
    pub fn live_curved_solid_properties(&self, handle: &str) -> Option<(f64, Pnt3)> {
        match *self.preview_provenance(handle)?.1 {
            SolidProvenance::SphericalShell(shape, _) => Some((shape.area(), shape.center_of_mass())),
            SolidProvenance::SphericalCaps(shape, _) => Some((shape.area(), shape.center_of_mass())),
            SolidProvenance::SphericalTorusCut(shape, _) => Some((shape.area(), shape.frame.origin)),
            SolidProvenance::SphericalCornerBox(shape, _) => Some((shape.area(), shape.center_of_mass())),
            SolidProvenance::RoundedBox(shape, _) => Some((shape.area(), Pnt3::from_array(shape.center()))),
            SolidProvenance::Annular(shape, _) => Some((shape.area(), shape.center_of_mass())),
            SolidProvenance::Frustum(shape, _) => Some((shape.area(), shape.center_of_mass())),
            _ => None,
        }
    }
    /// 📐️ Returns the exact boundary area of a live circular prism.
    pub fn live_circular_prism_area(&self,handle:&str)->Option<f64>{
        match self.preview_provenance(handle)?.1 {
            SolidProvenance::CircularPrism(shape,_)=>Some(shape.area()),
            _=>None,
        }
    }
    /// 🌐️ Binds a transverse two-sphere difference to this registry and shape revision.
    pub fn live_sphere_cut_ownership(&self, handle: &str) -> Option<SphereCutOwnership> {
        let (solid, SolidProvenance::SphericalCaps(shape, first_label)) = self.preview_provenance(handle)? else { return None; };
        if shape.is_disk(1) || !shape.is_inward(1) || !shape.band(0).2 || !shape.band(1).2 { return None; }
        Some(SphereCutOwnership { owner: std::ptr::from_ref(self) as usize, revision: self.shape_mutation_revision, solid, first_label: *first_label })
    }

    /// 🔎️ Exposes the exact bore certificate only while the original native solid is live.
    pub fn live_bore_preview(&self, handle: &str) -> Option<(SolidId, BorePreviewSource)> {
        let (id,SolidProvenance::Bore(source))=self.preview_provenance(handle)? else {return None;};
        Some((id,*source))
    }
    /// 🌗️ Borrows only a live inward two-sphere cut certificate.
    pub fn live_sphere_cut_preview(&self, handle:&str)->Option<(SolidId,semio_framework_3d_brep_representation::contract::SphericalCaps)>{
        let (id,SolidProvenance::SphericalCaps(shape,_))=self.preview_provenance(handle)? else{return None};
        (!shape.is_disk(1)&&shape.is_inward(1)).then_some((id,*shape))
    }
    pub(super) fn preview_provenance(&self,handle:&str)->Option<(SolidId,&SolidProvenance)>{
        let Entity::Solid(id,Some(proof))=self.live.get(handle)? else{return None;};
        self.body.solids.contains(*id).then_some((*id,proof))
    }
    /// 🧱️ Identifies a live orthogonal result with label-bound operand roles.
    pub fn live_orthogonal_cut_preview(&self, handle: &str) -> Option<SolidId> {
        let (id, SolidProvenance::Orthogonal(cells)) = self.preview_provenance(handle)? else { return None; };
        cells.has_face_roles().then_some(id)
    }
    /// 🔢️ Reads the ordered cutter count of a live certified orthogonal cut.
    pub fn live_orthogonal_cut_cutter_count(&self, handle: &str) -> Option<u8> {
        let (_, SolidProvenance::Orthogonal(cells)) = self.preview_provenance(handle)? else { return None; };
        cells.has_face_roles().then(|| cells.cutter_count()).flatten()
    }

    /// 🎨️ Reads a live orthogonal face source ordinal by persistent label.
    pub fn live_orthogonal_cut_face_source(&self, handle: &str, label: u64) -> Option<u8> {
        let (_, SolidProvenance::Orthogonal(cells)) = self.preview_provenance(handle)? else { return None; };
        cells.face_source(label)
    }

    /// 🎨️ Reads a live orthogonal edge source ordinal by persistent label.
    pub fn live_orthogonal_cut_edge_source(&self, handle: &str, label: u64) -> Option<u8> {
        let (_, SolidProvenance::Orthogonal(cells)) = self.preview_provenance(handle)? else { return None; };
        cells.edge_source(label)
    }

    /// 🎨️ Reads an orthogonal face's certified source by persistent label.
    pub fn live_orthogonal_cut_face_role(&self, handle: &str, label: u64) -> Option<semio_framework_3d_brep_boolean::certified_boundaries::OrthogonalFaceRole> {
        let (_, SolidProvenance::Orthogonal(cells)) = self.preview_provenance(handle)? else { return None; };
        cells.face_role(label)
    }

    /// 🎨️ Reads a certified orthogonal edge role by persistent label.
    pub fn live_orthogonal_cut_edge_role(&self, handle: &str, label: u64) -> Option<semio_framework_3d_brep_boolean::certified_boundaries::OrthogonalFaceRole> {
        let (_, SolidProvenance::Orthogonal(cells)) = self.preview_provenance(handle)? else { return None; };
        cells.edge_role(label)
    }

    /// 📐️ Reads whether a certified orthogonal edge is a geometric feature.
    pub fn live_orthogonal_cut_edge_is_feature(&self, handle: &str, label: u64) -> Option<bool> {
        let (_, SolidProvenance::Orthogonal(cells)) = self.preview_provenance(handle)? else { return None; };
        cells.edge_is_feature(label)
    }

    /// 🌉️ Uses the live constructor proof to select the funded native preview recipe.
    pub fn admit_live_primitive_preview(&self,handle:&str,tolerance:f64)->Result<Option<PrimitivePreviewJob>,ValueError>{
        let Some((id,proof))=self.preview_provenance(handle)else{return Ok(None);};
        match *proof{
            SolidProvenance::Primitive(source)=>match source.preview_first_label{
                Some(label)=>PrimitivePreviewJob::new(id,source.primitive,label,tolerance),
                None=>return Ok(None),
            },
            SolidProvenance::Bore(source)=>PrimitivePreviewJob::new_bore(id,source,tolerance),
            SolidProvenance::CircularPrism(source,label)=>PrimitivePreviewJob::new_circular_prism(id,source,label,tolerance),
            SolidProvenance::Frustum(source,label)=>PrimitivePreviewJob::new_frustum(id,source,label,tolerance),
            SolidProvenance::TorusSector(source,label)=>PrimitivePreviewJob::new_sector(id,source,label,tolerance),
            SolidProvenance::Annular(source,label)=>PrimitivePreviewJob::new_annular(id,source,label,tolerance),
            SolidProvenance::SphericalShell(source,label)=>PrimitivePreviewJob::new_spherical_shell(id,source,label,tolerance),
            SolidProvenance::SphericalCaps(source,label)=>PrimitivePreviewJob::new_spherical_caps(id,source,label,tolerance),
            SolidProvenance::SphericalTorusCut(source,label)=>PrimitivePreviewJob::new_spherical_torus_cut(id,source,label,tolerance),
            SolidProvenance::SphericalCornerBox(source,label)=>PrimitivePreviewJob::new_spherical_corner_box(id,source,label,tolerance),
            SolidProvenance::RoundedBox(source,label)=>PrimitivePreviewJob::new_rounded_box(id,source,label,tolerance),
            _=>return Ok(None),
        }.map(Some)
    }
    /// 🧷️ Checks that the charged preview still owns its original constructor proof.
    pub fn live_primitive_preview_matches(&self,handle:&str,job:&PrimitivePreviewJob)->bool{
        let Some((id,proof))=self.preview_provenance(handle)else{return false;};
        if id!=job.source(){return false;}
        match proof{
            SolidProvenance::Primitive(source)=>source.preview_first_label.is_some()&&job.is_analytic_primitive(),
            SolidProvenance::Bore(_)=>job.is_bore(),
            SolidProvenance::CircularPrism(..)=>job.is_circular_prism(),
            SolidProvenance::Frustum(..)=>job.is_frustum(),
            SolidProvenance::TorusSector(..)=>job.is_sector(),
            SolidProvenance::Annular(..)=>job.is_annular(),
            SolidProvenance::SphericalShell(..)=>job.is_spherical_shell(),
            SolidProvenance::SphericalCaps(..)=>job.is_spherical_caps(),
            SolidProvenance::SphericalTorusCut(..)=>job.is_spherical_torus_cut(),
            SolidProvenance::SphericalCornerBox(..)=>job.is_spherical_corner_box(),
            SolidProvenance::RoundedBox(..)=>job.is_rounded_box(),
            _=>false,
        }
    }
    pub fn invalidate_solid_primitive(&mut self, handle: &str) {
        self.shape_mutation_revision = self.shape_mutation_revision.checked_add(1).expect("native shape mutation revision");
        if let Some(Entity::Solid(_, primitive)) = self.live.get_mut(handle) {
            if primitive.take().is_some() { self.advance_live_revision(); }
        }
    }

    pub fn register_face(&mut self, face: FaceId) -> GeometryHandle {
        self.mint(GeometryKind::Face, Entity::Face(face))
    }
    pub fn register_shell(&mut self, shell: ShellId) -> GeometryHandle {
        self.mint(GeometryKind::Shell, Entity::Shell(shell))
    }
    /// 🧩️ `solids` (already registered elsewhere) bundled behind one fresh-labelled compound
    /// handle — the compound's label is its own, not shared with any member solid's.
    pub fn register_compound(&mut self, solids: Vec<SolidId>) -> GeometryHandle {
        let label = self.body.new_label();
        self.mint(GeometryKind::Compound, Entity::Compound(solids, label))
    }
    /// 🧩️ A `Wire` bundles arena ids but has no [`Body`]-stored identity of its own, so it is
    /// stamped with a fresh label at registration time (see [`Entity`]'s own docstring).
    pub fn register_wire(&mut self, wire: Wire) -> GeometryHandle {
        let label = self.body.new_label();
        self.mint(GeometryKind::Wire, Entity::Wire(wire, label))
    }
    /// 🧩️ A bare `Curve3` built via one of the curve constructors never enters `body.curves3`
    /// (only a curve reached through an `Edge` does), so it too is stamped with a fresh label.
    pub fn register_curve(&mut self, curve: Curve3) -> GeometryHandle {
        let label = self.body.new_label();
        self.mint(GeometryKind::Curve, Entity::Curve(curve, label))
    }
    /// 🧩️ Mirror of [`Self::register_curve`] for a bare `Surface`.
    pub fn register_surface(&mut self, surface: Surface) -> GeometryHandle {
        let label = self.body.new_label();
        self.mint(GeometryKind::Surface, Entity::Surface(surface, label))
    }

    pub fn entity(&self, handle: &GeometryHandle) -> Result<&Entity, BrepError> {
        self.live.get(handle.as_str()).ok_or_else(|| BrepError::MissingHandle(handle.as_str().to_string()))
    }

    /// ♻️ [`semio_framework_3d_brep_representation::topology::EntityRef`] roots for every entity currently kept alive by a live
    /// handle — the protection set [`Body::reachable_from`] walks before [`Body::compact`] frees
    /// anything, so `dispose`/`retain` never reclaim geometry a surviving handle still needs. A
    /// `Wire`'s member edges/vertices are included even though the wire itself isn't a `Body` root,
    /// since nothing else would otherwise keep them alive while the wire handle is live.
    fn live_roots(&self) -> Vec<EntityRef> {
        self.live.values().flat_map(entity_roots).collect()
    }

    /// ♻️ Frees every arena entity no surviving live handle still reaches — the GC step `dispose`
    /// and `retain` both run after touching `self.live`.
    /// ⚠️ A live entry whose entity no longer RESOLVES is dropped first, and that ordering is the
    /// whole point. A stale `(index, generation)` marks its own id into the protection set while the
    /// arena's CURRENT id for that index is a different generation — so the compactor, seeing the
    /// live id absent, frees a perfectly good entity, whose own handle then goes stale in turn. One
    /// stale entry therefore eats the store one compaction at a time; measured as a boolean operator
    /// answering `missing entity: solid solid-9-0` for a box whose handle every later evaluation
    /// still named, which emptied the preview of every example built on it
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️slider-reevaluation-correctness-2026-09-15.md`).
    pub fn compact_unreachable(&mut self) {
        if self.pending_mutations.count()>0||self.unpublished_topology!=0 {return;}
        let body = &self.body;
        let mut changed=false;for slot in 0..self.live.slot_count() {if let Some(original)=self.live.extract_slot_if(slot,|_,entity|label_of_entity(body,entity).is_some()){drop(original);changed=true;}}if changed{self.advance_live_revision();}
        let roots = self.live_roots();
        let keep = self.body.reachable_from(&roots);
        self.body.compact(keep);
    }

    pub fn solid_id(&self, handle: &GeometryHandle) -> Result<SolidId, BrepError> {
        match self.entity(handle)? {
            Entity::Solid(id, _) => Ok(*id),
            _ => Err(BrepError::InvalidInput(format!("{} is not a solid", handle.as_str()))),
        }
    }
    pub fn face_id(&self, handle: &GeometryHandle) -> Result<FaceId, BrepError> {
        match self.entity(handle)? {
            Entity::Face(id) => Ok(*id),
            _ => Err(BrepError::InvalidInput(format!("{} is not a face", handle.as_str()))),
        }
    }
    pub fn wire_ref(&self, handle: &GeometryHandle) -> Result<&Wire, BrepError> {
        match self.entity(handle)? {
            Entity::Wire(w, _) => Ok(w),
            _ => Err(BrepError::InvalidInput(format!("{} is not a wire", handle.as_str()))),
        }
    }
    pub fn curve_ref(&self, handle: &GeometryHandle) -> Result<&Curve3, BrepError> {
        match self.entity(handle)? {
            Entity::Curve(c, _) => Ok(c),
            _ => Err(BrepError::InvalidInput(format!("{} is not a curve", handle.as_str()))),
        }
    }
    pub fn surface_ref(&self, handle: &GeometryHandle) -> Result<&Surface, BrepError> {
        match self.entity(handle)? {
            Entity::Surface(s, _) => Ok(s),
            _ => Err(BrepError::InvalidInput(format!("{} is not a surface", handle.as_str()))),
        }
    }
    pub fn edge_id(&self, handle: &GeometryHandle) -> Result<EdgeId, BrepError> {
        match self.entity(handle)? {
            Entity::Edge(id) => Ok(*id),
            _ => Err(BrepError::InvalidInput(format!("{} is not an edge", handle.as_str()))),
        }
    }
}

/// ♻️ The arena roots ONE live handle's entity keeps alive — the unit both the GC's protection set
/// ([`BrepRegistry::live_roots`]) and the per-shape validation scope are built
/// from, so a shape's reach means exactly the same thing to both.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn entity_roots(entity: &Entity) -> Vec<EntityRef> {
    match entity {
        Entity::Vertex(id) => vec![EntityRef::Vertex(*id)],
        Entity::Edge(id) => vec![EntityRef::Edge(*id)],
        Entity::Face(id) => vec![EntityRef::Face(*id)],
        Entity::Shell(id) => vec![EntityRef::Shell(*id)],
        Entity::Solid(id, _) => vec![EntityRef::Solid(*id)],
        Entity::Compound(solids, _) => solids.iter().map(|solid| EntityRef::Solid(*solid)).collect(),
        Entity::Wire(wire, _) => wire.members.iter().map(|(edge, _)| EntityRef::Edge(*edge)).chain(wire.vertices.iter().map(|vertex| EntityRef::Vertex(*vertex))).collect(),
        Entity::Curve(_, _) | Entity::Surface(_, _) => Vec::new(),
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn entity_tag(e: &Entity) -> String {
    match e {
        Entity::Vertex(id) => format!("v{id}"),
        Entity::Edge(id) => format!("e{id}"),
        Entity::Wire(w, _) => format!("w{}", w.members.len()),
        Entity::Face(id) => format!("f{id}"),
        Entity::Shell(id) => format!("sh{id}"),
        Entity::Solid(id, _) => format!("s{id}"),
        Entity::Compound(solids, _) => format!("cp{}", solids.len()),
        Entity::Curve(_, _) => "c".into(),
        Entity::Surface(_, _) => "S".into(),
    }
}
// #endregion 🧮Registry
