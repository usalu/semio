//! 🎛️ DIN EN 16798 comfort, ventilation system and method models with the usage, category and pollution parsers.

use super::*;

/// 🎛️ Comfort evaluation model wire values (EN 16798-1 §7 / Annex A) — single source of truth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComfortModel {
    FixedHvac,
    FixedHvacSeasonalOperating,
    FixedHvacPersonalFan,
    Adaptive,
}

impl ComfortModel {
    pub fn parse(s: &str) -> Self {
        match s.trim() {
            "adaptive" => Self::Adaptive,
            "fixed_hvac" => Self::FixedHvac,
            "fixed_hvac_seasonal_operating" => Self::FixedHvacSeasonalOperating,
            "fixed_hvac_personal_fan" => Self::FixedHvacPersonalFan,
            _ => Self::FixedHvac,
        }
    }

    pub const fn is_fixed_hvac(self) -> bool { matches!(self, Self::FixedHvac | Self::FixedHvacSeasonalOperating | Self::FixedHvacPersonalFan) }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FixedHvac => "fixed_hvac",
            Self::FixedHvacSeasonalOperating => "fixed_hvac_seasonal_operating",
            Self::FixedHvacPersonalFan => "fixed_hvac_personal_fan",
            Self::Adaptive => "adaptive",
        }
    }
}

/// 🌬️ Ventilation system type wire values (EN 16798-3) — single source of truth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VentSystemType {
    CentralMech,
    DecentralMech,
    Natural,
}

impl VentSystemType {
    pub fn parse(s: &str) -> Self {
        match s.trim() {
            "decentral_mech" => Self::DecentralMech,
            "natural" => Self::Natural,
            _ => Self::CentralMech,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CentralMech => "central_mech",
            Self::DecentralMech => "decentral_mech",
            Self::Natural => "natural",
        }
    }
}

/// 🌬️ EN 16798-1 §6.3 ventilation design method wire values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VentMethod {
    Method1PerceivedAirQuality,
    Method2LimitConcentration,
    Method3PredefinedRates,
}

impl VentMethod {
    pub fn parse(s: &str) -> Self {
        match s.trim() {
            "method_2_limit_concentration" => Self::Method2LimitConcentration,
            "method_3_predefined_rates" => Self::Method3PredefinedRates,
            _ => Self::Method1PerceivedAirQuality,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Method1PerceivedAirQuality => "method_1_perceived_air_quality",
            Self::Method2LimitConcentration => "method_2_limit_concentration",
            Self::Method3PredefinedRates => "method_3_predefined_rates",
        }
    }
}

pub(super) fn loc(en: impl Into<String>, de: impl Into<String>) -> LocalizedCopy {
    LocalizedCopy::new(en, de)
}

/// 💨 A volume flow in m³/h or a mass flow in kg/h as a row compares it. The shared quantities know no flow, so the title of the row names the unit; `VentilationRate` is an air change rate in 1/h.
pub(super) fn hourly(flow: f64) -> Quantity {
    Quantity::new(QuantityKind::Dimensionless, flow)
}

/// 🧭️ `path` as far as the document holds it: a field inside a record that is not recorded leads to the place of the record, so "show the field" always leads somewhere.
fn within_records(path: String, records: &[(&str, bool)]) -> String {
    let absent = records.iter().filter(|(_, recorded)| !recorded).find_map(|(record, _)| path.find(&format!(".{record}.")).map(|at| at + 1 + record.len()));
    absent.map_or_else(|| path.clone(), |end| path[..end].to_owned())
}

pub(super) fn zone_subject(zone: &ZoneDocument, path: String) -> SubjectRef {
    SubjectRef::new(
        &zone.id,
        within_records(path, &[("localThermalComfort", zone.local_thermal_comfort.is_some()), ("hourlyComfort", zone.hourly_comfort.is_some()), ("unoccupiedVentilation", zone.unoccupied_ventilation.is_some())]),
        loc(
            format!("Zone: {}", zone.name),
            format!("Raumzone: {}", zone.name),
        ),
    )
}

pub(super) fn vent_subject(vent: &VentSystemDocument, path: String) -> SubjectRef {
    SubjectRef::new(
        &vent.id,
        within_records(path, &[("inspectionEvidence", vent.inspection_evidence.is_some()), ("monthlyFanEvidence", vent.monthly_fan_evidence.is_some())]),
        loc(
            format!("Ventilation system «{}»", vent.name),
            format!("Lüftungsanlage «{}»", vent.name),
        ),
    )
}

pub fn parse_usage(s: &str) -> OccupancyType {
    match s.to_ascii_lowercase().as_str() {
        "residential" | "residential_living" | "residential_bedroom" => OccupancyType::Residential,
        "classroom" => OccupancyType::Classroom,
        "retail" => OccupancyType::Retail,
        "meeting" => OccupancyType::Meeting,
        "kitchen" => OccupancyType::Kitchen,
        "corridor" => OccupancyType::Corridor,
        _ => OccupancyType::Office,
    }
}

/// 🏷️ EN 16798-1 IEQ category I–IV.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComfortCategory { I, II, III, IV }

impl ComfortCategory {
    /// 🔑️ Key of the category in the ids of the registry tables.
    pub(crate) fn key(self) -> &'static str {
        match self { Self::I => "category-i", Self::II => "category-ii", Self::III => "category-iii", Self::IV => "category-iv" }
    }
}

pub fn parse_category(s: &str) -> ComfortCategory {
    match s.trim().to_ascii_uppercase().as_str() {
        "I" | "1" => ComfortCategory::I,
        "III" | "3" => ComfortCategory::III,
        "IV" | "4" => ComfortCategory::IV,
        _ => ComfortCategory::II,
    }
}

/// 🏭️ Building pollution class for ventilation rate method (EN 16798-1 Table B.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollutionClass { VeryLow, Low, NonLow }

pub fn parse_pollution(s: &str) -> PollutionClass {
    match s.to_ascii_lowercase().replace('-', "_").as_str() {
        "very_low" | "verylow" => PollutionClass::VeryLow,
        "non_low" | "nonlow" | "high" => PollutionClass::NonLow,
        _ => PollutionClass::Low,
    }
}
