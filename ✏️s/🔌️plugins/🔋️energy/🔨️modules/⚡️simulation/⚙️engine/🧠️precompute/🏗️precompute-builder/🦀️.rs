//! 🏗️ The staged `PrecomputeBuilder` cursor that derives geometry, constructions, glazing optics, shading casters and enclosures.

use super::*;

const OPENING_AREA_TOLERANCE_M2: f64 = 1e-6;

/// 🧱️ Conduction and face properties derived from one ordered opaque assembly.
pub(super) struct OpaqueConstruction {
    pub(super) chain: NodeChain,
    pub(super) outside_solar_absorptance: f64,
    pub(super) outside_emissivity: f64,
    pub(super) inside_solar_absorptance: f64,
    pub(super) inside_emissivity: f64,
    pub(super) roughness_multiplier: f64,
}

/// ⏱️ Allocation-free, retained quote for an opaque construction, one layer per turn.
#[derive(Clone, Debug, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub(super) struct OpaqueConstructionCursor {
    construction_id: EntityId,
    step_s: f64,
    layer: usize,
    nodes: usize,
    found_layer: bool,
    completed: bool,
    outside_solar_absorptance: f64,
    outside_emissivity: f64,
    inside_solar_absorptance: f64,
    inside_emissivity: f64,
    roughness_multiplier: f64,
}

/// 📏️ Exact chain size and outside/inside properties for an ordered construction.
#[derive(Clone, Copy)]
pub(super) struct OpaqueConstructionQuote {
    pub(super) nodes: usize,
    pub(super) outside_solar_absorptance: f64,
    pub(super) outside_emissivity: f64,
    pub(super) inside_solar_absorptance: f64,
    pub(super) inside_emissivity: f64,
    pub(super) roughness_multiplier: f64,
}

impl OpaqueConstructionCursor {
    /// 🏁️ Starts a retained construction quote.
    pub(super) fn new(construction_id: EntityId, step_s: f64) -> Self {
        Self {
            construction_id, step_s, layer: 0, nodes: 1, found_layer: false, completed: false,
            outside_solar_absorptance: 0.7, outside_emissivity: 0.9,
            inside_solar_absorptance: 0.7, inside_emissivity: 0.9, roughness_multiplier: 1.52,
        }
    }

    /// 🔢️ The number of construction-layer slots already visited.
    #[cfg(test)]
    pub(super) fn completed_layers(&self) -> usize { self.layer }

    #[cfg(test)]
    pub(super) fn is_complete(&self) -> bool { self.completed }

    /// 🎟️ Quotes one material layer when the original owner grants one work item.
    pub(super) fn step_funded(
        &mut self,
        model: &Model,
        material_indices: &FixedTable<EntityId, usize>,
        construction_indices: &FixedTable<EntityId, usize>,
        grant: semio_framework_value::RetainedCloneGrant,
    ) -> Result<Option<semio_framework_value::RetainedCloneProgress>, ()> {
        use semio_framework_value::RetainedCloneProgress;
        if self.completed { return Ok(Some(RetainedCloneProgress::default())); }
        if grant.maximum_items < 1 || grant.maximum_depth < 1 { return Ok(None); }
        let source = construction_indices.get(&self.construction_id).and_then(|index| model.constructions.get(*index));
        if let Some(id) = source.and_then(|construction| construction.layer_material_ids.get(self.layer)) {
            if let Some(material) = material_indices.get(id).and_then(|index| model.materials.get(*index)) {
                let layer = ConductionLayer {
                    thickness_m: material.thickness_m,
                    conductivity_w_m_k: material.conductivity_w_m_k,
                    volumetric_heat_capacity_j_m3k: material.density_kg_m3 * material.specific_heat_j_kg_k,
                };
                self.nodes = self.nodes.checked_add(envelope::sublayer_count(&layer, self.step_s)).ok_or(())?;
                if !self.found_layer {
                    self.outside_solar_absorptance = material.solar_absorptance;
                    self.outside_emissivity = material.thermal_absorptance;
                    self.roughness_multiplier = material.roughness.forced_convection_multiplier();
                    self.found_layer = true;
                }
                self.inside_solar_absorptance = material.solar_absorptance;
                self.inside_emissivity = material.thermal_absorptance;
            }
            self.layer += 1;
        } else {
            self.nodes = self.nodes.max(2);
            self.completed = true;
        }
        Ok(Some(RetainedCloneProgress { copied_items: 1, ..Default::default() }))
    }

    /// ➡️ Advances one quote turn for a direct, non-retained caller.
    pub(super) fn step(&mut self, model: &Model, material_indices: &FixedTable<EntityId, usize>, construction_indices: &FixedTable<EntityId, usize>) -> Result<bool, ()> {
        let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        self.step_funded(model, material_indices, construction_indices, grant)?.ok_or(())?;
        Ok(self.completed)
    }

    /// 📦️ Publishes only a completely quoted construction.
    pub(super) fn finish(self) -> Option<OpaqueConstructionQuote> {
        if !self.completed { return None; }
        Some(OpaqueConstructionQuote {
            nodes: self.nodes, outside_solar_absorptance: self.outside_solar_absorptance,
            outside_emissivity: self.outside_emissivity, inside_solar_absorptance: self.inside_solar_absorptance,
            inside_emissivity: self.inside_emissivity, roughness_multiplier: self.roughness_multiplier,
        })
    }
}

/// 🧮️ Builds the same fallible layer chain for any opaque surface construction.
pub(super) fn opaque_construction(
    model: &Model,
    material_indices: &FixedTable<EntityId, usize>,
    construction_indices: &FixedTable<EntityId, usize>,
    construction_id: EntityId,
    step_s: f64,
) -> Option<OpaqueConstruction> {
    let mut cursor = OpaqueConstructionCursor::new(construction_id, step_s);
    while !cursor.step(model, material_indices, construction_indices).ok()? {}
    let quote = cursor.finish()?;
    opaque_construction_from_quote(model, material_indices, construction_indices, construction_id, step_s, quote)
}

/// 🧱️ Builds a chain from the quote and immutable ordered material source.
fn opaque_construction_from_quote(
    model: &Model,
    material_indices: &FixedTable<EntityId, usize>,
    construction_indices: &FixedTable<EntityId, usize>,
    construction_id: EntityId,
    step_s: f64,
    quote: OpaqueConstructionQuote,
) -> Option<OpaqueConstruction> {
    let mut chain = NodeChain::default();
    chain.conductance_w_m2k.try_reserve_exact(quote.nodes - 1).ok()?;
    chain.capacitance_j_m2k.try_reserve_exact(quote.nodes).ok()?;
    if let Some(construction) = construction_indices.get(&construction_id).and_then(|index| model.constructions.get(*index)) {
        for id in &construction.layer_material_ids {
            if let Some(material) = material_indices.get(id).and_then(|index| model.materials.get(*index)) {
                chain.push_layer(&ConductionLayer {
                    thickness_m: material.thickness_m,
                    conductivity_w_m_k: material.conductivity_w_m_k,
                    volumetric_heat_capacity_j_m3k: material.density_kg_m3 * material.specific_heat_j_kg_k,
                }, step_s);
            }
        }
    }
    if chain.nodes() < 2 {
        chain.push_layer(&ConductionLayer { thickness_m: 0.001, conductivity_w_m_k: 1000.0, volumetric_heat_capacity_j_m3k: 0.0 }, step_s);
    }
    Some(OpaqueConstruction {
        chain, outside_solar_absorptance: quote.outside_solar_absorptance,
        outside_emissivity: quote.outside_emissivity, inside_solar_absorptance: quote.inside_solar_absorptance,
        inside_emissivity: quote.inside_emissivity, roughness_multiplier: quote.roughness_multiplier,
    })
}

impl PrecomputedModel {
    /// 🚪️ Stages one validated exterior opaque door for partition laws; the result is not yet runnable.
    pub(crate) fn stage_single_opaque_door(&mut self, model: &Model) -> Result<(), model::ModelRefusal> {
        let door = model.doors.first().ok_or(model::ModelRefusal { rule: model::ModelRule::DoorThermalUnsupported, entity: 0 })?;
        let refusal = model::ModelRefusal { rule: model::ModelRule::DoorThermalUnsupported, entity: door.id.0 };
        if model.doors.len() != 1 || !self.opaque_doors.is_empty() || door.vertices_m.is_empty()
            || !door.has_valid_properties() || model.door_is_glazed(door) { return Err(refusal); }
        let source = model.surfaces.iter().find(|surface| surface.id == door.surface_id).ok_or(refusal)?;
        let host = self.surfaces.get(&door.surface_id).ok_or(refusal)?;
        let construction = model.constructions.iter().find(|construction| construction.id == door.construction_id).ok_or(refusal)?;
        if source.outside_boundary_condition != OutsideBoundary::OutdoorAir || !host.windows.is_empty()
            || !door.polygon_fits(source) || !model.door_construction_is_valid(construction) { return Err(refusal); }
        let area = planar_surface_area_m2(&door.vertices_m);
        if !area.is_finite() || area <= 0.0 || area >= host.area_m2 { return Err(refusal); }
        let assembly = opaque_construction(model, &self.material_indices, &self.construction_indices, door.construction_id, self.balance_step_s()).ok_or(refusal)?;
        let record = OpaqueDoorPrecompute {
            surface_id: door.surface_id, zone_id: host.zone_id, area_m2: area, chain: assembly.chain,
            outside_solar_absorptance: assembly.outside_solar_absorptance, outside_emissivity: assembly.outside_emissivity,
            inside_solar_absorptance: assembly.inside_solar_absorptance, inside_emissivity: assembly.inside_emissivity,
            roughness_multiplier: assembly.roughness_multiplier,
        };
        self.opaque_doors.admit(1).map_err(|_| refusal)?;
        let nodes = record.chain.nodes();
        self.opaque_doors.insert(door.id, record).map_err(|_| refusal)?;
        self.maximum_nodes = self.maximum_nodes.max(nodes);
        self.surfaces.get_mut(&door.surface_id).expect("host checked").area_m2 -= area;
        Ok(())
    }
}

// #region 🔖️PrecomputeBuilder
/// 🧮️ Persistent one-record-at-a-time precomputation stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub enum PrecomputeStage {
    ReserveBacking,
    IndexMaterials,
    IndexGlazingMaterials,
    IndexGasMaterials,
    IndexConstructions,
    IndexSurfaces,
    Zones,
    Surfaces,
    Thermostats,
    Windows,
    ShadingSurfaces,
    Projections,
    PrepareSolar,
    ReceiverCasters,
    Enclosures,
    SkyShading,
    Faults,
    Complete,
    CountWindowHosts,
}

pub const P7C1_PRECOMPUTE_STAGES: [PrecomputeStage; 19] = [
    PrecomputeStage::ReserveBacking,
    PrecomputeStage::IndexMaterials,
    PrecomputeStage::IndexGlazingMaterials,
    PrecomputeStage::IndexGasMaterials,
    PrecomputeStage::IndexConstructions,
    PrecomputeStage::IndexSurfaces,
    PrecomputeStage::Zones,
    PrecomputeStage::Surfaces,
    PrecomputeStage::Thermostats,
    PrecomputeStage::CountWindowHosts,
    PrecomputeStage::Windows,
    PrecomputeStage::ShadingSurfaces,
    PrecomputeStage::Projections,
    PrecomputeStage::PrepareSolar,
    PrecomputeStage::ReceiverCasters,
    PrecomputeStage::Enclosures,
    PrecomputeStage::SkyShading,
    PrecomputeStage::Faults,
    PrecomputeStage::Complete,
];

/// 🧮️ Cursor state for deterministic, resumable model precomputation.
#[derive(Clone, Debug, Serialize, Deserialize, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
pub struct PrecomputeBuilder {
    output: PrecomputedModel,
    stage: PrecomputeStage,
    cursor: usize,
    reserve_cursor: u8,
    backing_rejected: bool,
    projection_cursor: u8,
    projection_count: usize,
    projection_vertex: usize,
    projection_frame: Option<ApertureProjection>,
    construction_cursor: Option<OpaqueConstructionCursor>,
}

impl PrecomputeBuilder {
    pub fn retained_wire_signature(&self) -> [u64; 17] {
        let [left, right, bottom, top] = self.projection_frame.map_or([0; 4], |frame| frame.retained_bounds());
        [
            self.stage as u64,
            self.cursor as u64,
            self.reserve_cursor as u64,
            self.backing_rejected as u64,
            self.projection_cursor as u64,
            self.output.casters.len() as u64,
            self.output.maximum_enclosure_faces as u64,
            self.output.zone_order.len().wrapping_add(self.output.surface_order.len()).wrapping_add(self.output.window_order.len()) as u64,
            self.projection_vertex as u64,
            self.projection_frame.is_some() as u64,
            left, right, bottom, top,
            self.construction_cursor.is_some() as u64,
            self.construction_cursor.as_ref().map_or(0, |cursor| cursor.layer as u64),
            self.construction_cursor.as_ref().is_some_and(|cursor| cursor.completed) as u64,
        ]
    }

    pub fn new(zone_timestep_minutes: u32, system_timestep_minutes: u32) -> Self {
        Self {
            output: PrecomputedModel { zone_timestep_s: zone_timestep_minutes.max(1) as f64 * 60.0, system_timestep_s: system_timestep_minutes.max(1) as f64 * 60.0, ..PrecomputedModel::default() },
            stage: PrecomputeStage::ReserveBacking,
            cursor: 0,
            reserve_cursor: 0,
            backing_rejected: false,
            projection_cursor: 0,
            projection_count: 0,
            projection_vertex: 0,
            projection_frame: None,
            construction_cursor: None,
        }
    }

    pub fn stage(&self) -> PrecomputeStage {
        self.stage
    }

    pub fn set_stage_for_gate(&mut self, stage: PrecomputeStage) {
        self.stage = stage;
    }

    pub fn is_complete(&self) -> bool {
        self.stage == PrecomputeStage::Complete
    }

    pub fn backing_rejected(&self) -> bool {
        let tables = [
            self.output.zone_geometry.faulted(),
            self.output.surfaces.faulted(),
            self.output.windows.faulted(),
            self.output.opaque_doors.faulted(),
            self.output.enclosures.faulted(),
            self.output.default_setpoints.faulted(),
            self.output.zone_indices.faulted(),
            self.output.surface_indices.faulted(),
            self.output.material_indices.faulted(),
            self.output.glazing_indices.faulted(),
            self.output.gas_indices.faulted(),
            self.output.construction_indices.faulted(),
            self.output.fault_severity.faulted(),
        ];
        self.backing_rejected || tables.into_iter().any(|faulted| faulted)
    }

    pub fn finish(self) -> PrecomputedModel {
        debug_assert!(self.is_complete());
        self.output
    }

    fn advance(&mut self, stage: PrecomputeStage) {
        self.stage = stage;
        self.cursor = 0;
        self.projection_cursor = 0;
    }

    fn reject(&mut self) {
        self.backing_rejected = true;
        self.stage = PrecomputeStage::Complete;
    }

    /// 📏️ Uses gross and glazing areas validated by the owner of the same original model.
    /// 🎟️ Advances a surface under the caller's retained work and allocation authority.
    pub fn step_with_geometry_funded(
        &mut self,
        model: &Model,
        surfaces: &FixedTable<EntityId, f64>,
        windows: &FixedTable<EntityId, f64>,
        grant: semio_framework_value::RetainedCloneGrant,
    ) -> Result<Option<semio_framework_value::RetainedCloneProgress>, model::ModelRefusal> {
        if let Some(door) = model.doors.first() {
            return Err(model::ModelRefusal { rule: model::ModelRule::DoorThermalUnsupported, entity: door.id.0 });
        }
        if self.stage == PrecomputeStage::Surfaces {
            if let Some(surface) = model.surfaces.get(self.cursor) {
                let area = surfaces.get(&surface.id).copied().filter(|area| area.is_finite() && *area > 0.0)
                    .ok_or(model::ModelRefusal { rule: model::ModelRule::SurfaceInvalid, entity: surface.id.0 })?;
                return self.step_surface_funded(model, Some(area), grant)
                    .map_err(|_| model::ModelRefusal { rule: model::ModelRule::CapacityExceeded, entity: surface.id.0 });
            }
        }
        self.step_with_geometry(model, surfaces, windows)?;
        Ok(Some(semio_framework_value::RetainedCloneProgress::default()))
    }

    pub fn step_with_geometry(&mut self, model: &Model, surfaces: &FixedTable<EntityId, f64>, windows: &FixedTable<EntityId, f64>) -> Result<(), model::ModelRefusal> {
        if let Some(door) = model.doors.first() {
            return Err(model::ModelRefusal { rule: model::ModelRule::DoorThermalUnsupported, entity: door.id.0 });
        }
        let measured = |areas: &FixedTable<EntityId, f64>, id| areas.get(&id).copied().filter(|area| area.is_finite() && *area > 0.0);
        match self.stage {
            PrecomputeStage::Surfaces => {
                if let Some(surface) = model.surfaces.get(self.cursor) {
                    let area = measured(surfaces, surface.id).ok_or(model::ModelRefusal { rule: model::ModelRule::SurfaceInvalid, entity: surface.id.0 })?;
                    self.step_surface(model, Some(area));
                    return Ok(());
                }
            }
            PrecomputeStage::Windows => {
                if let Some(window) = model.fenestrations.get(self.cursor) {
                    let refusal = model::ModelRefusal { rule: model::ModelRule::FenestrationPolygon, entity: window.id.0 };
                    let area = measured(windows, window.id).ok_or(refusal)?;
                    let host = self.output.surfaces.get(&window.surface_id).ok_or(model::ModelRefusal { rule: model::ModelRule::FenestrationHost, entity: window.id.0 })?;
                    if area - host.area_m2 > OPENING_AREA_TOLERANCE_M2 {
                        return Err(model::ModelRefusal { rule: model::ModelRule::FenestrationAreaExceedsHost, entity: window.id.0 });
                    }
                    self.step_window(model, Some(area));
                    return Ok(());
                }
            }
            _ => {}
        }
        self.step(model)
    }

    pub fn step(&mut self, model: &Model) -> Result<(), model::ModelRefusal> {
        if let Some(door) = model.doors.first() {
            return Err(model::ModelRefusal { rule: model::ModelRule::DoorThermalUnsupported, entity: door.id.0 });
        }
        if self.stage == PrecomputeStage::PrepareSolar {
            return self.step_prepare_solar();
        }
        if self.stage == PrecomputeStage::SkyShading {
            return self.step_sky_shading();
        }
        if self.stage == PrecomputeStage::Projections {
            return self.step_projection(model);
        }
        self.step_validated(model);
        Ok(())
    }

    fn step_validated(&mut self, model: &Model) {
        match self.stage {
            PrecomputeStage::ReserveBacking => self.step_reserve(model),
            PrecomputeStage::IndexMaterials => self.step_index(model.materials.get(self.cursor).map(|m| m.id), PrecomputeStage::IndexGlazingMaterials, |output| &mut output.material_indices),
            PrecomputeStage::IndexGlazingMaterials => self.step_index(model.glazing_materials.get(self.cursor).map(|m| m.id), PrecomputeStage::IndexGasMaterials, |output| &mut output.glazing_indices),
            PrecomputeStage::IndexGasMaterials => self.step_index(model.gas_materials.get(self.cursor).map(|m| m.id), PrecomputeStage::IndexConstructions, |output| &mut output.gas_indices),
            PrecomputeStage::IndexConstructions => self.step_index(model.constructions.get(self.cursor).map(|c| c.id), PrecomputeStage::IndexSurfaces, |output| &mut output.construction_indices),
            PrecomputeStage::IndexSurfaces => self.step_index(model.surfaces.get(self.cursor).map(|s| s.id), PrecomputeStage::Zones, |output| &mut output.surface_indices),
            PrecomputeStage::Zones => {
                if let Some(zone) = model.zones.get(self.cursor) {
                    let _ = self.output.zone_geometry.insert(zone.id, ZoneGeometry::default());
                    let _ = self.output.default_setpoints.insert(zone.id, ResolvedSetpoints { heating_c: 20.0, cooling_c: 26.0, heating_throttle_k: 2.0, cooling_throttle_k: 2.0 });
                    let _ = self.output.zone_indices.insert(zone.id, self.cursor);
                    self.output.zone_order.push(zone.id);
                    self.cursor += 1;
                } else {
                    self.advance(PrecomputeStage::Surfaces);
                }
            }
            PrecomputeStage::Surfaces => {
                if self.cursor < model.surfaces.len() {
                    self.step_surface(model, None);
                } else {
                    self.advance(PrecomputeStage::Thermostats);
                }
            }
            PrecomputeStage::Thermostats => {
                if let Some(thermostat) = model.thermostats.get(self.cursor) {
                    let _ = self.output.default_setpoints.insert(thermostat.zone_id, ResolvedSetpoints { heating_c: 20.0, cooling_c: 26.0, heating_throttle_k: thermostat.heating_throttle_range_k, cooling_throttle_k: thermostat.cooling_throttle_range_k });
                    self.cursor += 1;
                } else {
                    self.advance(PrecomputeStage::CountWindowHosts);
                }
            }
            PrecomputeStage::CountWindowHosts => self.step_count_window_hosts(model),
            PrecomputeStage::Windows => {
                if self.cursor < model.fenestrations.len() {
                    self.step_window(model, None);
                } else {
                    self.advance(PrecomputeStage::ShadingSurfaces);
                }
            }
            PrecomputeStage::ShadingSurfaces => {
                if let Some(shade) = model.shading_surfaces.get(self.cursor) {
                    if !self.push_caster(shade.vertices_m.iter().map(|vertex| rotate(*vertex, model.site.north_axis_deg))) {
                        return self.reject();
                    }
                    self.cursor += 1;
                } else {
                    self.advance(PrecomputeStage::Projections);
                }
            }
            PrecomputeStage::Projections => unreachable!(),
            PrecomputeStage::PrepareSolar => unreachable!("prepared by step"),
            PrecomputeStage::ReceiverCasters => self.step_receiver_casters(),
            PrecomputeStage::Enclosures => {
                if let Some(zone_id) = self.output.zone_order.get(self.cursor).copied() {
                    if !self.step_enclosure(model, zone_id) {
                        return self.reject();
                    }
                    self.cursor += 1;
                } else {
                    self.advance(PrecomputeStage::SkyShading);
                }
            }
            PrecomputeStage::SkyShading => unreachable!("prepared by step"),
            PrecomputeStage::Faults => {
                if let Some(fault) = model.faults.get(self.cursor) {
                    let _ = self.output.fault_severity.insert(fault.target_equipment_id, fault.severity);
                    self.cursor += 1;
                } else {
                    self.advance(PrecomputeStage::Complete);
                }
            }
            PrecomputeStage::Complete => {}
        }
    }

    fn step_reserve(&mut self, model: &Model) {
        let rejected = match self.reserve_cursor {
            0 => self.output.zone_geometry.admit(model.zones.len()).is_err(),
            1 => self.output.surfaces.admit(model.surfaces.len()).is_err(),
            2 => self.output.windows.admit(model.fenestrations.len()).is_err(),
            3 => self.output.enclosures.admit(model.zones.len()).is_err(),
            4 => self.output.default_setpoints.admit(model.zones.len()).is_err(),
            5 => self.output.zone_indices.admit(model.zones.len()).is_err(),
            6 => self.output.surface_indices.admit(model.surfaces.len()).is_err(),
            7 => self.output.material_indices.admit(model.materials.len()).is_err(),
            8 => self.output.glazing_indices.admit(model.glazing_materials.len()).is_err(),
            9 => self.output.gas_indices.admit(model.gas_materials.len()).is_err(),
            10 => self.output.construction_indices.admit(model.constructions.len()).is_err(),
            11 => self.output.fault_severity.admit(model.faults.len()).is_err(),
            12 => self.output.zone_order.try_reserve_exact(model.zones.len()).is_err(),
            13 => self.output.surface_order.try_reserve_exact(model.surfaces.len()).is_err(),
            14 => self.output.window_order.try_reserve_exact(model.fenestrations.len()).is_err(),
            _ => {
                self.advance(PrecomputeStage::IndexMaterials);
                return;
            }
        };
        if rejected {
            self.reject();
        } else {
            self.reserve_cursor += 1;
        }
    }

    fn step_index(&mut self, id: Option<EntityId>, next: PrecomputeStage, table: impl FnOnce(&mut PrecomputedModel) -> &mut FixedTable<EntityId, usize>) {
        if let Some(id) = id {
            let _ = table(&mut self.output).insert(id, self.cursor);
            self.cursor += 1;
        } else {
            self.advance(next);
        }
    }

    fn push_caster(&mut self, polygon: impl Iterator<Item = [f64; 3]>) -> bool {
        let mut owned = Vec::new();
        let (lower, _) = polygon.size_hint();
        if owned.try_reserve_exact(lower.max(3)).is_err() {
            return false;
        }
        owned.extend(polygon);
        self.output.casters.push(owned);
        true
    }

    fn step_surface(&mut self, model: &Model, gross_area_m2: Option<f64>) {
        let grant = semio_framework_value::RetainedCloneGrant {
            maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX,
            maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX,
        };
        if self.step_surface_funded(model, gross_area_m2, grant).is_err() { self.reject(); }
    }

    fn step_surface_funded(
        &mut self,
        model: &Model,
        gross_area_m2: Option<f64>,
        grant: semio_framework_value::RetainedCloneGrant,
    ) -> Result<Option<semio_framework_value::RetainedCloneProgress>, ()> {
        use semio_framework_value::RetainedCloneProgress;
        let surface = &model.surfaces[self.cursor];
        if grant.maximum_items < 1 || grant.maximum_depth < 1 { return Ok(None); }
        if self.construction_cursor.is_none() {
            self.construction_cursor = Some(OpaqueConstructionCursor::new(surface.construction_id, self.output.balance_step_s()));
            return Ok(Some(RetainedCloneProgress { copied_items: 1, ..Default::default() }));
        }
        let cursor = self.construction_cursor.as_mut().expect("construction cursor exists");
        if !cursor.completed {
            return cursor.step_funded(model, &self.output.material_indices, &self.output.construction_indices, grant);
        }
        let quote = cursor.clone().finish().ok_or(())?;
        let polygon_bytes = surface.vertices_m.len().checked_mul(std::mem::size_of::<[f64; 3]>()).ok_or(())?;
        let chain_bytes = quote.nodes.checked_mul(2).and_then(|nodes| nodes.checked_sub(1))
            .and_then(|nodes| nodes.checked_mul(std::mem::size_of::<f64>())).ok_or(())?;
        let minimum = RetainedCloneProgress {
            copied_items: 1, copied_bytes: polygon_bytes,
            retained_capacity_bytes: polygon_bytes.checked_add(chain_bytes).ok_or(())?, released_bytes: 0,
        };
        if !minimum.fits(grant) { return Ok(None); }
        let mut polygon = Vec::new();
        polygon.try_reserve_exact(surface.vertices_m.len()).map_err(|_| ())?;
        polygon.extend(surface.vertices_m.iter().map(|vertex| rotate(*vertex, model.site.north_axis_deg)));
        let normal = polygon_normal(&polygon);
        let orientation = surface_tilt_azimuth(normal, 0.0);
        let gross = gross_area_m2.unwrap_or_else(|| planar_surface_area_m2(&surface.vertices_m));
        let construction = opaque_construction_from_quote(model, &self.output.material_indices, &self.output.construction_indices, surface.construction_id, self.output.balance_step_s(), quote).ok_or(())?;
        let record = SurfacePrecompute {
            zone_id: surface.zone_id,
            class: surface.class,
            boundary: surface.outside_boundary_condition,
            centroid_height_m: polygon.iter().map(|vertex| vertex[2]).sum::<f64>() / polygon.len().max(1) as f64,
            polygon,
            solar_triangles: Vec::new(),
            normal,
            gross_area_m2: gross,
            area_m2: gross,
            tilt_deg: orientation.tilt_deg,
            azimuth_deg: orientation.azimuth_deg,
            sun_exposed: surface.sun_exposed && matches!(surface.outside_boundary_condition, OutsideBoundary::OutdoorAir),
            wind_exposed: surface.wind_exposed && matches!(surface.outside_boundary_condition, OutsideBoundary::OutdoorAir),
            chain: construction.chain,
            outside_solar_absorptance: construction.outside_solar_absorptance,
            outside_emissivity: construction.outside_emissivity,
            inside_solar_absorptance: construction.inside_solar_absorptance,
            inside_emissivity: construction.inside_emissivity,
            roughness_multiplier: construction.roughness_multiplier,
            sky_isotropic_ratio: 1.0,
            sky_horizon_ratio: 1.0,
            casters: Vec::new(),
            windows: Vec::new(),
            opening_count: 0,
        };
        let retained = record.polygon.capacity().checked_mul(std::mem::size_of::<[f64; 3]>())
            .and_then(|bytes| record.chain.conductance_w_m2k.capacity().checked_mul(std::mem::size_of::<f64>()).and_then(|chain| bytes.checked_add(chain)))
            .and_then(|bytes| record.chain.capacitance_j_m2k.capacity().checked_mul(std::mem::size_of::<f64>()).and_then(|chain| bytes.checked_add(chain)))
            .ok_or(())?;
        let receipt = RetainedCloneProgress { retained_capacity_bytes: retained, ..minimum };
        if !receipt.fits(grant) { return Err(()); }
        if !self.output.zone_geometry.contains_key(&surface.zone_id) || self.output.surfaces.contains_key(&surface.id) { return Err(()); }
        let nodes = record.chain.nodes();
        if self.output.surfaces.insert(surface.id, record).is_err() { return Err(()); }
        self.output.maximum_nodes = self.output.maximum_nodes.max(nodes);
        let geometry = self.output.zone_geometry.get_mut(&surface.zone_id).expect("zone was checked");
        if matches!(surface.class, SurfaceClass::Floor | SurfaceClass::Ground) { geometry.floor_area_m2 += gross; }
        if matches!(surface.outside_boundary_condition, OutsideBoundary::OutdoorAir) {
            geometry.exterior_area_m2 += gross;
            if matches!(surface.class, SurfaceClass::ExteriorWall) {
                geometry.exterior_wall_area_m2 += gross;
            }
        }
        if matches!(surface.class, SurfaceClass::Roof | SurfaceClass::Ceiling) { geometry.roof_area_m2 += gross; }
        self.output.surface_order.push(surface.id);
        self.construction_cursor = None;
        self.cursor += 1;
        Ok(Some(receipt))
    }

    pub(super) fn step_count_window_hosts(&mut self, model: &Model) {
        if let Some(window) = model.fenestrations.get(self.cursor) {
            if let Some(host) = self.output.surfaces.get_mut(&window.surface_id) {
                host.opening_count += 1;
                self.projection_count += usize::from(window.overhang_depth_m > 0.0) + 2 * usize::from(window.fin_depth_m > 0.0);
            }
            self.cursor += 1;
            return;
        }
        if let Some(door) = model.doors.get(self.cursor - model.fenestrations.len()) {
            if let Some(host) = self.output.surfaces.get_mut(&door.surface_id) { host.opening_count += 1; }
            self.cursor += 1;
            return;
        }
        if self.output.casters.try_reserve_exact(model.shading_surfaces.len() + self.projection_count).is_err() {
            return self.reject();
        }
        self.advance(PrecomputeStage::Windows);
    }

    fn step_window(&mut self, model: &Model, measured_area_m2: Option<f64>) {
        let fenestration = &model.fenestrations[self.cursor];
        self.cursor += 1;
        let Some(host) = self.output.surfaces.get(&fenestration.surface_id) else { return };
        let north = model.site.north_axis_deg;
        let own: Vec<[f64; 3]> = fenestration.vertices_m.iter().map(|vertex| rotate(*vertex, north)).collect();
        let polygon = place_aperture(&host.polygon, &own, fenestration.area_m2, fenestration.height_m, fenestration.sill_height_m, host.windows.len(), host.opening_count);
        let glazing = fenestration.glazing_construction_id.and_then(|id| self.output.construction_indices.get(&id).and_then(|index| model.constructions.get(*index))).and_then(|construction| {
            let panes: Vec<Pane> = construction
                .layer_material_ids
                .iter()
                .step_by(2)
                .filter_map(|id| self.output.glazing_indices.get(id).and_then(|index| model.glazing_materials.get(*index)))
                .map(|glass| Pane {
                    thickness_m: glass.thickness_m,
                    conductivity_w_m_k: glass.conductivity_w_m_k,
                    solar_transmittance: glass.solar_transmittance,
                    solar_reflectance_front: glass.solar_reflectance_front,
                    solar_reflectance_back: glass.solar_reflectance_back,
                    infrared_transmittance: glass.infrared_transmittance,
                    infrared_emissivity_front: glass.infrared_emissivity_front,
                    infrared_emissivity_back: glass.infrared_emissivity_back,
                })
                .collect();
            let gaps: Vec<Gap> = construction.layer_material_ids.iter().skip(1).step_by(2).filter_map(|id| self.output.gas_indices.get(id).and_then(|index| model.gas_materials.get(*index))).map(|gas| Gap { width_m: gas.thickness_m, gas: gas.gas }).collect();
            GlazingSystem::layered(&panes, &gaps)
        });
        let glazing = glazing.unwrap_or_else(|| GlazingSystem::simple(fenestration.u_value_w_m2k, fenestration.shgc));
        let normal = host.normal;
        let orientation = surface_tilt_azimuth(normal, 0.0);
        let record = WindowPrecompute {
            zone_id: host.zone_id,
            surface_id: fenestration.surface_id,
            area_m2: measured_area_m2.unwrap_or_else(|| {
                if fenestration.vertices_m.is_empty() {
                    fenestration.area_m2
                } else {
                    planar_surface_area_m2(&fenestration.vertices_m)
                }
            }),
            height_m: fenestration.height_m.max(1e-3),
            centroid_height_m: polygon.iter().map(|vertex| vertex[2]).sum::<f64>() / polygon.len().max(1) as f64,
            polygon,
            solar_triangles: Vec::new(),
            normal,
            tilt_deg: orientation.tilt_deg,
            azimuth_deg: orientation.azimuth_deg,
            sun_exposed: host.sun_exposed,
            wind_exposed: host.wind_exposed,
            coefficient_adjustment: rated_coefficient_adjustment(&glazing),
            glazing,
            sky_isotropic_ratio: 1.0,
            sky_horizon_ratio: 1.0,
            casters: Vec::new(),
        };
        let area = record.area_m2;
        let _ = self.output.windows.insert(fenestration.id, record);
        self.output.window_order.push(fenestration.id);
        if let Some(host) = self.output.surfaces.get_mut(&fenestration.surface_id) {
            host.area_m2 = (host.area_m2 - area).max(0.0);
            if host.windows.try_reserve(1).is_err() {
                return self.reject();
            }
            host.windows.push(fenestration.id);
        }
    }

    fn step_projection(&mut self, model: &Model) -> Result<(), model::ModelRefusal> {
        let Some(fenestration) = model.fenestrations.get(self.cursor) else {
            self.advance(PrecomputeStage::PrepareSolar);
            return Ok(());
        };
        let Some(window) = self.output.windows.get(&fenestration.id) else {
            self.next_projection_window();
            return Ok(());
        };
        let refusal = model::ModelRefusal { rule: model::ModelRule::UnsupportedFenestrationProjection, entity: fenestration.id.0 };
        let shades = [(fenestration.overhang_depth_m, fenestration.overhang_offset_m), (fenestration.fin_depth_m, fenestration.fin_offset_m)];
        if shades.iter().any(|&(depth, offset)| !depth.is_finite() || depth < 0.0 || (depth > 0.0 && (!offset.is_finite() || offset < 0.0))) {
            return Err(refusal);
        }

        if shades.iter().any(|&(depth, _)| depth > 0.0) {
            if let Some(&vertex) = window.polygon.get(self.projection_vertex) {
                let mut frame = self.projection_frame.or_else(|| {
                    let host = self.output.surfaces.get(&window.surface_id)?;
                    ApertureProjection::new(window.normal, *host.polygon.first()?)
                }).ok_or(refusal)?;
                if !frame.include(vertex) {
                    return Err(refusal);
                }
                self.projection_frame = Some(frame);
                self.projection_vertex += 1;
                return Ok(());
            }
            let (depth, offset) = shades[usize::from(self.projection_cursor != 0)];
            if depth > 0.0 {
                let polygon = self.projection_frame.and_then(|frame| frame.caster(self.projection_cursor, depth, offset)).ok_or(refusal)?;
                if !self.push_caster(polygon.into_iter()) {
                    self.reject();
                    return Ok(());
                }
            }
        }
        if self.projection_cursor >= 2 {
            self.next_projection_window();
        } else {
            self.projection_cursor += 1;
        }
        Ok(())
    }

    fn next_projection_window(&mut self) {
        self.projection_cursor = 0;
        self.projection_vertex = 0;
        self.projection_frame = None;
        self.cursor += 1;
    }

    fn step_prepare_solar(&mut self) -> Result<(), model::ModelRefusal> {
        let surfaces = self.output.surface_order.len();
        let windows = self.output.window_order.len();
        let refusal = |rule, entity| model::ModelRefusal { rule, entity };
        if self.cursor < surfaces {
            let id = self.output.surface_order[self.cursor];
            let surface = self.output.surfaces.get_mut(&id).expect("indexed surface");
            surface.solar_triangles = prepare_ring(&surface.polygon, surface.normal).map_err(|_| refusal(model::ModelRule::SurfaceInvalid, id.0))?;
        } else if self.cursor < surfaces + windows {
            let id = self.output.window_order[self.cursor - surfaces];
            let window = self.output.windows.get_mut(&id).expect("indexed window");
            window.solar_triangles = prepare_ring(&window.polygon, window.normal).map_err(|_| refusal(model::ModelRule::FenestrationPolygon, id.0))?;
        } else {
            let index = self.cursor - surfaces - windows;
            let Some(caster) = self.output.casters.get(index) else {
                self.advance(PrecomputeStage::ReceiverCasters);
                return Ok(());
            };
            let triangles = prepare_ring(caster, polygon_normal(caster)).map_err(|_| refusal(model::ModelRule::SolarGeometry, 0))?;
            if self.output.caster_triangles.try_reserve(1).is_err() {
                return Err(refusal(model::ModelRule::CapacityExceeded, 0));
            }
            self.output.caster_triangles.push(triangles);
        }
        self.cursor += 1;
        Ok(())
    }

    fn step_receiver_casters(&mut self) {
        let surfaces = self.output.surface_order.len();
        let windows = self.output.window_order.len();
        if self.cursor >= surfaces + windows {
            return self.advance(PrecomputeStage::Enclosures);
        }
        let (origin, normal, sun) = if self.cursor < surfaces {
            let surface = self.output.surfaces.get(&self.output.surface_order[self.cursor]).expect("indexed surface");
            (surface.polygon[0], surface.normal, surface.sun_exposed)
        } else {
            let window = self.output.windows.get(&self.output.window_order[self.cursor - surfaces]).expect("indexed window");
            (window.polygon[0], window.normal, window.sun_exposed)
        };
        let mut casters = Vec::new();
        if sun {
            for (index, caster) in self.output.casters.iter().enumerate() {
                if caster.iter().any(|vertex| dot([vertex[0] - origin[0], vertex[1] - origin[1], vertex[2] - origin[2]], normal) > 1e-6) {
                    if casters.try_reserve(1).is_err() {
                        return self.reject();
                    }
                    casters.push(index);
                }
            }
        }
        if self.cursor < surfaces {
            let id = self.output.surface_order[self.cursor];
            if let Some(surface) = self.output.surfaces.get_mut(&id) {
                surface.casters = casters;
            }
        } else {
            let id = self.output.window_order[self.cursor - surfaces];
            if let Some(window) = self.output.windows.get_mut(&id) {
                window.casters = casters;
            }
        }
        self.cursor += 1;
    }

    fn step_enclosure(&mut self, model: &Model, zone_id: EntityId) -> bool {
        let mut faces = Vec::new();
        for id in &self.output.surface_order {
            if self.output.surfaces.get(id).is_some_and(|surface| surface.zone_id == zone_id) {
                if faces.try_reserve(1).is_err() {
                    return false;
                }
                faces.push(EnclosureFace::Opaque(*id));
            }
        }
        for id in &self.output.window_order {
            if self.output.windows.get(id).is_some_and(|window| window.zone_id == zone_id) {
                if faces.try_reserve(1).is_err() {
                    return false;
                }
                faces.push(EnclosureFace::Window(*id));
            }
        }
        let n = faces.len();
        let describe = |face: &EnclosureFace| match face {
            EnclosureFace::Opaque(id) => {
                let s = self.output.surfaces.get(id).expect("enclosure surface");
                (s.area_m2, s.inside_emissivity, s.inside_solar_absorptance, s.azimuth_deg, s.tilt_deg, matches!(s.class, SurfaceClass::Floor | SurfaceClass::Ground))
            }
            EnclosureFace::Window(id) => {
                let w = self.output.windows.get(id).expect("enclosure window");
                (w.area_m2, w.glazing.emissivity_back[w.glazing.panes - 1], w.glazing.diffuse_transmittance + w.glazing.diffuse_back_absorptance_total(), w.azimuth_deg, w.tilt_deg, false)
            }
        };
        let mut areas = Vec::new();
        let mut emissivities = Vec::new();
        let mut descriptors = Vec::new();
        if areas.try_reserve_exact(n).is_err() || emissivities.try_reserve_exact(n).is_err() || descriptors.try_reserve_exact(n).is_err() {
            return false;
        }
        let mut solar_weight = 0.0;
        let mut radiant_weight = 0.0;
        for face in &faces {
            let d = describe(face);
            areas.push(d.0);
            emissivities.push(d.1);
            solar_weight += d.0 * d.2;
            radiant_weight += d.0 * d.1;
            descriptors.push((d.3, d.4, d.5));
        }
        let _ = model;
        let radiation = if n <= EXACT_ENCLOSURE_FACES {
            let Some((view_factors, exchange_factors)) = enclosure_factors(&areas, &emissivities, &descriptors) else { return false };
            EnclosureRadiation::Exchange { view_factors, exchange_factors }
        } else {
            let Some(participation) = mean_radiant_participation(&areas, &emissivities) else { return false };
            EnclosureRadiation::MeanRadiant { participation }
        };
        self.output.maximum_enclosure_faces = self.output.maximum_enclosure_faces.max(n);
        let _ = self.output.enclosures.insert(zone_id, EnclosurePrecompute { faces, areas_m2: areas, emissivities, radiation, diffuse_solar_multiplier: if solar_weight > 0.01 { 1.0 / solar_weight } else { 0.0 }, radiant_weight_total_m2: radiant_weight });
        true
    }

    fn step_sky_shading(&mut self) -> Result<(), model::ModelRefusal> {
        let surfaces = self.output.surface_order.len();
        let windows = self.output.window_order.len();
        if self.cursor >= surfaces + windows {
            self.advance(PrecomputeStage::Faults);
            return Ok(());
        }
        let casters = &self.output.casters;
        if self.cursor < surfaces {
            let id = self.output.surface_order[self.cursor];
            let Some(surface) = self.output.surfaces.get(&id) else { return Ok(()) };
            if surface.sun_exposed && !surface.casters.is_empty() {
                let openings = surface.windows.iter().filter_map(|window| self.output.windows.get(window)).map(|window| PreparedRing { vertices: &window.polygon, triangles: &window.solar_triangles });
                let caster_rings = surface.casters.iter().map(|index| PreparedRing { vertices: &casters[*index], triangles: &self.output.caster_triangles[*index] });
                let receiver = PreparedRing { vertices: &surface.polygon, triangles: &surface.solar_triangles };
                let (isotropic, horizon) = try_prepared_sky_diffuse_shading_ratios(receiver, surface.normal, openings, caster_rings).map_err(|_| model::ModelRefusal { rule: model::ModelRule::SolarGeometry, entity: id.0 })?;
                if let Some(surface) = self.output.surfaces.get_mut(&id) {
                    surface.sky_isotropic_ratio = isotropic;
                    surface.sky_horizon_ratio = horizon;
                }
            }
        } else {
            let id = self.output.window_order[self.cursor - surfaces];
            let Some(window) = self.output.windows.get(&id) else { return Ok(()) };
            if window.sun_exposed && !window.casters.is_empty() {
                let receiver = PreparedRing { vertices: &window.polygon, triangles: &window.solar_triangles };
                let caster_rings = window.casters.iter().map(|index| PreparedRing { vertices: &casters[*index], triangles: &self.output.caster_triangles[*index] });
                let (isotropic, horizon) = try_prepared_sky_diffuse_shading_ratios(receiver, window.normal, std::iter::empty(), caster_rings).map_err(|_| model::ModelRefusal { rule: model::ModelRule::SolarGeometry, entity: id.0 })?;
                if let Some(window) = self.output.windows.get_mut(&id) {
                    window.sky_isotropic_ratio = isotropic;
                    window.sky_horizon_ratio = horizon;
                }
            }
        }
        self.cursor += 1;
        Ok(())
    }
}
// #endregion 🔖️PrecomputeBuilder
