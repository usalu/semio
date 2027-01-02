//! 🚫️ Why a model is refused before a run: one language-neutral rule and the entity that broke it, plus the per-entity laws that [`Model::validate`] and the job's incremental validation share.

use super::*;

/// 🚫️ One reason a run refuses a model. The code is stable across languages; 0 is never a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelRule {
    CapacityExceeded = 1,
    DuplicateZone,
    NoZones,
    DuplicateMaterial,
    DuplicateConstruction,
    DuplicateSurface,
    ZoneVolume,
    MaterialProperties,
    ConstructionEmpty,
    ConstructionUnknownLayer,
    SurfaceInvalid,
    InterzoneMissing,
    FenestrationHost,
    ZoneReference,
    PvThermal,
    GlazingProperties,
    GasProperties,
    FenestrationProperties,
    FenestrationGlazing,
    ScheduleReference,
    GlazingStack,
    DuplicateZoneName,
    FenestrationPolygon,
    FenestrationAreaExceedsHost,
    UnsupportedFenestrationProjection,
    SolarGeometry,
    FenestrationOutsideHost,
    DuplicateDoor,
    DoorHost,
    DoorProperties,
    DoorConstruction,
    DoorPolygon,
    OpeningArea,
    OpeningPair,
    DoorThermalUnsupported,
    OpeningOverlap,
    PlantFluid,
}

impl ModelRule {
    pub const ALL: [Self; 37] = [Self::CapacityExceeded, Self::DuplicateZone, Self::NoZones, Self::DuplicateMaterial, Self::DuplicateConstruction, Self::DuplicateSurface, Self::ZoneVolume, Self::MaterialProperties, Self::ConstructionEmpty, Self::ConstructionUnknownLayer, Self::SurfaceInvalid, Self::InterzoneMissing, Self::FenestrationHost, Self::ZoneReference, Self::PvThermal, Self::GlazingProperties, Self::GasProperties, Self::FenestrationProperties, Self::FenestrationGlazing, Self::ScheduleReference, Self::GlazingStack, Self::DuplicateZoneName, Self::FenestrationPolygon, Self::FenestrationAreaExceedsHost, Self::UnsupportedFenestrationProjection, Self::SolarGeometry, Self::FenestrationOutsideHost, Self::DuplicateDoor, Self::DoorHost, Self::DoorProperties, Self::DoorConstruction, Self::DoorPolygon, Self::OpeningArea, Self::OpeningPair, Self::DoorThermalUnsupported, Self::OpeningOverlap, Self::PlantFluid];

    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(code: u8) -> Option<Self> {
        Self::ALL.get(usize::from(code).checked_sub(1)?).copied()
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::CapacityExceeded => "capacityExceeded",
            Self::DuplicateZone => "duplicateZone",
            Self::NoZones => "noZones",
            Self::DuplicateMaterial => "duplicateMaterial",
            Self::DuplicateConstruction => "duplicateConstruction",
            Self::DuplicateSurface => "duplicateSurface",
            Self::ZoneVolume => "zoneVolume",
            Self::MaterialProperties => "materialProperties",
            Self::ConstructionEmpty => "constructionEmpty",
            Self::ConstructionUnknownLayer => "constructionUnknownLayer",
            Self::SurfaceInvalid => "surfaceInvalid",
            Self::InterzoneMissing => "interzoneMissing",
            Self::FenestrationHost => "fenestrationHost",
            Self::ZoneReference => "zoneReference",
            Self::PvThermal => "pvThermal",
            Self::GlazingProperties => "glazingProperties",
            Self::GasProperties => "gasProperties",
            Self::FenestrationProperties => "fenestrationProperties",
            Self::FenestrationGlazing => "fenestrationGlazing",
            Self::ScheduleReference => "scheduleReference",
            Self::GlazingStack => "glazingStack",
            Self::DuplicateZoneName => "duplicateZoneName",
            Self::FenestrationPolygon => "fenestrationPolygon",
            Self::FenestrationAreaExceedsHost => "fenestrationAreaExceedsHost",
            Self::UnsupportedFenestrationProjection => "unsupportedFenestrationProjection",
            Self::SolarGeometry => "solarGeometry",
            Self::FenestrationOutsideHost => "fenestrationOutsideHost",
            Self::DuplicateDoor => "duplicateDoor",
            Self::DoorHost => "doorHost",
            Self::DoorProperties => "doorProperties",
            Self::DoorConstruction => "doorConstruction",
            Self::DoorPolygon => "doorPolygon",
            Self::OpeningArea => "openingArea",
            Self::OpeningPair => "openingPair",
            Self::DoorThermalUnsupported => "doorThermalUnsupported",
            Self::OpeningOverlap => "openingOverlap",
            Self::PlantFluid => "plantFluid",
        }
    }
}

/// 🎯️ A rule and the id of the object that broke it: 0 where the model as a whole did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelRefusal {
    pub rule: ModelRule,
    pub entity: u32,
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn fraction(value: f64) -> bool {
    (0.0..=1.0).contains(&value)
}

impl Zone {
    pub fn has_positive_volume(&self) -> bool {
        positive(self.volume_m3)
    }
}

impl Material {
    pub fn has_valid_properties(&self) -> bool {
        positive(self.thickness_m) && positive(self.conductivity_w_m_k) && self.density_kg_m3.is_finite() && self.density_kg_m3 >= 0.0 && self.specific_heat_j_kg_k.is_finite() && self.specific_heat_j_kg_k >= 0.0
    }
}

impl GlazingMaterial {
    pub fn has_valid_properties(&self) -> bool {
        positive(self.thickness_m)
            && positive(self.conductivity_w_m_k)
            && [self.solar_transmittance, self.solar_reflectance_front, self.solar_reflectance_back, self.infrared_transmittance, self.infrared_emissivity_front, self.infrared_emissivity_back].into_iter().all(fraction)
            && self.solar_transmittance + self.solar_reflectance_front <= 1.0
            && self.solar_transmittance + self.solar_reflectance_back <= 1.0
    }
}

impl GasMaterial {
    pub fn has_valid_properties(&self) -> bool {
        positive(self.thickness_m)
    }
}

impl Surface {
    pub fn encloses_area(&self) -> bool {
        self.vertices_m.len() >= 3 && positive(geometry::surface_area_m2(&self.vertices_m))
    }
}

impl Fenestration {
    pub fn has_valid_properties(&self) -> bool {
        positive(self.area_m2) && positive(self.height_m) && positive(self.u_value_w_m2k) && fraction(self.shgc)
    }

    /// 🔶️ An authored polygon must be a polygon in the plane of its host; no polygon is no constraint.
    pub fn polygon_fits(&self, host: &Surface) -> bool {
        self.vertices_m.is_empty() || (self.vertices_m.len() >= 3 && geometry::polygon_lies_on_plane(&self.vertices_m, &host.vertices_m, FENESTRATION_PLANE_TOLERANCE_M))
    }
}

impl Model {
    /// 🪟️ A construction used as glazing, or made only of panes and gases, must alternate one to [`MAX_PANES`] panes with gas gaps.
    pub fn glazing_stack_is_valid(&self, construction: &Construction) -> bool {
        let pane = |id: &EntityId| self.glazing_materials.iter().any(|glazing| glazing.id == *id);
        let gas = |id: &EntityId| self.gas_materials.iter().any(|gas| gas.id == *id);
        let layers = &construction.layer_material_ids;
        let only_glazing = !layers.is_empty() && layers.iter().all(|id| pane(id) || gas(id));
        if !only_glazing && !self.fenestrations.iter().any(|window| window.glazing_construction_id == Some(construction.id)) {
            return true;
        }
        layers.len() % 2 == 1 && layers.len() < 2 * MAX_PANES && layers.iter().enumerate().all(|(index, id)| if index % 2 == 0 { pane(id) } else { gas(id) })
    }
}
