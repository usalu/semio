//! 🧬️ Din18599 snapshot schema — complete building subject (zones, envelope, systems).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use framework_schema::ArtifactSchema;

//#region 🔖️Snapshot

/// 📸️ Persisted Din18599 building energy subject. The monthly climate is parent-owned state and the composed
/// `s.stdio.semio`/`table` child `climateTable` is derived from it; envelope and zones are id-keyed lists; plant systems
/// are nested records. Derived H_T / H_V / Q_P are never stored as free inputs.
#[derive(Clone, Debug, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "WireLimits::admit_limits", validate_controlled = "admit_limits_controlled")]
#[dsl(extension = "din18599")]
#[artifact_schema(id = "s.norm-energy.din18599")]
pub struct Din18599Snapshot {
    #[state(artifact)]
    pub building_category: BuildingCategory,
    #[state(artifact)]
    pub attachment: Attachment,
    #[state(artifact)]
    pub use_class: UseClass,
    #[state(artifact)]
    pub method: CalculationMethod,
    #[state(artifact)]
    pub net_floor_area_m2: f64,
    #[state(artifact)]
    pub heated_volume_m3: f64,
    #[state(artifact)]
    pub geg_qp_factor: f64,
    #[state(artifact)]
    pub delta_u_wb_w_m2k: f64,
    #[state(artifact)]
    pub automation_class: AutomationClass,
    #[state(artifact)]
    pub construction_state: ConstructionState,
    #[dsl(table)]
    #[state(artifact)]
    pub zones: Vec<ThermalZone>,
    #[dsl(table)]
    #[state(artifact)]
    pub elements: Vec<EnvelopeElement>,
    #[state(artifact)]
    pub heating: HeatingSystem,
    #[state(artifact)]
    pub dhw: DhwSystem,
    #[state(artifact)]
    pub ventilation: VentilationSystem,
    #[state(artifact)]
    pub cooling: CoolingSystem,
    #[state(artifact)]
    pub lighting: LightingSystem,
    #[state(artifact)]
    pub renewables: Renewables,
    #[state(artifact)]
    pub climate: MonthlyClimate,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    #[cfg_attr(any(test, feature = "test-support"), serde(with = "semio_s_plugin_norm_compliance::child_identity_oracle"))]
    pub climate_table: Din18599ClimateChild,
    #[state(artifact)]
    pub thermal_bridge_correction: Option<ThermalBridgeCorrectionEvidence>,
    #[state(artifact)]
    pub air_treatment_evidence: Option<AirTreatmentEvidence>,
    #[state(artifact)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stated_zeros: Option<Vec<StatedZero>>,
}

/// 📅️ Whole year or one calendar month of a documented DIN V 18599-3 air-treatment indicator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum AirTreatmentPeriod {
    Annual,
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "01"))]
    #[value(rename = "01")]
    January,
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "02"))]
    #[value(rename = "02")]
    February,
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "03"))]
    #[value(rename = "03")]
    March,
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "04"))]
    #[value(rename = "04")]
    April,
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "05"))]
    #[value(rename = "05")]
    May,
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "06"))]
    #[value(rename = "06")]
    June,
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "07"))]
    #[value(rename = "07")]
    July,
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "08"))]
    #[value(rename = "08")]
    August,
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "09"))]
    #[value(rename = "09")]
    September,
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "10"))]
    #[value(rename = "10")]
    October,
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "11"))]
    #[value(rename = "11")]
    November,
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "12"))]
    #[value(rename = "12")]
    December,
}

impl AirTreatmentPeriod {
    pub const ALL: [Self; 13] = [Self::Annual, Self::January, Self::February, Self::March, Self::April, Self::May, Self::June, Self::July, Self::August, Self::September, Self::October, Self::November, Self::December];

    /// 🏷️ The document value of the JSON and SQLite forms.
    pub fn wire(self) -> &'static str {
        match self {
            Self::Annual => "annual",
            Self::January => "01",
            Self::February => "02",
            Self::March => "03",
            Self::April => "04",
            Self::May => "05",
            Self::June => "06",
            Self::July => "07",
            Self::August => "08",
            Self::September => "09",
            Self::October => "10",
            Self::November => "11",
            Self::December => "12",
        }
    }

    /// 🔎️ The entry with this document value; anything outside the closed list is `None`.
    pub fn from_wire(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|entry| entry.wire() == value)
    }
}

/// 🌡️ Air-treatment process of a documented DIN V 18599-3 indicator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum AirTreatmentProcess {
    Heating,
    Cooling,
    Humidification,
    Dehumidification,
}

impl AirTreatmentProcess {
    pub const ALL: [Self; 4] = [Self::Heating, Self::Cooling, Self::Humidification, Self::Dehumidification];

    /// 🏷️ The document value of the JSON and SQLite forms.
    pub fn wire(self) -> &'static str {
        match self {
            Self::Heating => "heating",
            Self::Cooling => "cooling",
            Self::Humidification => "humidification",
            Self::Dehumidification => "dehumidification",
        }
    }

    /// 🔎️ The entry with this document value; anything outside the closed list is `None`.
    pub fn from_wire(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|entry| entry.wire() == value)
    }
}

/// 🏢️ Confirmed scope of the documented air-treatment evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum AirTreatmentScope {
    NonResidentialMechanicalOutsideAir,
}

impl AirTreatmentScope {
    pub const ALL: [Self; 1] = [Self::NonResidentialMechanicalOutsideAir];

    /// 🏷️ The document value of the JSON and SQLite forms.
    pub fn wire(self) -> &'static str {
        match self {
            Self::NonResidentialMechanicalOutsideAir => "nonResidentialMechanicalOutsideAir",
        }
    }

    /// 🔎️ The entry with this document value; anything outside the closed list is `None`.
    pub fn from_wire(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|entry| entry.wire() == value)
    }
}

/// 🚧️ The value limits a schema record carries beside its structure; decoding and the whole-record mutations refuse what breaks them.
/// See `🔣️.json` and the vectors in `../🧪️tests/🚧️limits/🧫️fixtures/🔣️.json`.
pub trait WireLimits {
    fn admit_limits(&self) -> Result<(), semio_framework_value::ValueError>;
}

/// 🎚️ The same limits on the controlled decoding path.
pub fn admit_limits_controlled<T: WireLimits>(value: &T, control: &mut semio_framework_value::NativeDecodeControl<'_>) -> Result<(), semio_framework_value::ValueError> {
    control.checkpoint()?;
    value.admit_limits()
}

fn limit(holds: bool, refusal: &'static str) -> Result<(), semio_framework_value::ValueError> {
    if holds { Ok(()) } else { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, refusal)) }
}

/// 🔤️ Whether the ECMA 262 class `\S` finds a character, the way the schema's `pattern` reads it.
fn names_a_source(text: &str) -> bool {
    text.chars().any(|c| c != '\u{feff}' && (c == '\u{85}' || !c.is_whitespace()))
}

impl WireLimits for AirTreatmentEvidence {
    fn admit_limits(&self) -> Result<(), semio_framework_value::ValueError> {
        limit(self.indicator_kwh_per_m3_h >= 0.0 && self.airflow_m3_h >= 0.0, "The air-treatment indicator and airflow must not be negative.")?;
        limit(names_a_source(&self.indicator_reference) && names_a_source(&self.airflow_reference), "The air-treatment indicator and airflow must each name a source.")
    }
}

impl WireLimits for Din18599Snapshot {
    fn admit_limits(&self) -> Result<(), semio_framework_value::ValueError> {
        limit(self.net_floor_area_m2 > 0.0, "netFloorAreaM2 must be above 0.")?;
        limit(self.heated_volume_m3 > 0.0, "heatedVolumeM3 must be above 0.")?;
        limit(self.geg_qp_factor > 0.0, "gegQpFactor must be above 0.")?;
        limit(self.delta_u_wb_w_m2k >= 0.0, "deltaUWbWM2k must not be negative.")?;
        semio_s_plugin_norm_compliance::statements_refusal(self.stated_zeros.as_deref()).map_or(Ok(()), |refusal| Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("{} / {}", refusal.en, refusal.de))))
    }
}

impl WireLimits for ThermalZone {
    fn admit_limits(&self) -> Result<(), semio_framework_value::ValueError> {
        limit(self.area_m2 > 0.0 && self.area_m2 <= 1e6, "Zone areaM2 must lie above 0 up to 1000000.")?;
        limit(self.volume_m3 > 0.0 && self.volume_m3 <= 1e7, "Zone volumeM3 must lie above 0 up to 10000000.")?;
        limit((10.0..=30.0).contains(&self.theta_i_heat_c), "Zone thetaIHeatC must lie from 10 to 30.")?;
        limit((18.0..=35.0).contains(&self.theta_i_cool_c), "Zone thetaICoolC must lie from 18 to 35.")?;
        limit(self.occupants <= 10_000, "Zone occupants must lie from 0 to 10000.")?;
        limit((0.0..=100.0).contains(&self.internal_gains_w_m2), "Zone internalGainsWM2 must lie from 0 to 100.")?;
        limit((0.0..=100.0).contains(&self.lighting_power_w_m2), "Zone lightingPowerWM2 must lie from 0 to 100.")?;
        limit((0.0..=1000.0).contains(&self.c_wirk_wh_m2k), "Zone cWirkWhM2k must lie from 0 to 1000.")
    }
}

impl WireLimits for EnvelopeElement {
    fn admit_limits(&self) -> Result<(), semio_framework_value::ValueError> {
        limit(self.area_m2 > 0.0 && self.area_m2 <= 1e5, "Element areaM2 must lie above 0 up to 100000.")?;
        limit(self.u_value_w_m2k >= 0.0, "Element uValueWM2k must not be negative.")?;
        limit((0.0..=360.0).contains(&self.orientation_deg), "Element orientationDeg must lie from 0 to 360.")?;
        limit((0.0..=180.0).contains(&self.tilt_deg), "Element tiltDeg must lie from 0 to 180.")?;
        limit((0.0..=1.0).contains(&self.g_value), "Element gValue must lie from 0 to 1.")?;
        limit((0.0..=1.0).contains(&self.fc), "Element fc must lie from 0 to 1.")?;
        limit(self.transparent_area_ratio.is_none_or(|ratio| (0.0..=1.0).contains(&ratio)), "The transparent area ratio must be between zero and one.")
    }
}

/// 🌡️ Own plausibility limits of a monthly mean outdoor temperature in °C; no standard states them.
pub const OUTDOOR_TEMPERATURE_LIMITS_C: (f64, f64) = (-60.0, 60.0);

/// ☀️ Own plausibility limits of a monthly mean horizontal irradiance in W/m²; no standard states them.
pub const HORIZONTAL_IRRADIANCE_LIMITS_W_M2: (f64, f64) = (0.0, 600.0);

impl WireLimits for MonthlyClimate {
    fn admit_limits(&self) -> Result<(), semio_framework_value::ValueError> {
        limit(self.theta_e_c.iter().all(|value| (OUTDOOR_TEMPERATURE_LIMITS_C.0..=OUTDOOR_TEMPERATURE_LIMITS_C.1).contains(value)), "Monthly thetaEC must lie from -60 to 60.")?;
        limit(self.g_h_w_m2.iter().all(|value| (HORIZONTAL_IRRADIANCE_LIMITS_W_M2.0..=HORIZONTAL_IRRADIANCE_LIMITS_W_M2.1).contains(value)), "Monthly gHWM2 must lie from 0 to 600.")
    }
}

/// 🌬️ Documented adjusted Part 3 indicator and supply airflow for one process and period.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "WireLimits::admit_limits", validate_controlled = "admit_limits_controlled")]
pub struct AirTreatmentEvidence {
    pub period: AirTreatmentPeriod,
    pub process: AirTreatmentProcess,
    pub indicator_kwh_per_m3_h: f64,
    pub airflow_m3_h: f64,
    pub indicator_reference: String,
    pub airflow_reference: String,
    pub scope: AirTreatmentScope,
}

/// 🏷️ Selected base of an extended equivalence assessment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum ThermalBridgeCategory { A, B }

/// 🌉️ Recorded source and temperature-adjusted properties of one bridge.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ThermalBridgeEvidence {
    pub id: String,
    pub source: String,
    pub length_m: f64,
    pub actual_psi_w_mk: f64,
    pub reference_psi_w_mk: Option<f64>,
}

/// 📑️ Explicit selection and evidence for the 2018 extended equivalence method.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ThermalBridgeCorrectionEvidence {
    pub category: ThermalBridgeCategory,
    pub coverage_confirmed: bool,
    #[dsl(table)]
    pub bridges: Vec<ThermalBridgeEvidence>,
}

impl Default for Din18599Snapshot {
    fn default() -> Self {
        crate::subjects::compliant_detached_house()
    }
}
//#endregion 🔖️Snapshot

#[path = "0️⃣️stated-zeros/🦀️.rs"]
mod stated_zeros;
pub use semio_s_plugin_norm_compliance::StatedZero;
pub use stated_zeros::zero_paths;

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `snapshot` schema facet.
pub const SNAPSHOT_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: concat!(include_str!("🦀️.rs"), include_str!("0️⃣️stated-zeros/🦀️.rs")), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") };
//#endregion 🍃️FacetLeaves

use semio_s_plugin_norm_app_surface_live_core as app_surface;

/// 🏢️ Building use class for DIN V 18599-10 usage profiles / GEG reference area.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum UseClass {
    Residential,
    Office,
    School,
    ResidentialUpToTwoDwellings,
    ResidentialMultifamily,
}

/// 🏷️ DIN V 18599-10 Nutzungsprofil for a thermal zone (typed; drives hours / outdoor-air defaults).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum UsageProfile {
    WFH,
    Office,
    School,
}

/// 🌬️ Explicit DIN V 18599-10:2018 ventilation operating schedule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum FanOperatingSchedule {
    IndividualOffice2018,
    GroupOffice2018,
    ClassroomOrKindergarten2018,
}

/// 🕰️ Explicit DIN V 18599-10 occupancy profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum OccupancyProfile {
    IndividualOffice2018,
    GroupOffice2018,
    OpenPlanOffice2018,
    MeetingAndSeminar2018,
    ServiceCounterHall2018,
    Retail2018,
    RefrigeratedFoodRetail2018,
    SchoolClassroom2018,
    LectureHallAuditorium2018,
    PatientBedroom2018,
    HotelRoom2018,
    Canteen2018,
    Restaurant2018,
    CommercialKitchen2018,
    KitchenSupport2018,
    Washrooms2018,
    OtherOccupiedRoom2018,
    AncillaryRoom2018,
    Circulation2018,
    StorageTechnicalArchive2018,
    DataCentre2018,
    IndustrialHeavyWork2018,
    IndustrialMediumWork2018,
    IndustrialLightWork2018,
    SpectatorArea2018,
    TheatreFoyer2018,
    TheatreStage2018,
    ExhibitionAndCongress2018,
    MuseumConservation2018,
    LibraryReading2018,
    LibraryOpenAccess2018,
    LibraryStorage2018,
    SportsHall2018,
    PrivateCarPark2018,
    PublicCarPark2018,
    Sauna2018,
    Fitness2018,
    Laboratory2018,
    DiagnosisTreatment2018,
    SpecialistCare2018,
    GeneralCareCirculation2018,
    HealthcarePractice2018,
    LogisticsHall2018,
}

/// 🧱 DIN V 18599-2 thermal mass class of a zone: the effective heat storage capacity C_wirk per net floor area is 50 (light), 90 (medium) or 130 (heavy) Wh/(m²·K); `Custom` takes the explicit value of the zone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum ThermalMassClass {
    Light,
    #[default]
    Medium,
    Heavy,
    Custom,
}

/// 🏠️ Residential vs non-residential GEG path (H′T Anlage 2 vs mean-U Anlage 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum BuildingCategory {
    Residential,
    NonResidential,
}

/// 🧱 Attachment type describing the building’s relationship to its neighbours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum Attachment {
    Detached,
    SemiDetached,
    EndTerrace,
    MidTerrace,
}

/// 🏗️ Whether the document assesses a new building or one that already stands; the limits for new buildings decide only for the former.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum ConstructionState {
    NewBuilding,
    ExistingBuilding,
}

/// 🧮 Calculation method — detailed monthly balance (-2) or tabular (-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum CalculationMethod {
    DetailedMonthly,
    Tabular,
}

/// 🎛️ Building automation / BACS class (DIN V 18599-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum AutomationClass {
    A,
    B,
    C,
    D,
}

/// 🧱 Opaque / transparent envelope element kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum ElementKind {
    Wall,
    Roof,
    Floor,
    Door,
    Window,
    CurtainWall,
    RoofGlazing,
    RoofDome,
    GlazedDoor,
    GroundSlabPerimeter,
    GroundSlabInterior,
    RoofWindow,
    RooflightStrip,
}

impl ElementKind {
    /// ☀️ Components with glazing area for direct solar transmission.
    pub fn transmits_solar_radiation(self) -> bool {
        matches!(self, Self::Window | Self::CurtainWall | Self::RoofGlazing | Self::RoofDome | Self::GlazedDoor | Self::RoofWindow | Self::RooflightStrip)
    }
}

/// 🌡️ Thermal adjacency for transmission weighting factor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum Adjacency {
    Outdoor,
    Ground,
    Unheated,
    Heated,
    UnheatedAttic,
}

/// ☀️ Documented geometry for one rectangular single-façade area.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct FacadeDaylightEvidence {
    pub room_depth_m: f64,
    pub room_width_m: f64,
    pub opening_width_m: f64,
    pub lintel_height_m: f64,
    pub work_plane_height_m: f64,
    pub allow_extended_depth: bool,
    pub reference: String,
}

/// 💡️ Documented rectangular artificial-light area geometry.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct LightingRoomIndexEvidence {
    pub room_length_m: f64,
    pub room_width_m: f64,
    pub luminaire_height_m: f64,
    pub work_plane_height_m: f64,
    pub reference: String,
}

/// 🗺️ Thermal zone with part-10 usage profile and setpoints.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "WireLimits::admit_limits", validate_controlled = "admit_limits_controlled")]
pub struct ThermalZone {
    pub id: String,
    pub label_en: String,
    pub label_de: String,
    pub usage_profile: UsageProfile,
    pub area_m2: f64,
    pub volume_m3: f64,
    pub theta_i_heat_c: f64,
    pub theta_i_cool_c: f64,
    pub occupants: u32,
    pub internal_gains_w_m2: f64,
    pub lighting_power_w_m2: f64,
    pub thermal_mass_class: ThermalMassClass,
    #[value(default)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub c_wirk_wh_m2k: f64,
    #[value(default)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub fan_schedule: Option<FanOperatingSchedule>,
    #[value(default)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub occupancy_profile: Option<OccupancyProfile>,
    #[value(default)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub facade_daylight: Option<FacadeDaylightEvidence>,
    #[value(default)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub lighting_room_index: Option<LightingRoomIndexEvidence>,
}

/// 🧱 Envelope element (area, U, orientation, g, Fc, adjacency).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "WireLimits::admit_limits", validate_controlled = "admit_limits_controlled")]
pub struct EnvelopeElement {
    pub id: String,
    pub label_en: String,
    pub label_de: String,
    pub kind: ElementKind,
    pub zone_id: String,
    pub area_m2: f64,
    pub u_value_w_m2k: f64,
    pub orientation_deg: f64,
    pub tilt_deg: f64,
    pub g_value: f64,
    pub fc: f64,
    pub transparent_area_ratio: Option<f64>,
    pub adjacency: Adjacency,
}

impl EnvelopeElement {
    /// 📐️ A recorded transparent fraction of the gross element area.
    pub fn verified_transparent_area_ratio(&self) -> Option<f64> {
        self.transparent_area_ratio.filter(|ratio| (0.0..=1.0).contains(ratio))
    }
}

/// 🔥 Heating system efficiencies and carrier (DIN V 18599-5).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct HeatingSystem {
    pub generation_efficiency: f64,
    pub distribution_efficiency: f64,
    pub storage_efficiency: f64,
    pub transfer_efficiency: f64,
    pub energy_carrier: String,
}

/// 🚿 Domestic hot water system (DIN V 18599-8).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct DhwSystem {
    pub dwelling_count: u32,
    pub specific_demand_kwh_person_a: f64,
    pub storage_loss_kwh_a: f64,
    pub distribution_loss_kwh_a: f64,
    pub energy_carrier: String,
}

/// 🌬️ Ventilation with heat recovery (DIN V 18599-6/-7).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct VentilationSystem {
    pub airflow_m3_h: f64,
    pub heat_recovery_eta: f64,
    pub fan_power_w: f64,
}

/// ❄️ Cooling plant parameters when installed (DIN V 18599-7).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct CoolingPlant {
    pub eer: f64,
    pub energy_carrier: String,
}

/// ❄️ Cooling / AC — discriminated via optional plant (absent = no cooling system).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct CoolingSystem {
    pub plant: Option<CoolingPlant>,
}

impl CoolingSystem {
    /// 🔎 Whether a cooling plant is installed.
    pub fn is_installed(&self) -> bool {
        self.plant.is_some()
    }

    /// ❄️ EER when installed (else 1.0 sentinel unused by evaluate).
    pub fn eer(&self) -> f64 {
        self.plant.as_ref().map(|p| p.eer).unwrap_or(1.0)
    }

    /// ⛽ Carrier when installed.
    pub fn energy_carrier(&self) -> &str {
        self.plant.as_ref().map(|p| p.energy_carrier.as_str()).unwrap_or("electricity")
    }
}

/// 💡 Building-level lighting control (DIN V 18599-4); installed power lives on zones.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct LightingSystem {
    pub control_factor: f64,
}

/// ⚡️ Project-selected operation of the photovoltaic plant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum PvOperatingMode { SiteUse, FullGridExport }

/// ☀️ Monthly PV generation inputs.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct PvMonthlyEvidence {
    pub mean_peak_power_kw: f64,
    pub performance_factor: f64,
    pub plane_irradiation_kwh_m2: [f64; 12],
    pub operating_mode: PvOperatingMode,
}

/// 🌬️ One net power class with an optional open upper bound.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct WindPowerClass {
    pub upper_mps: Option<f64>,
    pub net_power_kw: f64,
}

/// 🌪️ Documented wind climate and turbine power curve.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct WindProductionEvidence {
    pub near_building: bool,
    pub hub_height_m: f64,
    pub height_exponent: f64,
    pub rated_power_kw: f64,
    pub wind_speed_at_10m_mps: [f64; 12],
    pub wind_source: String,
    pub power_source: String,
    pub power_classes: Vec<WindPowerClass>,
}

/// ⚡️ Project evidence for annual heat-led cogeneration.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct HeatLedCogenerationEvidence {
    pub heat_led: bool,
    pub annual_delivered_heat_kwh: f64,
    pub network_efficiency: f64,
    pub cogeneration_heat_share: f64,
    pub electricity_to_heat_ratio: f64,
    pub cogeneration_total_efficiency: f64,
    pub peak_heat_efficiency: f64,
    pub reference: String,
}

/// ☀️ On-site renewables / PV (DIN V 18599-9).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct Renewables {
    pub pv_area_m2: f64,
    pub pv_efficiency: f64,
    pub solar_thermal_kwh_a: f64,
    #[value(default)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub pv_monthly: Option<PvMonthlyEvidence>,
    #[value(default)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub heat_led_cogeneration: Option<HeatLedCogenerationEvidence>,
    #[value(default)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub wind_production: Option<WindProductionEvidence>,
}

/// 📐️ Monthly climate data for balancing (DIN V 18599-10): parent-owned persisted state of the document and the literal
/// payload of `update-climate`; the composed `climateTable` child is derived from it (see `🔖️Composition`).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "WireLimits::admit_limits", validate_controlled = "admit_limits_controlled")]
pub struct MonthlyClimate {
    pub theta_e_c: [f64; 12],
    pub g_h_w_m2: [f64; 12],
}

/// ☀️ Horizontal monthly mean irradiance for Potsdam, DIN V 18599-10 Table E.6.
pub const POTSDAM_HORIZONTAL_IRRADIANCE_W_M2: [f64; 12] = [29.0, 44.0, 97.0, 189.0, 221.0, 241.0, 210.0, 180.0, 127.0, 77.0, 31.0, 17.0];

impl MonthlyClimate {
    /// 🌤️ Potsdam reference climate, DIN V 18599-10 Table E.6.
    pub fn potsdam_reference() -> Self {
        Self {
            theta_e_c: [1.0, 1.9, 4.7, 9.2, 14.1, 16.7, 19.0, 18.6, 14.3, 9.5, 4.1, 0.9],
            g_h_w_m2: POTSDAM_HORIZONTAL_IRRADIANCE_W_M2,
        }
    }

    /// 🌦️ German reference climate assessed for this family (Potsdam TRY monthly means).
    pub fn german_reference() -> Self {
        Self::potsdam_reference()
    }
}

/// 🪆️ The composed-children roster of DIN V 18599: the climate table is its only child kind, so the apps link one member store instead of the eighteen of `s.stdio.semio`.
semio_os_kernel::space_member_groups! {
    pub enum Din18599Members, Din18599MembersOpen {
        Table(semio_s_artifact_stdio_semio_table_member::SemioTableMember),
    }
}

pub type Din18599ClimateChild = store::os_store::artifact_child::ArtifactChild<semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot>;

/// 🪆️ Child slot of the derived climate table (the camelCase name of `Din18599Snapshot::climate_table`).
pub const DIN18599_CLIMATE_TABLE_SLOT: &str = "climateTable";

/// 🌉 `MonthlyClimate`'s two parallel twelve-month arrays -> `table` rows: one row per calendar month (month = row index
/// + 1), two columns (`thetaEC: Float`, `gHWM2: Float`).
pub fn din18599_climate_table_from_data(climate: &MonthlyClimate) -> semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot {
    use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableCellKind;
    use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableColumn;
    use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableRow;
    use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot;
    use semio_s_artifact_stdio_semio_table_model::schema::snapshot::STDIO_SEMIOTABLE_DOCUMENT_SCHEMA;
    use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;
    SemioTableSnapshot {
        schema: STDIO_SEMIOTABLE_DOCUMENT_SCHEMA.into(),
        columns: vec![SemioTableColumn { name: "thetaEC".into(), kind: SemioTableCellKind::Float }, SemioTableColumn { name: "gHWM2".into(), kind: SemioTableCellKind::Float }],
        rows: climate.theta_e_c.iter().zip(climate.g_h_w_m2.iter()).map(|(theta, g)| SemioTableRow { cells: vec![SemioValue::Float { lexeme: format!("{theta}") }, SemioValue::Float { lexeme: format!("{g}") }] }).collect(),
    }
}

/// 🔁️ Inverse of [`din18599_climate_table_from_data`] for a foreign reader of the derived child; a short or non-numeric row
/// reads `0.0` for the missing month.
pub fn din18599_climate_data_from_table(table: &semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot) -> MonthlyClimate {
    use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableRow;
    use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;
    fn cell_f64(row: Option<&SemioTableRow>, index: usize) -> f64 {
        match row.and_then(|row| row.cells.get(index)) {
            Some(SemioValue::Float { lexeme }) | Some(SemioValue::Int { lexeme }) => lexeme.parse().unwrap_or(0.0),
            _ => 0.0,
        }
    }
    let mut theta_e_c = [0.0; 12];
    let mut g_h_w_m2 = [0.0; 12];
    for month in 0..12 {
        let row = table.rows.get(month);
        theta_e_c[month] = cell_f64(row, 0);
        g_h_w_m2[month] = cell_f64(row, 1);
    }
    MonthlyClimate { theta_e_c, g_h_w_m2 }
}

/// 🏷️ The derived climate table handle: `content_id("din18599-climate", canonical JSON of the climate)`, targeting
/// `s.stdio.semio@v1/table`. Equal climates name the same child on every replica.
pub fn din18599_climate_table_child(climate: &MonthlyClimate) -> Din18599ClimateChild {
    let child_id = store::content_id("din18599-climate", semio_framework_pack_json::to_json_string(climate).as_bytes());
    let target = semio_framework_artifact_reference::ArtifactRef { artifact_id: child_id.clone(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "table".into() } };
    store::os_store::artifact_child::ArtifactChild::new(child_id, target)
}

/// 🌱️ Initial pack of the derived climate table the snapshot names (`ArtifactApp::genesis_child_pack`); `None` for any
/// other slot and for a handle that is not the derivation of the snapshot's own climate.
pub fn genesis_din18599_child_pack(snapshot: &Din18599Snapshot, slot: &str, child_id: &str) -> Option<Vec<u8>> {
    use pack::snapshot::ArtifactPack;
    (slot == DIN18599_CLIMATE_TABLE_SLOT && child_id == snapshot.climate_table.child_id && child_id == din18599_climate_table_child(&snapshot.climate).child_id).then(|| din18599_climate_table_from_data(&snapshot.climate).encode_pack())
}

/// 🧬️ Bounded projection of the snapshot's composed child fields for a loaded parent.
pub fn din18599_child_restore_projection(snapshot: &Din18599Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, semio_plugin::Fault> {
    semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| semio_plugin::Fault::from(format!("din18599 child projection failed: {error}")))
}

/// 🏗 Realistic DIN V 18599 example subjects (compliant + non-compliant).
pub mod subjects {
    use crate::*;

    fn base_house(compliant: bool) -> Din18599Snapshot {
        let wall_u = if compliant { 0.20 } else { 0.48 };
        let roof_u = if compliant { 0.14 } else { 0.40 };
        let floor_u = if compliant { 0.25 } else { 0.45 };
        let window_u = if compliant { 0.95 } else { 2.70 };
        let window_g = if compliant { 0.55 } else { 0.70 };
        let gen_eff = if compliant { 0.98 } else { 0.78 };
        let pv = if compliant { 18.0 } else { 0.0 };
        let delta_u = if compliant { 0.03 } else { 0.10 };
        Din18599Snapshot {
            building_category: BuildingCategory::Residential,
            attachment: Attachment::Detached,
            use_class: UseClass::ResidentialUpToTwoDwellings,
            method: CalculationMethod::DetailedMonthly,
            net_floor_area_m2: 140.0,
            heated_volume_m3: 364.0,
            geg_qp_factor: 0.55,
            delta_u_wb_w_m2k: delta_u,
            thermal_bridge_correction: None,
            air_treatment_evidence: None,
            stated_zeros: None,
            automation_class: if compliant { AutomationClass::B } else { AutomationClass::D },
            construction_state: ConstructionState::NewBuilding,
            zones: vec![ThermalZone {
                id: "zone-living".into(),
                label_en: "Living".into(),
                label_de: "Wohnen".into(),
                usage_profile: UsageProfile::WFH,
                area_m2: 140.0,
                volume_m3: 364.0,
                theta_i_heat_c: 20.0,
                theta_i_cool_c: 26.0,
                occupants: 4,
                internal_gains_w_m2: 3.5,
                lighting_power_w_m2: if compliant { 6.0 } else { 12.0 },
                thermal_mass_class: ThermalMassClass::Medium,
                c_wirk_wh_m2k: 90.0,
                fan_schedule: None,
                occupancy_profile: None,
                facade_daylight: None,
                lighting_room_index: None,
            }],
            elements: vec![
                EnvelopeElement { id: "wall-n".into(), label_en: "North wall".into(), label_de: "Nordwand".into(), kind: ElementKind::Wall, zone_id: "zone-living".into(), area_m2: 42.0, u_value_w_m2k: wall_u, orientation_deg: 0.0, tilt_deg: 90.0, g_value: 0.6, fc: 1.0, transparent_area_ratio: None, adjacency: Adjacency::Outdoor },
                EnvelopeElement { id: "wall-e".into(), label_en: "East wall".into(), label_de: "Ostwand".into(), kind: ElementKind::Wall, zone_id: "zone-living".into(), area_m2: 36.0, u_value_w_m2k: wall_u, orientation_deg: 90.0, tilt_deg: 90.0, g_value: 0.6, fc: 1.0, transparent_area_ratio: None, adjacency: Adjacency::Outdoor },
                EnvelopeElement { id: "wall-s".into(), label_en: "South wall".into(), label_de: "Südwand".into(), kind: ElementKind::Wall, zone_id: "zone-living".into(), area_m2: 42.0, u_value_w_m2k: wall_u, orientation_deg: 180.0, tilt_deg: 90.0, g_value: 0.6, fc: 1.0, transparent_area_ratio: None, adjacency: Adjacency::Outdoor },
                EnvelopeElement { id: "wall-w".into(), label_en: "West wall".into(), label_de: "Westwand".into(), kind: ElementKind::Wall, zone_id: "zone-living".into(), area_m2: 36.0, u_value_w_m2k: wall_u, orientation_deg: 270.0, tilt_deg: 90.0, g_value: 0.6, fc: 1.0, transparent_area_ratio: None, adjacency: Adjacency::Outdoor },
                EnvelopeElement { id: "roof".into(), label_en: "Roof".into(), label_de: "Dach".into(), kind: ElementKind::Roof, zone_id: "zone-living".into(), area_m2: 150.0, u_value_w_m2k: roof_u, orientation_deg: 180.0, tilt_deg: 35.0, g_value: 0.6, fc: 1.0, transparent_area_ratio: None, adjacency: Adjacency::Outdoor },
                EnvelopeElement { id: "floor".into(), label_en: "Ground floor".into(), label_de: "Bodenplatte".into(), kind: ElementKind::Floor, zone_id: "zone-living".into(), area_m2: 140.0, u_value_w_m2k: floor_u, orientation_deg: 0.0, tilt_deg: 0.0, g_value: 0.6, fc: 1.0, transparent_area_ratio: None, adjacency: Adjacency::Ground },
                EnvelopeElement { id: "win-s".into(), label_en: "South windows".into(), label_de: "Südfenster".into(), kind: ElementKind::Window, zone_id: "zone-living".into(), area_m2: 18.0, u_value_w_m2k: window_u, orientation_deg: 180.0, tilt_deg: 90.0, g_value: window_g, fc: if compliant { 0.7 } else { 1.0 }, transparent_area_ratio: None, adjacency: Adjacency::Outdoor },
                EnvelopeElement { id: "win-n".into(), label_en: "North windows".into(), label_de: "Nordfenster".into(), kind: ElementKind::Window, zone_id: "zone-living".into(), area_m2: 6.0, u_value_w_m2k: window_u, orientation_deg: 0.0, tilt_deg: 90.0, g_value: window_g, fc: 1.0, transparent_area_ratio: None, adjacency: Adjacency::Outdoor },
                EnvelopeElement { id: "door".into(), label_en: "Entrance door".into(), label_de: "Haustür".into(), kind: ElementKind::Door, zone_id: "zone-living".into(), area_m2: 2.1, u_value_w_m2k: if compliant { 1.3 } else { 3.0 }, orientation_deg: 0.0, tilt_deg: 90.0, g_value: 0.6, fc: 1.0, transparent_area_ratio: None, adjacency: Adjacency::Outdoor },
            ],
            heating: HeatingSystem {
                generation_efficiency: gen_eff,
                distribution_efficiency: if compliant { 0.96 } else { 0.90 },
                storage_efficiency: 0.98,
                transfer_efficiency: if compliant { 0.96 } else { 0.92 },
                energy_carrier: if compliant { "natural_gas".into() } else { "heating_oil".into() },
            },
            dhw: DhwSystem {
                dwelling_count: 1,
                specific_demand_kwh_person_a: 500.0,
                storage_loss_kwh_a: if compliant { 200.0 } else { 450.0 },
                distribution_loss_kwh_a: if compliant { 150.0 } else { 300.0 },
                energy_carrier: "natural_gas".into(),
            },
            ventilation: VentilationSystem {
                airflow_m3_h: 140.0,
                heat_recovery_eta: if compliant { 0.80 } else { 0.0 },
                fan_power_w: if compliant { 60.0 } else { 0.0 },
            },
            cooling: CoolingSystem { plant: None },
            lighting: LightingSystem {
                control_factor: if compliant { 0.8 } else { 1.0 },
            },
            renewables: Renewables { pv_area_m2: pv, pv_efficiency: 0.18, solar_thermal_kwh_a: if compliant { 1200.0 } else { 0.0 }, pv_monthly: None, heat_led_cogeneration: None, wind_production: None },
            climate: MonthlyClimate::potsdam_reference(),
            climate_table: din18599_climate_table_child(&MonthlyClimate::potsdam_reference()),
        }
    }

    /// ✅ GEG-compliant detached house near Potsdam (realistic passing subject).
    pub fn compliant_detached_house() -> Din18599Snapshot {
        let mut doc = base_house(true);
        doc.heating.energy_carrier = "biomass".into();
        doc.dhw.energy_carrier = "biomass".into();
        doc.renewables = Renewables { pv_area_m2: 0.0, pv_efficiency: 0.0, solar_thermal_kwh_a: 0.0, pv_monthly: None, heat_led_cogeneration: None, wind_production: None };
        doc
    }

    /// ❌ Same geometry with thin envelope, oil boiler, no HRV/PV (multiple GEG failures).
    pub fn noncompliant_detached_house() -> Din18599Snapshot {
        base_house(false)
    }

    /// 🏢 Two-zone compliant house (living + office) for zone-assignment tests.
    pub fn compliant_two_zone_house() -> Din18599Snapshot {
        let mut doc = compliant_detached_house();
        doc.zones = vec![
            ThermalZone {
                id: "zone-living".into(),
                label_en: "Living".into(),
                label_de: "Wohnen".into(),
                usage_profile: UsageProfile::WFH,
                area_m2: 90.0,
                volume_m3: 234.0,
                theta_i_heat_c: 20.0,
                theta_i_cool_c: 26.0,
                occupants: 3,
                internal_gains_w_m2: 3.5,
                lighting_power_w_m2: 6.0,
                thermal_mass_class: ThermalMassClass::Medium,
                c_wirk_wh_m2k: 90.0,
                fan_schedule: None,
                occupancy_profile: None,
                facade_daylight: None,
                lighting_room_index: None,
            },
            ThermalZone {
                id: "zone-office".into(),
                label_en: "Home office".into(),
                label_de: "Arbeitszimmer".into(),
                usage_profile: UsageProfile::Office,
                area_m2: 50.0,
                volume_m3: 130.0,
                theta_i_heat_c: 21.0,
                theta_i_cool_c: 26.0,
                occupants: 1,
                internal_gains_w_m2: 5.0,
                lighting_power_w_m2: 10.0,
                thermal_mass_class: ThermalMassClass::Medium,
                c_wirk_wh_m2k: 90.0,
                fan_schedule: None,
                occupancy_profile: None,
                facade_daylight: None,
                lighting_room_index: None,
            },
        ];
        for el in &mut doc.elements {
            if el.id == "win-n" || el.id == "wall-n" {
                el.zone_id = "zone-office".into();
            }
        }
        doc
    }

    /// ❄️ Non-residential office with cooling plant (scopes cooling leaves for perturbation).
    pub fn cooled_office_building() -> Din18599Snapshot {
        let mut doc = base_house(true);
        doc.building_category = BuildingCategory::NonResidential;
        doc.use_class = UseClass::Office;
        doc.dhw.dwelling_count = 0;
        doc.zones[0].usage_profile = UsageProfile::Office;
        doc.zones[0].lighting_power_w_m2 = 10.0;
        doc.zones[0].internal_gains_w_m2 = 6.0;
        doc.dhw.specific_demand_kwh_person_a = 100.0;
        doc.dhw.storage_loss_kwh_a = 40.0;
        doc.dhw.distribution_loss_kwh_a = 30.0;
        doc.cooling = CoolingSystem {
            plant: Some(CoolingPlant {
                eer: 3.2,
                energy_carrier: "electricity".into(),
            }),
        };
        doc.renewables.pv_area_m2 = 80.0;
        doc.zones[0].theta_i_cool_c = 26.0;
        doc
    }
}

/// 📥️ The file formats the din18599 inputs are imported from, each through a leaf of the norm exchange contract.
pub const DIN18599_IMPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.json", "stdio.tsv", "stdio.xlsx"];

/// 📤️ The file formats the din18599 inputs and verification report are exported to.
pub const DIN18599_EXPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.docx", "stdio.json", "stdio.pdf", "stdio.tsv", "stdio.xlsx"];

/// 🗿️ The computed-compliance artifact this standard publishes on its app's `report:out` port —
/// lifted out of the pre-migration manifest's inline `.artifact_kind(ArtifactKindSpec { .. })` so the
/// artifact node, not the app, owns its own kind declaration.
pub fn artifact_kind() -> semio_plugin::ArtifactKindSpec {
    semio_plugin::ArtifactKindSpec {
        export_stdio_kinds: DIN18599_EXPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),
        import_stdio_kinds: DIN18599_IMPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),
        ..app_surface::artifact_kind_spec("din18599", "DIN V 18599", DIN18599_DOCUMENT_SCHEMA)
    }
}

/// 🪪️ This subset's canonical `(artifact_kind, standard, subset)` coordinate (ticket
/// 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §1) — lives at the ARTIFACT level, not
/// under the sibling `editor` module, so a viewer file can read it without ever importing through it.
pub const DIN18599_DIALECT: semio_plugin::app::Dialect = semio_plugin::app::Dialect { artifact_kind: "s.norm-energy.din18599", standard: semio_plugin::app::StandardId("1"), subset: semio_plugin::app::SubsetId::ANY };

pub const DIN18599_DOCUMENT_SCHEMA: &str = "semio.norm.din18599/v1";

#[path = "../../🚪️io/🪶️sqlite/🦀️.rs"]
pub mod sqlite;

#[path = "../../🚪️io/🪞️records/🦀️.rs"]
mod records;
