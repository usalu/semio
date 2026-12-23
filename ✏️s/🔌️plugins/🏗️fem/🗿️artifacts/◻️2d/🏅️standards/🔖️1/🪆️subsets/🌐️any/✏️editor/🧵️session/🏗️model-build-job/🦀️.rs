//! 🏗️ Model build job: the bounded string helpers, the mounted identity and stages, the model build stages and the mounted model build with its stepping. See [`super`].

use super::*;

//#region 🔖️Contract
pub(super) fn bounded_string_capacities(owners: &[&String]) -> Result<usize, &'static [u8]> {
    owners.iter().try_fold(0usize, |total, owner| {
        if owner.capacity() > SESSION_MAXIMUM_STRING_BYTES {
            return Err(b"fem2d.session-string-owner-capacity" as &'static [u8]);
        }
        total.checked_add(owner.capacity()).ok_or(b"fem2d.session-string-owner-overflow" as &'static [u8])
    })
}

fn bounded_derived_string(owner: &String) -> Result<(), Vec<u8>> {
    if owner.capacity() > SESSION_MAXIMUM_STRING_BYTES {
        return Err(b"fem2d.session-derived-string-capacity".to_vec());
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct MountedIdentity {
    pub(super) app_instance_id: u32,
    pub(super) base_revision: semio_framework_job::RevisionId,
    pub(super) generation: semio_framework_job::Generation,
    pub(super) canonical_base_revision: [u8; 32],
    pub(super) operation: OperationId,
    pub(super) job: u64,
}

impl MountedIdentity {
    /// 🪢️ The child-job operation of this mounted analysis under the operation and generation the host bound to the running job
    /// (`StepContext::operation`/`generation`), which every bounded child checks on each step; the document identity only seeds it.
    pub(super) fn operation(self, operation: OperationId, generation: semio_framework_job::Generation) -> Operation {
        Operation::new(operation, self.base_revision, generation, self.operation.0.rotate_left(17) ^ self.base_revision.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MountedStage {
    PrepareGraph,
    Graph,
    PrepareDomain,
    Mesh,
    BuildModel,
    RetireRegion,
    PrepareAssembly,
    Assembly,
    BuildCsr,
    BuildLoads,
    PreparePcg,
    Pcg,
    RecoverReactions,
    SyncPcgVisual,
    PrepareBuckling,
    Eigen,
    CommitReady,
    PublishFinalVisual,
    Complete,
    Fault,
    Closing,
    Empty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ModelBuildStage {
    ReserveNodes,
    ReserveElements,
    ReserveSupports,
    ReserveRegionNodeIds,
    Nodes,
    NodeCommit,
    ElementStart,
    ElementEnd,
    ElementMaterial,
    ElementSection,
    ElementIdOwner,
    ElementStartOwner,
    ElementEndOwner,
    ElementCommit,
    Supports,
    SupportReserveDofs,
    SupportDofs,
    SupportCommit,
    RegionNodeCoordinate,
    RegionNodeIdReserve,
    RegionNodeIdWrite,
    RegionNodeId,
    RegionNodeModelOwner,
    RegionNodeCommit,
    RegionElementMaterial,
    RegionElementIdReserve,
    RegionElementIdOwner,
    RegionElementIdentity,
    RegionElementNodeOwner,
    RegionElementCommit,
    Complete,
}

pub(super) struct MountedModelBuild {
    pub(super) stage: ModelBuildStage,
    pub(super) node_cursor: usize,
    pub(super) element_cursor: usize,
    pub(super) support_cursor: usize,
    pub(super) region_point_cursor: usize,
    pub(super) region_cursor: usize,
    pub(super) region_triangle_cursor: usize,
    pub(super) lookup_cursor: usize,
    pub(super) resolved_material: usize,
    pub(super) resolved_section: usize,
    pub(super) pending_region_id: Option<String>,
    pub(super) pending_node_id: Option<String>,
    pub(super) pending_element_id: Option<String>,
    pub(super) pending_element_start: Option<String>,
    pub(super) pending_element_end: Option<String>,
    pub(super) pending_support: Option<MountedAnalysisSupport>,
    pub(super) pending_region_element_id: Option<String>,
    pub(super) pending_region_element_nodes: [Option<String>; 3],
    pub(super) pending_region_element_node_cursor: usize,
    pub(super) pending_region_insert: bool,
    pub(super) mesh: Option<TriMesh2>,
    pub(super) region_node_ids: Vec<String>,
    pub(super) model: MountedAnalysisModel,
    pub(super) close_lane: u8,
}

impl MountedModelBuild {
    pub(super) fn new(mesh: Option<TriMesh2>) -> Self {
        Self {
            stage: ModelBuildStage::ReserveNodes,
            node_cursor: 0,
            element_cursor: 0,
            support_cursor: 0,
            region_point_cursor: 0,
            region_cursor: 0,
            region_triangle_cursor: 0,
            lookup_cursor: 0,
            resolved_material: 0,
            resolved_section: 0,
            pending_region_id: None,
            pending_node_id: None,
            pending_element_id: None,
            pending_element_start: None,
            pending_element_end: None,
            pending_support: None,
            pending_region_element_id: None,
            pending_region_element_nodes: std::array::from_fn(|_| None),
            pending_region_element_node_cursor: 0,
            pending_region_insert: false,
            mesh,
            region_node_ids: Vec::new(),
            model: MountedAnalysisModel::new(),
            close_lane: 0,
        }
    }

    pub(super) fn step_one(&mut self, snapshot: &Fem2dSnapshot) -> Result<bool, Vec<u8>> {
        let mesh_points = self.mesh.as_ref().map_or(0, |mesh| mesh.points.len());
        let mesh_triangles = self.mesh.as_ref().map_or(0, |mesh| mesh.tris.len());
        if snapshot.nodes.len() > SESSION_MAXIMUM_NODES
            || snapshot.elements.len() > SESSION_MAXIMUM_ELEMENTS
            || snapshot.supports.len() > SESSION_MAXIMUM_SUPPORTS
            || mesh_points > SESSION_MAXIMUM_MESH_POINTS
            || mesh_triangles > SESSION_MAXIMUM_MESH_TRIANGLES
        {
            return Err(b"fem2d.model-fixed-capacity".to_vec());
        }
        match self.stage {
            ModelBuildStage::ReserveNodes => {
                if snapshot.requires_cold_analysis() { return Err(b"fem2d.numerical-controls-unsupported".to_vec()); }
                let target = snapshot.nodes.len().max(self.model.nodes_len()) + mesh_points;
                if !self.model.admit_node_one(target, SESSION_OWNER_PAGE_BYTES).map_err(|_| b"fem2d.model-node-admission".to_vec())?.complete { return Ok(false); }
                self.stage = ModelBuildStage::ReserveElements;
            }
            ModelBuildStage::ReserveElements => {
                let target = snapshot.elements.len().max(self.model.elements_len()) + mesh_triangles;
                if !self.model.admit_element_one(target, SESSION_OWNER_PAGE_BYTES).map_err(|_| b"fem2d.model-element-admission".to_vec())?.complete { return Ok(false); }
                self.stage = ModelBuildStage::ReserveSupports;
            }
            ModelBuildStage::ReserveSupports => {
                if !self.model.admit_support_one(snapshot.supports.len(), SESSION_OWNER_PAGE_BYTES).map_err(|_| b"fem2d.model-support-admission".to_vec())?.complete { return Ok(false); }
                self.stage = ModelBuildStage::ReserveRegionNodeIds;
            }
            ModelBuildStage::ReserveRegionNodeIds => {
                self.region_node_ids.try_reserve_exact(mesh_points).map_err(|_| b"fem2d.model-region-node-allocation".to_vec())?;
                if self.region_node_ids.capacity() * size_of::<String>() > SESSION_OWNER_PAGE_BYTES {
                    return Err(b"fem2d.model-region-node-page-capacity".to_vec());
                }
                self.stage = if self.region_cursor == 0 { ModelBuildStage::Nodes } else { ModelBuildStage::RegionNodeCoordinate };
            }
            ModelBuildStage::Nodes => {
                if let Some(node) = (*snapshot.nodes).get(self.node_cursor) {
                    self.pending_node_id = Some(node.id.to_string());
                    self.stage = ModelBuildStage::NodeCommit;
                } else {
                    self.stage = ModelBuildStage::ElementStart;
                }
            }
            ModelBuildStage::NodeCommit => {
                let node = (*snapshot.nodes).get(self.node_cursor).ok_or_else(|| b"fem2d.model-node-owner-missing".to_vec())?;
                bounded_derived_string(self.pending_node_id.as_ref().ok_or_else(|| b"fem2d.model-node-id-owner-missing".to_vec())?)?;
                let id = self.pending_node_id.take().ok_or_else(|| b"fem2d.model-node-id-owner-missing".to_vec())?;
                self.model.push_node(semio_s_fem_model::Node { id, pos: [node.x, node.y, 0.0] }).map_err(|_| b"fem2d.model-node-capacity".to_vec())?;
                self.node_cursor += 1;
                self.stage = ModelBuildStage::Nodes;
            }
            ModelBuildStage::ElementStart => return self.model_element_start(snapshot),
            ModelBuildStage::ElementEnd => return self.model_element_end(snapshot),
            ModelBuildStage::ElementMaterial => return self.model_element_material(snapshot),
            ModelBuildStage::ElementSection => return self.model_element_section(snapshot),
            ModelBuildStage::ElementIdOwner => {
                let element = &snapshot.elements[self.element_cursor];
                self.pending_element_id = Some(match element {
                    FemElement::Bar { id, .. } | FemElement::Beam { id, .. } => id.clone(),
                });
                self.stage = ModelBuildStage::ElementStartOwner;
            }
            ModelBuildStage::ElementStartOwner => {
                bounded_derived_string(self.pending_element_id.as_ref().ok_or_else(|| b"fem2d.model-element-id-owner-missing".to_vec())?)?;
                let element = &snapshot.elements[self.element_cursor];
                self.pending_element_start = Some(match element {
                    FemElement::Bar { start, .. } | FemElement::Beam { start, .. } => start.clone(),
                });
                self.stage = ModelBuildStage::ElementEndOwner;
            }
            ModelBuildStage::ElementEndOwner => {
                bounded_derived_string(self.pending_element_start.as_ref().ok_or_else(|| b"fem2d.model-element-start-owner-missing".to_vec())?)?;
                let element = &snapshot.elements[self.element_cursor];
                self.pending_element_end = Some(match element {
                    FemElement::Bar { end, .. } | FemElement::Beam { end, .. } => end.clone(),
                });
                self.stage = ModelBuildStage::ElementCommit;
            }
            ModelBuildStage::ElementCommit => return self.model_element_commit(snapshot),
            ModelBuildStage::Supports => {
                if let Some(support) = snapshot.supports.get(self.support_cursor) {
                    if !support.spring.is_zero() || !support.edge.is_none() { return Err(b"fem2d.model-support-unsupported".to_vec()); }
                    self.pending_support = Some(MountedAnalysisSupport::new(support.node_id.clone()));
                    self.stage = ModelBuildStage::SupportReserveDofs;
                } else {
                    self.stage = ModelBuildStage::RegionNodeCoordinate;
                }
            }
            ModelBuildStage::SupportReserveDofs => {
                let source = snapshot.supports.get(self.support_cursor).ok_or_else(|| b"fem2d.model-support-owner-missing".to_vec())?;
                if self.pending_support.is_none() { return Err(b"fem2d.model-support-candidate-missing".to_vec()); }
                bounded_derived_string(&source.node_id)?;
                if source.fixed.len() > 6 { return Err(b"fem2d.model-support-dof-capacity".to_vec()); }
                self.lookup_cursor = 0;
                self.stage = ModelBuildStage::SupportDofs;
            }
            ModelBuildStage::SupportDofs => {
                let source = snapshot.supports.get(self.support_cursor).ok_or_else(|| b"fem2d.model-support-owner-missing".to_vec())?;
                if let Some(dof) = source.fixed.get(self.lookup_cursor).copied() {
                    self.pending_support.as_mut().ok_or_else(|| b"fem2d.model-support-candidate-missing".to_vec())?.push_fixed(dof.into()).map_err(|_| b"fem2d.model-support-dof-capacity".to_vec())?;
                    self.lookup_cursor += 1;
                } else {
                    self.lookup_cursor = 0;
                    self.stage = ModelBuildStage::SupportCommit;
                }
            }
            ModelBuildStage::SupportCommit => {
                self.model.push_support(self.pending_support.take().ok_or_else(|| b"fem2d.model-support-candidate-missing".to_vec())?).map_err(|_| b"fem2d.model-support-capacity".to_vec())?;
                self.support_cursor += 1;
                self.stage = ModelBuildStage::Supports;
            }
            ModelBuildStage::RegionNodeCoordinate => return self.model_region_node_coordinate(snapshot),
            ModelBuildStage::RegionNodeIdReserve => {
                let region = snapshot.regions.get(self.region_cursor).ok_or_else(|| b"fem2d.model-region-owner-missing".to_vec())?;
                let required = region.id.len().checked_add(24).ok_or_else(|| b"fem2d.model-generated-node-id-overflow".to_vec())?;
                if required > SESSION_MAXIMUM_STRING_BYTES {
                    return Err(b"fem2d.model-generated-node-id-capacity".to_vec());
                }
                let mut id = String::new();
                id.try_reserve_exact(required).map_err(|_| b"fem2d.model-generated-node-id-allocation".to_vec())?;
                if id.capacity() > SESSION_OWNER_PAGE_BYTES {
                    return Err(b"fem2d.model-generated-node-id-page-capacity".to_vec());
                }
                self.pending_region_id = Some(id);
                self.stage = ModelBuildStage::RegionNodeIdWrite;
            }
            ModelBuildStage::RegionNodeIdWrite => {
                let region = snapshot.regions.get(self.region_cursor).ok_or_else(|| b"fem2d.model-region-owner-missing".to_vec())?;
                let id = self.pending_region_id.as_mut().ok_or_else(|| b"fem2d.model-generated-node-id-owner-missing".to_vec())?;
                use std::fmt::Write as _;
                write!(id, "{}_m{}", region.id, self.region_point_cursor).map_err(|_| b"fem2d.model-generated-node-id-format".to_vec())?;
                self.pending_region_insert = true;
                self.lookup_cursor = 0;
                self.stage = ModelBuildStage::RegionNodeId;
            }
            ModelBuildStage::RegionNodeId => {
                let id = self.pending_region_id.as_ref().expect("region node id retained");
                if let Some(node) = self.model.node(self.lookup_cursor) {
                    if node.id == *id {
                        return Err(b"fem2d.model-generated-node-id-collision".to_vec());
                    }
                    self.lookup_cursor += 1;
                } else {
                    self.lookup_cursor = 0;
                    self.stage = ModelBuildStage::RegionNodeCommit;
                }
            }
            ModelBuildStage::RegionNodeModelOwner => {
                let point = self.mesh.as_ref().and_then(|mesh| mesh.points.get(self.region_point_cursor)).copied().ok_or_else(|| b"fem2d.model-region-point-missing".to_vec())?;
                let id = self.pending_region_id.as_ref().ok_or_else(|| b"fem2d.model-region-node-owner-missing".to_vec())?.clone();
                self.model.push_node(semio_s_fem_model::Node { id, pos: [point[0], point[1], 0.0] }).map_err(|_| b"fem2d.model-region-node-capacity".to_vec())?;
                self.pending_region_insert = false;
                self.stage = ModelBuildStage::RegionNodeCommit;
            }
            ModelBuildStage::RegionNodeCommit => {
                bounded_derived_string(self.pending_region_id.as_ref().ok_or_else(|| b"fem2d.model-region-node-owner-missing".to_vec())?)?;
                let id = self.pending_region_id.take().expect("region node id retained");
                if self.pending_region_insert {
                    self.pending_region_id = Some(id);
                    self.stage = ModelBuildStage::RegionNodeModelOwner;
                    return Ok(false);
                }
                self.region_node_ids.push(id);
                self.pending_region_insert = false;
                self.region_point_cursor += 1;
                self.stage = ModelBuildStage::RegionNodeCoordinate;
            }
            ModelBuildStage::RegionElementMaterial => return self.model_region_element_material(snapshot),
            ModelBuildStage::RegionElementIdReserve => {
                let region = snapshot.regions.get(self.region_cursor).ok_or_else(|| b"fem2d.model-region-owner-missing".to_vec())?;
                let required = region.id.len().checked_add(24).ok_or_else(|| b"fem2d.model-generated-element-id-overflow".to_vec())?;
                if required > SESSION_MAXIMUM_STRING_BYTES {
                    return Err(b"fem2d.model-generated-element-id-capacity".to_vec());
                }
                let mut id = String::new();
                id.try_reserve_exact(required).map_err(|_| b"fem2d.model-generated-element-id-allocation".to_vec())?;
                if id.capacity() > SESSION_OWNER_PAGE_BYTES {
                    return Err(b"fem2d.model-generated-element-id-page-capacity".to_vec());
                }
                self.pending_region_element_id = Some(id);
                self.stage = ModelBuildStage::RegionElementIdOwner;
            }
            ModelBuildStage::RegionElementIdOwner => {
                let region = snapshot.regions.get(self.region_cursor).ok_or_else(|| b"fem2d.model-region-owner-missing".to_vec())?;
                let id = self.pending_region_element_id.as_mut().ok_or_else(|| b"fem2d.model-generated-element-id-owner-missing".to_vec())?;
                use std::fmt::Write as _;
                write!(id, "{}_t{}", region.id, self.region_triangle_cursor).map_err(|_| b"fem2d.model-generated-element-id-format".to_vec())?;
                self.pending_region_element_node_cursor = 0;
                self.lookup_cursor = 0;
                self.stage = ModelBuildStage::RegionElementIdentity;
            }
            ModelBuildStage::RegionElementIdentity => {
                let id = self.pending_region_element_id.as_ref().ok_or_else(|| b"fem2d.model-generated-element-id-owner-missing".to_vec())?;
                if let Some(element) = self.model.element(self.lookup_cursor) {
                    if element.id() == id { return Err(b"fem2d.model-generated-element-id-collision".to_vec()); }
                    self.lookup_cursor += 1;
                } else {
                    self.lookup_cursor = 0;
                    self.stage = ModelBuildStage::RegionElementNodeOwner;
                }
            }
            ModelBuildStage::RegionElementNodeOwner => {
                bounded_derived_string(self.pending_region_element_id.as_ref().ok_or_else(|| b"fem2d.model-region-element-id-owner-missing".to_vec())?)?;
                if self.pending_region_element_node_cursor != 0 {
                    bounded_derived_string(self.pending_region_element_nodes[self.pending_region_element_node_cursor - 1].as_ref().ok_or_else(|| b"fem2d.model-region-element-node-owner-missing".to_vec())?)?;
                }
                let triangle = self.mesh.as_ref().and_then(|mesh| mesh.tris.get(self.region_triangle_cursor)).copied().ok_or_else(|| b"fem2d.model-region-triangle-missing".to_vec())?;
                if self.pending_region_element_node_cursor < 3 {
                    let source = triangle[self.pending_region_element_node_cursor] as usize;
                    self.pending_region_element_nodes[self.pending_region_element_node_cursor] = Some(self.region_node_ids.get(source).ok_or_else(|| b"fem2d.model-region-node-index".to_vec())?.clone());
                    self.pending_region_element_node_cursor += 1;
                } else {
                    self.stage = ModelBuildStage::RegionElementCommit;
                }
            }
            ModelBuildStage::RegionElementCommit => return self.model_region_element_commit(snapshot),
            ModelBuildStage::Complete => return Ok(true),
        }
        Ok(false)
    }

    /// 🧱️ Runs the `element start` stage of `step_one`.
    fn model_element_start(&mut self, snapshot: &Fem2dSnapshot) -> Result<bool, Vec<u8>> {
        let Some(element) = snapshot.elements.get(self.element_cursor) else {
            self.stage = ModelBuildStage::Supports;
            return Ok(false);
        };
        let start = match element {
            FemElement::Bar { start, .. } | FemElement::Beam { start, .. } => start,
        };
        if let Some(node) = (*snapshot.nodes).get(self.lookup_cursor) {
            if node.id.as_str() == start.as_str() {
                self.lookup_cursor = 0;
                self.stage = ModelBuildStage::ElementEnd;
            } else {
                self.lookup_cursor += 1;
            }
        } else {
            return Err(b"fem2d.model-unknown-start-node".to_vec());
        }
        Ok(false)
    }

    /// 🪵️ Runs the `element end` stage of `step_one`.
    fn model_element_end(&mut self, snapshot: &Fem2dSnapshot) -> Result<bool, Vec<u8>> {
        let element = &snapshot.elements[self.element_cursor];
        let end = match element {
            FemElement::Bar { end, .. } | FemElement::Beam { end, .. } => end,
        };
        if let Some(node) = (*snapshot.nodes).get(self.lookup_cursor) {
            if node.id.as_str() == end.as_str() {
                self.lookup_cursor = 0;
                self.stage = ModelBuildStage::ElementMaterial;
            } else {
                self.lookup_cursor += 1;
            }
        } else {
            return Err(b"fem2d.model-unknown-end-node".to_vec());
        }
        Ok(false)
    }

    /// 🔩️ Runs the `element material` stage of `step_one`.
    fn model_element_material(&mut self, snapshot: &Fem2dSnapshot) -> Result<bool, Vec<u8>> {
        let material_id = match &snapshot.elements[self.element_cursor] {
            FemElement::Bar { material_id, .. } | FemElement::Beam { material_id, .. } => material_id,
        };
        if let Some(material) = (*snapshot.materials).get(self.lookup_cursor) {
            if material.id.as_str() == material_id.as_str() {
                self.resolved_material = self.lookup_cursor;
                self.lookup_cursor = 0;
                self.stage = ModelBuildStage::ElementSection;
            } else {
                self.lookup_cursor += 1;
            }
        } else {
            return Err(b"fem2d.model-unknown-material".to_vec());
        }
        Ok(false)
    }

    /// ⚙️ Runs the `element section` stage of `step_one`.
    fn model_element_section(&mut self, snapshot: &Fem2dSnapshot) -> Result<bool, Vec<u8>> {
        let section_id = match &snapshot.elements[self.element_cursor] {
            FemElement::Bar { section_id, .. } | FemElement::Beam { section_id, .. } => section_id,
        };
        if let Some(section) = snapshot.sections.get(self.lookup_cursor) {
            if section.id == *section_id {
                self.resolved_section = self.lookup_cursor;
                self.lookup_cursor = 0;
                self.stage = ModelBuildStage::ElementIdOwner;
            } else {
                self.lookup_cursor += 1;
            }
        } else {
            return Err(b"fem2d.model-unknown-section".to_vec());
        }
        Ok(false)
    }

    /// 🧲️ Runs the `element commit` stage of `step_one`.
    fn model_element_commit(&mut self, snapshot: &Fem2dSnapshot) -> Result<bool, Vec<u8>> {
        bounded_derived_string(self.pending_element_end.as_ref().ok_or_else(|| b"fem2d.model-element-end-owner-missing".to_vec())?)?;
        let element = &snapshot.elements[self.element_cursor];
        let material = (*snapshot.materials).get(self.resolved_material).ok_or_else(|| b"fem2d.model-material-missing".to_vec())?;
        let section = &snapshot.sections[self.resolved_section];
        let resolved = match element {
            FemElement::Bar { .. } => semio_s_fem_elements2d::Bar2 {
                id: self.pending_element_id.take().ok_or_else(|| b"fem2d.model-element-id-owner-missing".to_vec())?,
                start: self.pending_element_start.take().ok_or_else(|| b"fem2d.model-element-start-owner-missing".to_vec())?,
                end: self.pending_element_end.take().ok_or_else(|| b"fem2d.model-element-end-owner-missing".to_vec())?,
                e: material.e,
                area: section.area,
                density: material.rho,
            }
            .into(),
            FemElement::Beam { .. } => semio_s_fem_elements2d::BeamEb2 {
                id: self.pending_element_id.take().ok_or_else(|| b"fem2d.model-element-id-owner-missing".to_vec())?,
                start: self.pending_element_start.take().ok_or_else(|| b"fem2d.model-element-start-owner-missing".to_vec())?,
                end: self.pending_element_end.take().ok_or_else(|| b"fem2d.model-element-end-owner-missing".to_vec())?,
                e: material.e,
                area: section.area,
                iy: section.iy,
                density: material.rho,
            }
            .into(),
        };
        self.model.push_element(resolved).map_err(|_| b"fem2d.model-element-capacity".to_vec())?;
        self.element_cursor += 1;
        self.stage = ModelBuildStage::ElementStart;
        Ok(false)
    }

    /// 🪛️ Runs the `region node coordinate` stage of `step_one`.
    fn model_region_node_coordinate(&mut self, snapshot: &Fem2dSnapshot) -> Result<bool, Vec<u8>> {
        if snapshot.regions.is_empty() {
            self.stage = ModelBuildStage::Complete;
            return Ok(false);
        };
        let Some(point) = self.mesh.as_ref().and_then(|mesh| mesh.points.get(self.region_point_cursor)).copied() else {
            self.stage = ModelBuildStage::RegionElementMaterial;
            return Ok(false);
        };
        if let Some(node) = self.model.node(self.lookup_cursor) {
            if (node.pos[0] - point[0]).abs() < 1e-9 && (node.pos[1] - point[1]).abs() < 1e-9 {
                self.pending_region_id = Some(node.id.clone());
                self.pending_region_insert = false;
                self.lookup_cursor = 0;
                self.stage = ModelBuildStage::RegionNodeCommit;
            } else {
                self.lookup_cursor += 1;
            }
        } else {
            self.stage = ModelBuildStage::RegionNodeIdReserve;
        }
        Ok(false)
    }

    /// 🔧️ Runs the `region element material` stage of `step_one`.
    fn model_region_element_material(&mut self, snapshot: &Fem2dSnapshot) -> Result<bool, Vec<u8>> {
        let Some(region) = snapshot.regions.get(self.region_cursor) else {
            self.stage = ModelBuildStage::Complete;
            return Ok(false);
        };
        if self.mesh.as_ref().and_then(|mesh| mesh.tris.get(self.region_triangle_cursor)).is_none() {
            self.stage = ModelBuildStage::Complete;
        } else if let Some(material) = (*snapshot.materials).get(self.lookup_cursor) {
            if material.id.as_str() == region.material_id.as_str() {
                self.resolved_material = self.lookup_cursor;
                self.lookup_cursor = 0;
                self.stage = ModelBuildStage::RegionElementIdReserve;
            } else {
                self.lookup_cursor += 1;
            }
        } else {
            return Err(b"fem2d.model-unknown-region-material".to_vec());
        }
        Ok(false)
    }

    /// 🔨️ Runs the `region element commit` stage of `step_one`.
    fn model_region_element_commit(&mut self, snapshot: &Fem2dSnapshot) -> Result<bool, Vec<u8>> {
        for owner in &self.pending_region_element_nodes {
            bounded_derived_string(owner.as_ref().ok_or_else(|| b"fem2d.model-region-element-node-owner-missing".to_vec())?)?;
        }
        let region = snapshot.regions.get(self.region_cursor).expect("region element retains region");
        let material = (*snapshot.materials).get(self.resolved_material).ok_or_else(|| b"fem2d.model-material-missing".to_vec())?;
        let nodes = std::array::from_fn(|index| self.pending_region_element_nodes[index].take().expect("region element node owner retained"));
        self.model.push_element(
            semio_s_fem_elements2d::Tri3Cst {
                id: self.pending_region_element_id.take().ok_or_else(|| b"fem2d.model-region-element-id-owner-missing".to_vec())?,
                nodes,
                e: material.e,
                nu: material.nu,
                thickness: region.thickness,
                kind: semio_s_fem_elements2d::PlaneKind::Stress,
                density: material.rho,
            }
            .into(),
        ).map_err(|_| b"fem2d.model-region-element-capacity".to_vec())?;
        self.region_triangle_cursor += 1;
        self.stage = ModelBuildStage::RegionElementMaterial;
        Ok(false)
    }

}
//#endregion 🔖️Contract
