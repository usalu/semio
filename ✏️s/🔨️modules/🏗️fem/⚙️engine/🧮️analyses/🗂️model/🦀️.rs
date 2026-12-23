//! 💬️ modal and buckling result records, the DOF map, reference validation and the RCM equation permutation.
//! 🗂️ Analysis model: load cases, combinations, the owned and mounted analysis models with their bounded close,

use semio_framework_value_persistent::list::PagedList;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;
use semio_s_fem_algebra::VecD;
use semio_s_fem_model::Dof;
use semio_s_fem_model::Element;
use semio_s_fem_model::ElementContext;
use semio_s_fem_model::FemError;
use semio_s_fem_model::PrescribedDisplacement;
use semio_s_fem_model::ThermalStrain;
use semio_s_fem_model::MemberUdl;
use semio_s_fem_model::NodalLoad;
use semio_s_fem_model::Node;
use semio_s_fem_model::Support;
use semio_s_fem_static::Elements;
use semio_s_fem_sparse::rcm_order;

pub const MOUNTED_OWNER_PAGE_BYTES: usize = 4_096;
pub const ASSEMBLY_TRIPLET_INDEX_SPACE: usize = semio_s_fem_sparse::SPARSE_INDEX_SPACE;

/// 📚️ A funded paged owner of assembly scalars: every backing page is admitted, placed and retired under its own grant.
pub type AssemblyOrder<T> = PagedList<T, ASSEMBLY_TRIPLET_INDEX_SPACE>;

pub fn encode_value<T: semio_framework_value::ToValue>(value: &T) -> Vec<u8> {
    semio_os_pack::pack_rt::encode_wire_value(&value.to_value())
}

pub fn decode_value<T: semio_framework_value::FromValue>(bytes: &[u8]) -> Result<T, String> {
    let value = semio_os_pack::pack_rt::decode_wire_value(bytes).map_err(|error| error.to_string())?;
    T::from_value(value).map_err(|error| error.to_string())
}

pub fn reserve_exact_owner_page<T>(owner: &mut Vec<T>, additional: usize) -> bool {
    if owner.len().checked_add(additional).and_then(|count| count.checked_mul(size_of::<T>())).is_none_or(|bytes| bytes > MOUNTED_OWNER_PAGE_BYTES) { return false; }
    owner.try_reserve_exact(additional).is_ok() && owner.capacity().checked_mul(size_of::<T>()).is_some_and(|bytes| bytes <= MOUNTED_OWNER_PAGE_BYTES)
}

pub fn close_vec_owner_step<T>(owner: &mut Vec<T>, maximum_bytes: usize) -> Result<Option<(usize, usize)>, ()> {
    if owner.pop().is_some() {
        return Ok(Some((1, 0)));
    }
    let bytes = owner.capacity().checked_mul(size_of::<T>()).ok_or(())?;
    if bytes == 0 {
        return Ok(None);
    }
    if bytes > maximum_bytes {
        return Err(());
    }
    *owner = Vec::new();
    Ok(Some((1, bytes)))
}

pub fn close_paged_owner_step<T, const N: usize>(owner: &mut PagedList<T, N>, maximum_bytes: usize) -> Result<Option<(usize, usize)>, ()> {
    if owner.pop().is_some() {
        return Ok(Some((1, 0)));
    }
    if owner.terminal_is_empty() {
        return Ok(None);
    }
    let progress = owner.release_empty_page_leased(maximum_bytes).map_err(|_| ())?;
    progress.progressed.then_some(Some((1, progress.released_allocation_bytes))).ok_or(())
}

pub fn cold_paged_owner<T, const N: usize>(capacity: usize) -> Result<PagedList<T, N>, FemError> {
    let mut owner = PagedList::default();
    while owner.capacity() < capacity {
        if !semio_s_fem_sparse::reserve_cold_page(&mut owner, capacity).map_err(|_| FemError::ResourceAdmission)?.progressed {
            return Err(FemError::ResourceAdmission);
        }
    }
    Ok(owner)
}

// #region 🔖️Model
/// 📦️ A named load case: nodal loads, member UDLs, and an optional self-weight contribution.
pub struct LoadCase {
    pub id: String,
    pub nodal_loads: Vec<NodalLoad>,
    pub member_loads: Vec<(String, MemberUdl)>,
    pub self_weight: bool,
    pub thermal: Vec<ThermalStrain>,
    pub prescribed: Vec<PrescribedDisplacement>,
}

/// 📦️ A linear combination of load cases — `Σ factor_i * case_i`, superposed from already-solved
/// case results (no re-solve).
pub struct Combination {
    pub id: String,
    pub terms: Vec<(String, f64)>,
}

/// 🏗️ Model geometry for multi-case/modal/buckling analysis — no loads (those come from `LoadCase`).
pub struct AnalysisModel {
    pub nodes: Vec<Node>,
    pub elements: Vec<Elements>,
    pub supports: Vec<Support>,
}

pub const MOUNTED_ANALYSIS_NODE_SLOTS: usize = 4096;
pub const MOUNTED_ANALYSIS_ELEMENT_SLOTS: usize = 16384;
pub const MOUNTED_ANALYSIS_SUPPORT_SLOTS: usize = 64;
pub const MOUNTED_ANALYSIS_BACKING_BYTES: usize = MOUNTED_OWNER_PAGE_BYTES;

pub struct MountedAnalysisSupport {
    pub node_id: String,
    pub fixed: [Option<Dof>; 6],
    pub fixed_len: usize,
}

impl MountedAnalysisSupport {
    pub fn new(node_id: String) -> Self {
        Self { node_id, fixed: [None; 6], fixed_len: 0 }
    }

    pub fn push_fixed(&mut self, dof: Dof) -> Result<(), Dof> {
        if self.fixed_len == self.fixed.len() {
            return Err(dof);
        }
        self.fixed[self.fixed_len] = Some(dof);
        self.fixed_len += 1;
        Ok(())
    }

    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        if self.node_id.capacity() != 0 {
            let bytes = self.node_id.capacity();
            if bytes > maximum_bytes {
                return (false, 0, 0);
            }
            self.node_id = String::new();
            return (false, 1, bytes);
        }
        if self.fixed_len != 0 {
            self.fixed_len -= 1;
            self.fixed[self.fixed_len] = None;
            return (false, 1, 0);
        }
        (true, 0, 0)
    }
}

/// 🚧️ A mounted model retains allocation failures separately from logical admission limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MountedAnalysisFault {
    Capacity { requested: usize, maximum: usize },
    Allocation { allocated_bytes: usize, reason: &'static str },
    Closing,
}

/// 🎟️ One model admission opportunity reports only its actual newly retained backing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MountedAnalysisAdmission {
    pub complete: bool,
    pub allocated_bytes: usize,
}

pub struct MountedModelItems<T, const N: usize> {
    pub values: PagedList<T, N>,
    admitted: usize,
}

impl<T, const N: usize> Default for MountedModelItems<T, N> {
    fn default() -> Self {
        Self { values: PagedList::default(), admitted: 0 }
    }
}

impl<T, const N: usize> MountedModelItems<T, N> {
    fn next_allocation_bytes(&self, target: usize) -> Result<Option<usize>, MountedAnalysisFault> {
        if target > N { return Err(MountedAnalysisFault::Capacity { requested: target, maximum: N }); }
        self.values.next_capacity_allocation_bytes(self.values.whole_page_capacity(target)).map_err(|error| MountedAnalysisFault::Allocation { allocated_bytes: 0, reason: error.reason })
    }

    fn admit_one(&mut self, target: usize, maximum_bytes: usize) -> Result<MountedAnalysisAdmission, MountedAnalysisFault> {
        if let Some(demand) = self.next_allocation_bytes(target)? {
            if demand > MOUNTED_OWNER_PAGE_BYTES { return Err(MountedAnalysisFault::Allocation { allocated_bytes: 0, reason: "mounted analysis page demand exceeds the owner page" }); }
            if demand > maximum_bytes { return Ok(MountedAnalysisAdmission::default()); }
            let capacity = self.values.whole_page_capacity(target);
            let progress = semio_s_fem_sparse::reserve_cold_page(&mut self.values, capacity).map_err(|_| MountedAnalysisFault::Allocation { allocated_bytes: 0, reason: "mounted analysis page reservation was refused" })?;
            if progress.allocated_bytes > maximum_bytes.min(MOUNTED_OWNER_PAGE_BYTES) { return Err(MountedAnalysisFault::Allocation { allocated_bytes: progress.allocated_bytes, reason: "mounted analysis page exceeds its byte grant" }); }
            return Ok(MountedAnalysisAdmission { complete: false, allocated_bytes: progress.allocated_bytes });
        }
        if self.admitted < target {
            self.admitted += 1;
            return Ok(MountedAnalysisAdmission::default());
        }
        Ok(MountedAnalysisAdmission { complete: true, allocated_bytes: 0 })
    }

    fn admit_in(&mut self, target: usize, context: &mut semio_framework_job::StepContext<'_>) -> Result<MountedAnalysisAdmission, MountedAnalysisFault> {
        if let Some(demand) = self.next_allocation_bytes(target)? {
            if demand > MOUNTED_OWNER_PAGE_BYTES { return Err(MountedAnalysisFault::Allocation { allocated_bytes: 0, reason: "mounted analysis page demand exceeds the owner page" }); }
            let capacity = self.values.whole_page_capacity(target);
            let progress = semio_s_fem_sparse::reserve_funded_page(&mut self.values, capacity, context).map_err(|_| MountedAnalysisFault::Allocation { allocated_bytes: 0, reason: "mounted analysis page reservation was refused" })?;
            return Ok(MountedAnalysisAdmission { complete: false, allocated_bytes: progress.retained_capacity_bytes });
        }
        self.admitted = self.admitted.max(target);
        Ok(MountedAnalysisAdmission { complete: true, allocated_bytes: 0 })
    }
    fn push(&mut self, value: T) -> Result<(), T> {
        if self.values.len() >= self.admitted { return Err(value); }
        self.values.push_reserved(value)
    }
}

pub trait MountedAnalysisItem {
    fn close_item_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize);
}

impl MountedAnalysisItem for Node {
    fn close_item_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        let bytes = self.id.capacity();
        if bytes == 0 { return (true, 0, 0); }
        if bytes > maximum_bytes { return (false, 0, 0); }
        self.id = String::new();
        (false, 1, bytes)
    }
}

impl MountedAnalysisItem for Elements {
    fn close_item_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        if let Some(bytes) = self.mounted_next_string_bytes() {
            if bytes > maximum_bytes { return (false, 0, 0); }
            return (false, 1, self.close_mounted_string_step().expect("admitted mounted element string"));
        }
        (self.mounted_strings_terminal_is_empty(), 0, 0)
    }
}

impl MountedAnalysisItem for MountedAnalysisSupport {
    fn close_item_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        self.close_step(maximum_bytes)
    }
}

impl<T: MountedAnalysisItem, const N: usize> MountedModelItems<T, N> {
    fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        if let Some(value) = self.values.len().checked_sub(1).and_then(|index| self.values.get_mut(index)) {
            let progress = value.close_item_step(maximum_bytes);
            if !progress.0 { return progress; }
            self.values.pop();
            return (false, 1, 0);
        }
        if self.admitted != 0 {
            self.admitted -= 1;
            return (false, 1, 0);
        }
        match close_paged_owner_step(&mut self.values, maximum_bytes) {
            Ok(Some((items, bytes))) => (false, items, bytes),
            Ok(None) => (true, 0, 0),
            Err(()) => (false, 0, 0),
        }
    }
}

/// 🧱 Mounted model metadata moves directly while each payload page retains its own byte grant.
pub struct MountedAnalysisModel {
    pub nodes: MountedModelItems<Node, MOUNTED_ANALYSIS_NODE_SLOTS>,
    pub elements: MountedModelItems<Elements, MOUNTED_ANALYSIS_ELEMENT_SLOTS>,
    pub supports: MountedModelItems<MountedAnalysisSupport, MOUNTED_ANALYSIS_SUPPORT_SLOTS>,
    pub fault: Option<MountedAnalysisFault>,
    pub closing: bool,
    pub close_lane: u8,
}

impl MountedAnalysisModel {
    pub fn new() -> Self {
        Self { nodes: MountedModelItems::default(), elements: MountedModelItems::default(), supports: MountedModelItems::default(), fault: None, closing: false, close_lane: 0 }
    }

    pub fn admission_ready(&self) -> Result<(), MountedAnalysisFault> {
        if let Some(fault) = self.fault { return Err(fault); }
        if self.closing { return Err(MountedAnalysisFault::Closing); }
        Ok(())
    }

    pub fn retain_admission(&mut self, result: Result<MountedAnalysisAdmission, MountedAnalysisFault>) -> Result<MountedAnalysisAdmission, MountedAnalysisFault> {
        if let Err(fault) = result { self.fault = Some(fault); }
        result
    }

    pub fn next_node_allocation_bytes(&self, target: usize) -> Result<Option<usize>, MountedAnalysisFault> {
        self.admission_ready()?;
        self.nodes.next_allocation_bytes(target)
    }

    pub fn next_element_allocation_bytes(&self, target: usize) -> Result<Option<usize>, MountedAnalysisFault> {
        self.admission_ready()?;
        self.elements.next_allocation_bytes(target)
    }

    pub fn next_support_allocation_bytes(&self, target: usize) -> Result<Option<usize>, MountedAnalysisFault> {
        self.admission_ready()?;
        self.supports.next_allocation_bytes(target)
    }

    pub fn admit_node_in(&mut self, target: usize, context: &mut semio_framework_job::StepContext<'_>) -> Result<MountedAnalysisAdmission, MountedAnalysisFault> {
        self.admission_ready()?;
        let result = self.nodes.admit_in(target, context);
        self.retain_admission(result)
    }

    pub fn admit_node_one(&mut self, target: usize, maximum_bytes: usize) -> Result<MountedAnalysisAdmission, MountedAnalysisFault> {
        self.admission_ready()?;
        let result = self.nodes.admit_one(target, maximum_bytes);
        self.retain_admission(result)
    }

    pub fn admit_element_in(&mut self, target: usize, context: &mut semio_framework_job::StepContext<'_>) -> Result<MountedAnalysisAdmission, MountedAnalysisFault> {
        self.admission_ready()?;
        let result = self.elements.admit_in(target, context);
        self.retain_admission(result)
    }

    pub fn admit_element_one(&mut self, target: usize, maximum_bytes: usize) -> Result<MountedAnalysisAdmission, MountedAnalysisFault> {
        self.admission_ready()?;
        let result = self.elements.admit_one(target, maximum_bytes);
        self.retain_admission(result)
    }

    pub fn admit_support_in(&mut self, target: usize, context: &mut semio_framework_job::StepContext<'_>) -> Result<MountedAnalysisAdmission, MountedAnalysisFault> {
        self.admission_ready()?;
        let result = self.supports.admit_in(target, context);
        self.retain_admission(result)
    }

    pub fn admit_support_one(&mut self, target: usize, maximum_bytes: usize) -> Result<MountedAnalysisAdmission, MountedAnalysisFault> {
        self.admission_ready()?;
        let result = self.supports.admit_one(target, maximum_bytes);
        self.retain_admission(result)
    }

    pub fn push_node(&mut self, node: Node) -> Result<(), Node> {
        if self.admission_ready().is_err() { return Err(node); }
        self.nodes.push(node)
    }

    pub fn push_element(&mut self, element: Elements) -> Result<(), Elements> {
        if self.admission_ready().is_err() { return Err(element); }
        self.elements.push(element)
    }

    pub fn push_support(&mut self, support: MountedAnalysisSupport) -> Result<(), MountedAnalysisSupport> {
        if self.admission_ready().is_err() { return Err(support); }
        self.supports.push(support)
    }

    pub fn nodes_len(&self) -> usize { self.nodes.values.len() }
    pub fn elements_len(&self) -> usize { self.elements.values.len() }
    pub fn node(&self, index: usize) -> Option<&Node> { self.nodes.values.get(index) }
    pub fn element(&self, index: usize) -> Option<&Elements> { self.elements.values.get(index) }
    pub fn support(&self, index: usize) -> Option<&MountedAnalysisSupport> { self.supports.values.get(index) }

    pub fn physical_backing_bytes(&self) -> [usize; 3] {
        [self.nodes.values.allocated_bytes(), self.elements.values.allocated_bytes(), self.supports.values.allocated_bytes()]
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.nodes.values.terminal_is_empty() && self.elements.values.terminal_is_empty() && self.supports.values.terminal_is_empty() && self.nodes.admitted == 0 && self.elements.admitted == 0 && self.supports.admitted == 0
    }

    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        self.closing = true;
        loop {
            let progress = match self.close_lane {
                0 => self.nodes.close_step(maximum_bytes),
                1 => self.elements.close_step(maximum_bytes),
                2 => self.supports.close_step(maximum_bytes),
                _ => return (self.terminal_is_empty(), 0, 0),
            };
            if !progress.0 { return progress; }
            self.close_lane += 1;
        }
    }
}

impl Default for MountedAnalysisModel {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Default)]
pub struct AnalysisModelCloseCursor {
    pub lane: u8,
}

pub fn close_analysis_model_step(owner: &mut Arc<AnalysisModel>, cursor: &mut AnalysisModelCloseCursor, maximum_bytes: usize) -> (bool, usize, usize) {
    let Some(model) = Arc::get_mut(owner) else {
        return (false, 0, 0);
    };
    loop {
        match cursor.lane {
            0 => {
                let Some(node) = model.nodes.last_mut() else {
                    cursor.lane += 1;
                    continue;
                };
                if node.id.capacity() != 0 {
                    let bytes = node.id.capacity();
                    if bytes > maximum_bytes {
                        return (false, 0, 0);
                    }
                    node.id = String::new();
                    return (false, 1, bytes);
                }
                model.nodes.pop();
                return (false, 1, 0);
            }
            1 => {
                let bytes = model.nodes.capacity() * size_of::<Node>();
                if bytes > maximum_bytes {
                    return (false, 0, 0);
                }
                model.nodes = Vec::new();
                cursor.lane += 1;
                return (false, 1, bytes);
            }
            2 => {
                let Some(element) = model.elements.last_mut() else {
                    cursor.lane += 1;
                    continue;
                };
                if let Some(bytes) = element.mounted_next_string_bytes() {
                    if bytes > maximum_bytes {
                        return (false, 0, 0);
                    }
                    return (false, 1, element.close_mounted_string_step().expect("mounted model close witness changed without mutation"));
                }
                if !element.mounted_strings_terminal_is_empty() {
                    return (false, 0, 0);
                }
                model.elements.pop();
                return (false, 1, 0);
            }
            3 => {
                let bytes = model.elements.capacity() * size_of::<Elements>();
                if bytes > maximum_bytes {
                    return (false, 0, 0);
                }
                model.elements = Vec::new();
                cursor.lane += 1;
                return (false, 1, bytes);
            }
            4 => {
                let Some(support) = model.supports.last_mut() else {
                    cursor.lane += 1;
                    continue;
                };
                if support.node_id.capacity() != 0 {
                    let bytes = support.node_id.capacity();
                    if bytes > maximum_bytes {
                        return (false, 0, 0);
                    }
                    support.node_id = String::new();
                    return (false, 1, bytes);
                }
                if support.fixed.pop().is_some() {
                    return (false, 1, 0);
                }
                let bytes = support.fixed.capacity() * size_of::<Dof>();
                if bytes != 0 {
                    if bytes > maximum_bytes {
                        return (false, 0, 0);
                    }
                    support.fixed = Vec::new();
                    return (false, 1, bytes);
                }
                model.supports.pop();
                return (false, 1, 0);
            }
            5 => {
                let bytes = model.supports.capacity() * size_of::<Support>();
                if bytes > maximum_bytes {
                    return (false, 0, 0);
                }
                model.supports = Vec::new();
                cursor.lane += 1;
                return (false, 1, bytes);
            }
            _ => return (true, 0, 0),
        }
    }
}

/// 📐️ The lowest modes of a `modal` analysis — `shapes[i]` is node-major matching `model.nodes`
/// order, DOF sub-order `Tx,Ty,Tz,Rx,Ry,Rz` filtered to each node's active DOFs (the same layout
/// `StaticResult`'s node list implies), zero at every constrained DOF.
pub struct ModalResult {
    pub frequencies_hz: Vec<f64>,
    pub shapes: Vec<VecD>,
}

/// 📐️ The lowest linear-buckling load factors of a `buckling` analysis — `factors[i] * reference_case`
/// is the critical load; `shapes[i]` uses the same layout as `ModalResult::shapes`.
pub struct BucklingResult {
    pub factors: Vec<f64>,
    pub shapes: Vec<VecD>,
}
// #endregion 🔖️Model

// #region 🔖️DofMap
#[path = "🧭️dof-map/🦀️.rs"]
mod dof_map;
pub use dof_map::*;

pub fn build_dof_map(nodes: &[Node], elements: &[Elements]) -> DofMap {
    let mut active_of: HashMap<String, Vec<Dof>> = HashMap::new();
    for element in elements {
        for id in element.node_ids() {
            let active = active_of.entry(id).or_default();
            for &dof in element.dofs_per_node() {
                if !active.contains(&dof) {
                    active.push(dof);
                }
            }
        }
    }
    let mut order = Vec::new();
    for node in nodes {
        let mut active: Vec<Dof> = active_of.get(node.id.as_str()).cloned().unwrap_or_default();
        active.sort_by_key(|d| d.index());
        for dof in active {
            order.push((node.id.clone(), dof));
        }
    }
    DofMap::from_order(order)
}

/// 📍️ World positions of `node_ids` through a node-id index — built once per model, never a scan
/// of the node list per element.
pub fn positions_of(node_slot: &HashMap<String, usize>, nodes: &[Node], node_ids: &[String]) -> Vec<[f64; 3]> {
    node_ids.iter().map(|id| node_slot.get(id).map(|&slot| nodes[slot].pos).unwrap_or_default()).collect()
}

/// 📍️ The node-id → slot index `positions_of` resolves through.
pub fn node_index_of(nodes: &[Node]) -> HashMap<String, usize> {
    nodes.iter().enumerate().map(|(slot, node)| (node.id.clone(), slot)).collect()
}

pub fn element_global_indices(dof_map: &DofMap, node_ids: &[String], dofs: &[Dof]) -> Option<Vec<usize>> {
    let mut indices = Vec::with_capacity(node_ids.len() * dofs.len());
    for node_id in node_ids {
        for &dof in dofs {
            indices.push(dof_map.get(node_id, dof)?);
        }
    }
    Some(indices)
}
// #endregion 🔖️DofMap

// #region 🔖️Validate
pub fn validate(model: &AnalysisModel) -> Result<(), FemError> {
    if model.nodes.is_empty() {
        return Err(FemError::EmptyModel);
    }
    let mut seen = HashSet::new();
    for node in &model.nodes {
        if !seen.insert(node.id.clone()) {
            return Err(FemError::DuplicateNodeId(node.id.clone()));
        }
    }
    let node_exists = |id: &str| seen.contains(id);
    for element in &model.elements {
        for id in element.node_ids() {
            if !node_exists(&id) {
                return Err(FemError::DanglingNodeRef(id));
            }
        }
    }
    for support in &model.supports {
        if !node_exists(&support.node_id) {
            return Err(FemError::DanglingNodeRef(support.node_id.clone()));
        }
    }
    Ok(())
}

pub fn validate_case(model: &AnalysisModel, case: &LoadCase) -> Result<(), FemError> {
    let known: HashSet<&str> = model.nodes.iter().map(|n| n.id.as_str()).collect();
    let node_exists = |id: &str| known.contains(id);
    for load in &case.nodal_loads {
        if !node_exists(&load.node_id) {
            return Err(FemError::DanglingNodeRef(load.node_id.clone()));
        }
    }
    if let Some(load) = case.prescribed.iter().find(|load| !node_exists(&load.node_id)) {
        return Err(FemError::DanglingNodeRef(load.node_id.clone()));
    }
    if !case.thermal.is_empty() {
        let node_slot = node_index_of(&model.nodes);
        let elements: HashMap<&str, &Elements> = model.elements.iter().map(|element| (element.id(), element)).collect();
        for thermal in &case.thermal {
            let element = elements.get(thermal.element_id.as_str()).ok_or_else(|| FemError::UnknownElement(thermal.element_id.clone()))?;
            let node_ids = element.node_ids();
            if let Some(id) = node_ids.iter().find(|id| !node_exists(id)) {
                return Err(FemError::DanglingNodeRef(id.clone()));
            }
            let context = ElementContext { positions: positions_of(&node_slot, &model.nodes, &node_ids) };
            if element.thermal_nodal_loads(&context, thermal.strain).is_none() {
                return Err(FemError::ThermalUnsupported(thermal.element_id.clone()));
            }
        }
    }
    Ok(())
}
// #endregion 🔖️Validate

// #region 🔖️Rcm
/// 🌀️ Node-index RCM permutation, expanded to DOF granularity: each node's active DOFs stay
/// contiguous, positioned at its node's new RCM slot. `inv_perm[old_idx] = new_idx` (the only
/// direction callers need — un-permuting walks `old_idx` and looks up its new slot).
pub struct RcmPermutation {
    pub inv_perm: Vec<usize>,
}

pub fn build_rcm_permutation(nodes: &[Node], elements: &[Elements], dof_map: &DofMap) -> RcmPermutation {
    let n_nodes = nodes.len();
    let node_index: HashMap<&str, usize> = nodes.iter().enumerate().map(|(i, n)| (n.id.as_str(), i)).collect();
    let mut adjacency: Vec<Vec<usize>> = vec![Vec::new(); n_nodes];
    let mut seen_edges: HashSet<(usize, usize)> = HashSet::new();
    for element in elements {
        let ids = element.node_ids();
        let idxs: Vec<usize> = ids.iter().filter_map(|id| node_index.get(id.as_str()).copied()).collect();
        for i in 0..idxs.len() {
            for j in (i + 1)..idxs.len() {
                let (a, b) = (idxs[i], idxs[j]);
                if a != b {
                    let key = (a.min(b), a.max(b));
                    if seen_edges.insert(key) {
                        adjacency[a].push(b);
                        adjacency[b].push(a);
                    }
                }
            }
        }
    }
    let node_perm = rcm_order(&adjacency);

    let mut node_dof_ranges: Vec<(usize, usize)> = vec![(0, 0); n_nodes];
    let mut cursor = 0usize;
    for (i, node) in nodes.iter().enumerate() {
        let mut count = 0;
        while cursor + count < dof_map.order.len() && dof_map.order[cursor + count].0 == node.id {
            count += 1;
        }
        node_dof_ranges[i] = (cursor, count);
        cursor += count;
    }

    let ndof = dof_map.len();
    let mut rcm_perm = Vec::with_capacity(ndof);
    for &old_node_idx in &node_perm {
        let (start, count) = node_dof_ranges[old_node_idx];
        for k in 0..count {
            rcm_perm.push(start + k);
        }
    }
    let mut inv_perm = vec![0usize; ndof];
    for (new_idx, &old_idx) in rcm_perm.iter().enumerate() {
        inv_perm[old_idx] = new_idx;
    }
    RcmPermutation { inv_perm }
}
// #endregion 🔖️Rcm

// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
// #endregion 🔖️Tests

#[path = "../🏷️result-source/🦀️.rs"]
mod result_source;
pub use result_source::*;
