//! 🧬️ Din16798 snapshot — building with zones and ventilation systems.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_plugin_norm_compliance::AnnexChoice;

use framework_schema::ArtifactSchema;

//#region 🔖️Snapshot

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[dsl(id = "norm.din16798", layout = "lines")]
#[artifact_schema(id = "s.norm-energy.din16798")]
pub struct Din16798Snapshot {
    #[state(artifact)]
    pub annex: AnnexChoice,
    #[state(artifact)]
    pub theta_rm_c: f64,
    #[state(artifact)]
    pub outdoor_co2_ppm: f64,
    #[dsl(table)]
    #[state(artifact)]
    pub zones: Vec<ZoneDocument>,
    #[dsl(table)]
    #[state(artifact)]
    pub vent_systems: Vec<VentSystemDocument>,
    #[state(artifact)]
    pub envelope_n50_h_inv: f64,
    #[dsl(unit = "m3")]
    #[state(artifact)]
    pub envelope_volume_m3: f64,
    #[dsl(unit = "m2")]
    #[state(artifact)]
    pub cellar_area_m2: f64,
    #[state(artifact)]
    pub cellar_ventilation_m3_h: f64,
    #[dsl(unit = "K")]
    #[state(artifact)]
    pub night_setback_k: f64,
    #[state(artifact)]
    pub envelope_pressure_test: Option<EnvelopePressureTestEvidence>,
    #[state(artifact)]
    pub site_wind: Option<SiteWindEvidence>,
    #[state(artifact)]
    pub steady_pressure: Option<SteadyPressureEvidence>,
}

impl Default for Din16798Snapshot {
    fn default() -> Self {
        Self::compliant_office()
    }
}

impl Din16798Snapshot {
    /// 🏢 Realistic compliant Cat II open office with central mechanical ventilation.
    pub fn compliant_office() -> Self {
        Self {
            annex: AnnexChoice::De,
            theta_rm_c: 15.0,
            outdoor_co2_ppm: 400.0,
            zones: vec![ZoneDocument::default()],
            vent_systems: vec![VentSystemDocument::default()],
            envelope_n50_h_inv: 1.5,
            envelope_volume_m3: 600.0,
            cellar_area_m2: 0.0,
            cellar_ventilation_m3_h: 0.0,
            night_setback_k: 4.0,
            envelope_pressure_test: None,
            site_wind: None,
            steady_pressure: None,
        }
    }

    /// 🏠 Residential Cat II with EN 16798-1 §6.3 method 3 predefined rates.
    pub fn residential_method3() -> Self {
        let mut z = ZoneDocument::default();
        z.id = "zone-flat".into();
        z.name = "Living room".into();
        z.usage_type = "residential_living".into();
        z.floor_area_m2 = 80.0;
        z.occupants = 3;
        z.vent_method = "method_3_predefined_rates".into();
        z.outdoor_air_supplied_m3_h = 363.6;
        z.unoccupied_ventilation = Some(UnoccupiedVentilation {
            operation: UnoccupiedVentilationOperation::ResidentialReduced,
            assessed_area_m2: 80.0,
            zone_volume_m3: 0.0,
            minutes_before_occupancy: 0.0,
            residential_design_rate_l_per_s_m2: 0.12,
            outdoor_air_m3_h: 40.0,
        });
        z.co2_ppm = 850.0;
        z.noise_db = 24.0;
        let mut v = VentSystemDocument::default();
        v.id = "vent-res".into();
        v.name = "Residential unit".into();
        v.system_type = "decentral_mech".into();
        v.design_airflow_m3_h = 400.0;
        v.sfp_w_m3_s = 900.0;
        v.fan_q_v_m3_s = 400.0 / 3600.0;
        z.vent_system_id = v.id.clone();
        Self {
            annex: AnnexChoice::En,
            theta_rm_c: 12.0,
            outdoor_co2_ppm: 400.0,
            zones: vec![z],
            vent_systems: vec![v],
            envelope_n50_h_inv: 1.2,
            envelope_volume_m3: 200.0,
            cellar_area_m2: 0.0,
            cellar_ventilation_m3_h: 0.0,
            night_setback_k: 3.0,
            envelope_pressure_test: None,
            site_wind: None,
            steady_pressure: None,
        }
    }

    /// ⚠️ Non-compliant multi-failure office across Parts 1 and 3.
    pub fn noncompliant_office() -> Self {
        let mut z = ZoneDocument::default();
        z.id = "zone-office-fail".into();
        z.name = "Overcrowded office".into();
        z.t_op_summer_c = 28.5;
        z.outdoor_air_supplied_m3_h = 400.0;
        z.co2_ppm = 1400.0;
        z.noise_db = 42.0;
        z.illuminance_lx = 200.0;
        z.rh_percent = 75.0;
        let mut v = VentSystemDocument::default();
        v.id = "vent-weak".into();
        v.sfp_w_m3_s = 2200.0;
        v.sfp_required_class = 3;
        v.heat_recovery_eta = 0.55;
        v.oda_class = "ODA3".into();
        v.filter_sup_class = "ePM10_50".into();
        v.years_since_inspection = 6;
        v.duct_leakage_m3_s_m2 = 0.00030;
        v.design_airflow_m3_h = 400.0;
        z.vent_system_id = v.id.clone();
        Self {
            annex: AnnexChoice::De,
            theta_rm_c: 18.0,
            outdoor_co2_ppm: 400.0,
            zones: vec![z],
            vent_systems: vec![v],
            envelope_n50_h_inv: 4.5,
            envelope_volume_m3: 600.0,
            cellar_area_m2: 40.0,
            cellar_ventilation_m3_h: 5.0,
            night_setback_k: 1.0,
            envelope_pressure_test: None,
            site_wind: None,
            steady_pressure: None,
        }
    }
}
//#endregion 🔖️Snapshot

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `snapshot` schema facet.
pub const SNAPSHOT_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") };
//#endregion 🍃️FacetLeaves

use semio_s_plugin_norm_app_surface_live_core as app_surface;

/// 🌪️ Documented meteorological and site exposure factors.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "Self::validate", validate_controlled = "Self::validate_controlled")]
pub struct SiteWindEvidence {
    pub reference_wind_speed_mps: f64,
    pub site_roughness_factor: f64,
    pub site_topography_factor: f64,
    pub meteorological_roughness_factor: f64,
    pub meteorological_topography_factor: f64,
    pub weather_reference: String,
    pub exposure_reference: String,
}

/// 🚪️ Kind of documented path in a steady airflow condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum SteadyPressurePathKind { EnvelopeLeakage, Vent, Window }

/// 🌀️ A documented airflow path at a common reference plane.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "Self::validate", validate_controlled = "Self::validate_controlled")]
pub struct SteadyPressurePath { pub id: String, pub kind: SteadyPressurePathKind, pub height_m: f64, pub wind_pressure_coefficient: f64, pub flow_coefficient_m3_h_pa_n: f64, pub pressure_exponent: f64, pub reference: String }

/// 🌡️ A documented single-zone steady airflow condition.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "Self::validate", validate_controlled = "Self::validate_controlled")]
pub struct SteadyPressureEvidence { pub zone_id: String, pub reference_temperature_k: f64, pub reference_density_kg_m3: f64, pub outside_temperature_k: f64, pub inside_temperature_k: f64, pub supply_kg_h: f64, pub extract_kg_h: f64, pub paths: Vec<SteadyPressurePath>, pub condition_reference: String, pub site_wind_weather_reference: String }

/// 🏠️ A documented pressure test for the building envelope.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "Self::validate", validate_controlled = "Self::validate_controlled")]
pub struct EnvelopePressureTestEvidence {
    pub permeability_m3_h_m2: f64,
    pub reference_area_m2: f64,
    pub reference_pressure_pa: f64,
    pub pressure_exponent: f64,
    pub test_reference: String,
}

/// 🌙️ The documented Annex B operating regime during an unoccupied period.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum UnoccupiedVentilationOperation {
    NonResidentialPurge,
    NonResidentialReduced,
    ResidentialReduced,
    ResidentialShutdown,
}

/// 📋️ Evidence for one zone purge, one reduced-flow room or one dwelling.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct UnoccupiedVentilation {
    pub operation: UnoccupiedVentilationOperation,
    pub assessed_area_m2: f64,
    pub zone_volume_m3: f64,
    pub minutes_before_occupancy: f64,
    pub residential_design_rate_l_per_s_m2: f64,
    pub outdoor_air_m3_h: f64,
}

/// 🗓️ A complete test-reference-year simulation for one occupied-zone reference point.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "Self::validate", validate_controlled = "Self::validate_controlled")]
pub struct HourlyComfortEvidence {
    pub simulation_validation: String,
    pub test_reference_year: String,
    pub reference_point: String,
    pub temperature_stratified: bool,
    pub reference_height_m: f64,
    pub reference_height_justification: String,
    pub adjustable_clothing: bool,
    pub samples: Vec<HourlyComfortSample>,
}

/// ⌚️ The outdoor mean, operative temperature and occupied fraction of one hour.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "Self::validate", validate_controlled = "Self::validate_controlled")]
pub struct HourlyComfortSample {
    pub outdoor_mean_c: f64,
    pub operative_c: f64,
    pub occupied_fraction: f64,
}

/// 🌡️ Measurements and occupied-zone basis for local thermal comfort assessment.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "Self::validate", validate_controlled = "Self::validate_controlled")]
pub struct LocalThermalComfortEvidence {
    pub occupied_zone_basis: String,
    pub head_air_temperature_c: Option<f64>,
    pub ankle_air_temperature_c: Option<f64>,
    pub floor_surface_temperature_c: Option<f64>,
    pub warm_ceiling_asymmetry_k: Option<f64>,
    pub cool_wall_asymmetry_k: Option<f64>,
    pub cool_ceiling_asymmetry_k: Option<f64>,
    pub warm_wall_asymmetry_k: Option<f64>,
}

//#region 🛂️Limits
/// 🛂️ Refuses a value outside the bounds the snapshot schema states; NaN is outside every bound.
fn within(field: &str, admitted: bool) -> Result<(), semio_framework_value::ValueError> {
    if admitted { return Ok(()); }
    Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("{field} is outside its schema")))
}

/// 🔤️ The schema pattern `\S`, read with the ECMA 262 white space set.
fn has_text(text: &str) -> bool {
    text.chars().any(|c| c != '\u{feff}' && (c == '\u{85}' || !c.is_whitespace()))
}

macro_rules! controlled_limits {
    ($($record:ident),* $(,)?) => {$(
        impl $record {
            /// 🎚️ [`Self::validate`] under a caller-owned decoding budget.
            pub fn validate_controlled(&self, control: &mut semio_framework_value::NativeDecodeControl<'_>) -> Result<(), semio_framework_value::ValueError> {
                control.checkpoint()?;
                self.validate()
            }
        }
    )*};
}
controlled_limits!(SiteWindEvidence, SteadyPressurePath, SteadyPressureEvidence, EnvelopePressureTestEvidence, HourlyComfortEvidence, HourlyComfortSample, LocalThermalComfortEvidence);

impl SiteWindEvidence {
    /// 🛂️ Admits only what `🔣️.json` admits.
    pub fn validate(&self) -> Result<(), semio_framework_value::ValueError> {
        within("referenceWindSpeedMps", self.reference_wind_speed_mps >= 0.0)?;
        within("siteRoughnessFactor", self.site_roughness_factor > 0.0)?;
        within("siteTopographyFactor", self.site_topography_factor > 0.0)?;
        within("meteorologicalRoughnessFactor", self.meteorological_roughness_factor > 0.0)?;
        within("meteorologicalTopographyFactor", self.meteorological_topography_factor > 0.0)?;
        within("weatherReference", has_text(&self.weather_reference))?;
        within("exposureReference", has_text(&self.exposure_reference))
    }
}

impl SteadyPressurePath {
    /// 🛂️ Admits only what `🔣️.json` admits.
    pub fn validate(&self) -> Result<(), semio_framework_value::ValueError> {
        within("id", has_text(&self.id))?;
        within("heightM", self.height_m >= 0.0)?;
        within("flowCoefficientM3HPaN", self.flow_coefficient_m3_h_pa_n >= 0.0)?;
        within("pressureExponent", self.pressure_exponent > 0.0 && self.pressure_exponent <= 1.0)?;
        within("reference", has_text(&self.reference))
    }
}

impl SteadyPressureEvidence {
    /// 🛂️ Admits only what `🔣️.json` admits; each path is judged by its own record.
    pub fn validate(&self) -> Result<(), semio_framework_value::ValueError> {
        within("zoneId", has_text(&self.zone_id))?;
        within("referenceTemperatureK", self.reference_temperature_k > 0.0)?;
        within("referenceDensityKgM3", self.reference_density_kg_m3 > 0.0)?;
        within("outsideTemperatureK", self.outside_temperature_k > 0.0)?;
        within("insideTemperatureK", self.inside_temperature_k > 0.0)?;
        within("supplyKgH", self.supply_kg_h >= 0.0)?;
        within("extractKgH", self.extract_kg_h >= 0.0)?;
        within("paths", self.paths.iter().any(|path| path.flow_coefficient_m3_h_pa_n > 0.0))?;
        within("conditionReference", has_text(&self.condition_reference))?;
        within("siteWindWeatherReference", has_text(&self.site_wind_weather_reference))
    }
}

impl EnvelopePressureTestEvidence {
    /// 🛂️ Admits only what `🔣️.json` admits.
    pub fn validate(&self) -> Result<(), semio_framework_value::ValueError> {
        within("permeabilityM3HM2", self.permeability_m3_h_m2 >= 0.0)?;
        within("referenceAreaM2", self.reference_area_m2 > 0.0)?;
        within("referencePressurePa", self.reference_pressure_pa > 0.0)?;
        within("pressureExponent", self.pressure_exponent > 0.0 && self.pressure_exponent <= 1.0)?;
        within("testReference", has_text(&self.test_reference))
    }
}

impl HourlyComfortEvidence {
    /// 🛂️ Admits only what `🔣️.json` admits; each sample is judged by its own record.
    pub fn validate(&self) -> Result<(), semio_framework_value::ValueError> {
        within("referenceHeightM", self.reference_height_m > 0.0)?;
        within("samples", self.samples.len() == 8760)
    }
}

impl HourlyComfortSample {
    /// 🛂️ Admits only what `🔣️.json` admits.
    pub fn validate(&self) -> Result<(), semio_framework_value::ValueError> {
        within("occupiedFraction", (0.0..=1.0).contains(&self.occupied_fraction))
    }
}

impl LocalThermalComfortEvidence {
    /// 🛂️ Admits only what `🔣️.json` admits.
    pub fn validate(&self) -> Result<(), semio_framework_value::ValueError> {
        for (field, value) in [("warmCeilingAsymmetryK", self.warm_ceiling_asymmetry_k), ("coolWallAsymmetryK", self.cool_wall_asymmetry_k), ("coolCeilingAsymmetryK", self.cool_ceiling_asymmetry_k), ("warmWallAsymmetryK", self.warm_wall_asymmetry_k)] {
            within(field, value.is_none_or(|value| value >= 0.0))?;
        }
        Ok(())
    }
}
//#endregion 🛂️Limits

/// ❄️ Whether a room has mechanical cooling, which decides between the adaptive and the fixed comfort limits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum MechanicalCooling {
    #[default]
    Unknown,
    Present,
    Absent,
}

impl MechanicalCooling {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["unknown", "present", "absent"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Present => "present",
            Self::Absent => "absent",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "unknown" => Some(Self::Unknown),
            "present" => Some(Self::Present),
            "absent" => Some(Self::Absent),
            _ => None,
        }
    }
}

/// 🚪 Assessed room/zone for DIN EN 16798-1 indoor environment.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ZoneDocument {
    pub id: String,
    pub name: String,
    pub usage_type: String,
    #[dsl(unit = "m2")]
    pub floor_area_m2: f64,
    pub occupants: u32,
    pub comfort_category: String,
    pub pollution_class: String,
    pub comfort_model: String,
    pub t_op_winter_c: f64,
    pub t_op_summer_c: f64,
    #[dsl(unit = "m/s")]
    pub air_speed_m_s: f64,
    pub clothing_clo: f64,
    pub metabolic_rate_met: f64,
    #[dsl(unit = "pct")]
    pub rh_percent: f64,
    pub outdoor_air_supplied_m3_h: f64,
    pub co2_ppm: f64,
    pub illuminance_lx: f64,
    pub noise_db: f64,
    pub turbulence_intensity_percent: f64,
    pub vent_method: String,
    pub vent_system_id: String,
    #[cfg_attr(any(test, feature = "test-support"), serde(skip_serializing_if = "Option::is_none"))]
    pub unoccupied_ventilation: Option<UnoccupiedVentilation>,
    #[cfg_attr(any(test, feature = "test-support"), serde(skip_serializing_if = "Option::is_none"))]
    pub hourly_comfort: Option<HourlyComfortEvidence>,
    pub local_thermal_comfort: Option<LocalThermalComfortEvidence>,
    /// 🌬️ Documented DIN EN 16798-3 ventilation effectiveness ε_V of the zone (finite, positive).
    pub ventilation_effectiveness: Option<f64>,
    /// 📎 Project evidence the effectiveness stems from.
    pub ventilation_effectiveness_reference: Option<String>,
    /// 🌡️ Air temperature at the occupants' place for the ISO 7730 draught rate; `None` leaves the draught verdict open.
    pub local_air_temperature_c: Option<f64>,
    /// ❄️ Mechanical cooling of the room; `Unknown` leaves the verdicts of the adaptive model open.
    pub mechanical_cooling: MechanicalCooling,
}

impl Default for ZoneDocument {
    fn default() -> Self {
        Self {
            id: "zone-office".into(),
            name: "Open office".into(),
            usage_type: "office".into(),
            floor_area_m2: 200.0,
            occupants: 20,
            comfort_category: "II".into(),
            pollution_class: "low".into(),
            comfort_model: "fixed_hvac".into(),
            t_op_winter_c: 22.0,
            t_op_summer_c: 24.5,
            air_speed_m_s: 0.1,
            clothing_clo: 0.5,
            metabolic_rate_met: 1.2,
            rh_percent: 45.0,
            outdoor_air_supplied_m3_h: 1008.0,
            co2_ppm: 900.0,
            illuminance_lx: 500.0,
            noise_db: 34.0,
            turbulence_intensity_percent: 40.0,
            vent_method: "method_1_perceived_air_quality".into(),
            vent_system_id: "vent-central".into(),
            unoccupied_ventilation: None,
            hourly_comfort: None,
            local_thermal_comfort: None,
            ventilation_effectiveness: None,
            ventilation_effectiveness_reference: None,
            local_air_temperature_c: None,
            mechanical_cooling: MechanicalCooling::Unknown,
        }
    }
}

/// 🌬️ Mechanical ventilation system serving zones (DIN EN 16798-3).
/// 🗂️ State of the original construction documents (EN 16798-17 §5.3.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum OriginalDocumentsState {
    #[default]
    Unknown,
    NoneAvailable,
    AvailableUnassessed,
    Reviewed,
}

impl OriginalDocumentsState {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["unknown", "noneAvailable", "availableUnassessed", "reviewed"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::NoneAvailable => "noneAvailable",
            Self::AvailableUnassessed => "availableUnassessed",
            Self::Reviewed => "reviewed",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "unknown" => Some(Self::Unknown),
            "noneAvailable" => Some(Self::NoneAvailable),
            "availableUnassessed" => Some(Self::AvailableUnassessed),
            "reviewed" => Some(Self::Reviewed),
            _ => None,
        }
    }
}

/// 🔁️ State of the records on alterations made since construction (EN 16798-17 §5.3.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum SubsequentAlterationsState {
    #[default]
    Unknown,
    NoneKnown,
    NoneAvailable,
    AvailableUnassessed,
    Reviewed,
}

impl SubsequentAlterationsState {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["unknown", "noneKnown", "noneAvailable", "availableUnassessed", "reviewed"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::NoneKnown => "noneKnown",
            Self::NoneAvailable => "noneAvailable",
            Self::AvailableUnassessed => "availableUnassessed",
            Self::Reviewed => "reviewed",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "unknown" => Some(Self::Unknown),
            "noneKnown" => Some(Self::NoneKnown),
            "noneAvailable" => Some(Self::NoneAvailable),
            "availableUnassessed" => Some(Self::AvailableUnassessed),
            "reviewed" => Some(Self::Reviewed),
            _ => None,
        }
    }
}

/// 👁️ Whether an inspected item was found, missing or out of reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum ObservationState {
    Unknown,
    Absent,
    Present,
    Inaccessible,
}

impl ObservationState {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["unknown", "absent", "present", "inaccessible"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Absent => "absent",
            Self::Present => "present",
            Self::Inaccessible => "inaccessible",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "unknown" => Some(Self::Unknown),
            "absent" => Some(Self::Absent),
            "present" => Some(Self::Present),
            "inaccessible" => Some(Self::Inaccessible),
            _ => None,
        }
    }
}

/// 🧭️ Inspection method of EN 16798-17 chosen by the inspector.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum InspectionMethod {
    Method1,
    Method2,
}

impl InspectionMethod {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["method1", "method2"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Method1 => "method1",
            Self::Method2 => "method2",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "method1" => Some(Self::Method1),
            "method2" => Some(Self::Method2),
            _ => None,
        }
    }
}

/// ☢️ Observed operation of the soil gas mitigation equipment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum GasMitigationOperation {
    Unknown,
    Running,
    Stopped,
}

impl GasMitigationOperation {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["unknown", "running", "stopped"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Running => "running",
            Self::Stopped => "stopped",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "unknown" => Some(Self::Unknown),
            "running" => Some(Self::Running),
            "stopped" => Some(Self::Stopped),
            _ => None,
        }
    }
}

/// 🤝️ Recorded agreement to stop a Method 2 inspection at level 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum Level1Agreement {
    Agreed,
    NotAgreed,
    Unknown,
}

impl Level1Agreement {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["agreed", "notAgreed", "unknown"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Agreed => "agreed",
            Self::NotAgreed => "notAgreed",
            Self::Unknown => "unknown",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "agreed" => Some(Self::Agreed),
            "notAgreed" => Some(Self::NotAgreed),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

/// 🚶️ Whether the Method 2 on-site visit took place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum OnSiteVisitState {
    Completed,
    NotCompleted,
    Unknown,
}

impl OnSiteVisitState {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["completed", "notCompleted", "unknown"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::NotCompleted => "notCompleted",
            Self::Unknown => "unknown",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "completed" => Some(Self::Completed),
            "notCompleted" => Some(Self::NotCompleted),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

/// 📟️ Availability of regular meter records.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum MeterRecordsState {
    Unknown,
    Unavailable,
    Regular,
}

impl MeterRecordsState {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["unknown", "unavailable", "regular"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Unavailable => "unavailable",
            Self::Regular => "regular",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "unknown" => Some(Self::Unknown),
            "unavailable" => Some(Self::Unavailable),
            "regular" => Some(Self::Regular),
            _ => None,
        }
    }
}

/// 📊️ Inspector's comparison of metered and expected use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum MeterUseConsistency {
    Unknown,
    NotAssessed,
    Consistent,
    Inconsistent,
}

impl MeterUseConsistency {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["unknown", "notAssessed", "consistent", "inconsistent"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::NotAssessed => "notAssessed",
            Self::Consistent => "consistent",
            Self::Inconsistent => "inconsistent",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "unknown" => Some(Self::Unknown),
            "notAssessed" => Some(Self::NotAssessed),
            "consistent" => Some(Self::Consistent),
            "inconsistent" => Some(Self::Inconsistent),
            _ => None,
        }
    }
}

/// ❄️ Whether relevant refrigeration parameters were identified.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum RefrigerationAssessment {
    Unknown,
    NoneIdentified,
    Identified,
}

impl RefrigerationAssessment {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["unknown", "noneIdentified", "identified"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::NoneIdentified => "noneIdentified",
            Self::Identified => "identified",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "unknown" => Some(Self::Unknown),
            "noneIdentified" => Some(Self::NoneIdentified),
            "identified" => Some(Self::Identified),
            _ => None,
        }
    }
}

/// 📐️ Whether a cooling sizing review applies to the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum CoolingSizingApplicability {
    Unknown,
    Applicable,
    NotApplicable,
    Inaccessible,
}

impl CoolingSizingApplicability {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["unknown", "applicable", "notApplicable", "inaccessible"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Applicable => "applicable",
            Self::NotApplicable => "notApplicable",
            Self::Inaccessible => "inaccessible",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "unknown" => Some(Self::Unknown),
            "applicable" => Some(Self::Applicable),
            "notApplicable" => Some(Self::NotApplicable),
            "inaccessible" => Some(Self::Inaccessible),
            _ => None,
        }
    }
}

/// 🗂️ Documentary evidence and visual inspection references for EN 16798-17.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct VentilationInspectionEvidence {
    pub original_documents: OriginalDocumentsState,
    pub subsequent_alterations: SubsequentAlterationsState,
    pub original_documents_basis: String,
    pub subsequent_alterations_basis: String,
    pub design_documentation: String,
    pub system_characteristics: String,
    pub operations_and_maintenance: String,
    pub visual_survey: String,
    pub inspection_report: String,
    pub recommendations: String,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub supply_airflow_m3_h: Option<f64>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub supply_airflow_reference: String,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub extract_airflow_m3_h: Option<f64>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub extract_airflow_reference: String,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub building_use_periods: String,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub control_operating_periods: String,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub operating_period_comparison: String,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub fan_power_kw: Option<f64>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub fan_power_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub filter_findings: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub fan_performance_test_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub on_site_inspected_scope: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub on_site_measurement_count: Option<u32>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub on_site_sampling_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ahu_pressure_before_pa: Option<f64>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ahu_pressure_after_pa: Option<f64>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub filter_pressure_before_pa: Option<f64>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub filter_pressure_after_pa: Option<f64>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub method1_pressure_test_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub heat_exchanger_state: Option<ObservationState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub heat_exchanger_scope: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub heat_exchanger_condition: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub heat_exchanger_cleanliness: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub heat_exchanger_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub filter_service_frequency: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub filter_time_since_service: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub filter_record_comparison: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub filter_service_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub air_terminal_scope: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub air_terminal_cleanliness: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub air_terminal_function: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub air_terminal_adequacy: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub air_delivery_occupant_concerns: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub air_terminal_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub inspection_method: Option<InspectionMethod>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub filter_gauge_status: Option<ObservationState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub filter_gauge_findings: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub filter_warning_status: Option<ObservationState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub filter_warning_findings: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub filter_monitoring_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub gas_mitigation_state: Option<ObservationState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub gas_mitigation_operation: Option<GasMitigationOperation>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub gas_mitigation_scope: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub gas_mitigation_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub documentation_deficiencies: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub documentation_site_priorities: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub documentation_as_built_comparison: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub documentation_review_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ductwork_state: Option<ObservationState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ductwork_scope: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ductwork_condition: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ductwork_integrity: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ductwork_cleanliness: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ductwork_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub noise_observation_state: Option<ObservationState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub noise_observation_scope: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub noise_probable_cause: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub noise_observation_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub access_limitations_state: Option<ObservationState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub access_limitations_scope: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub access_limitations_reason: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub access_limitations_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub maintenance_scope_state: Option<ObservationState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub maintenance_scope_aspects: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub maintenance_scope_evidence: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub maintenance_scope_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub terminal_measurement_state: Option<ObservationState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub terminal_measurement_scope: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub terminal_selection_guidance: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub terminal_selection_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub method2_level1_agreement: Option<Level1Agreement>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub method2_on_site_visit: Option<OnSiteVisitState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub method2_system_parameters: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub method2_efficiency_values: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub method2_level1_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ahu_observation_state: Option<ObservationState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ahu_observation_scope: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ahu_observation_condition: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ahu_casing_tightness: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ahu_cleanliness: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub ahu_observation_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_specific_load_wm2: Option<f64>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_specific_capacity_wm2: Option<f64>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_specific_area_basis: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_load_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_capacity_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub meter_presence: Option<ObservationState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub meter_records: Option<MeterRecordsState>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub meter_use_consistency: Option<MeterUseConsistency>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub meter_evidence_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub meter_recording_recommendation: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub meter_reduction_recommendation: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub refrigeration_parameter_assessment: Option<RefrigerationAssessment>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub refrigeration_parameters: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub refrigeration_parameter_reference: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_sizing_applicability: Option<CoolingSizingApplicability>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_sizing_scope: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_sizing_method: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_sizing_factors: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_sizing_conclusion: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_sizing_uncertainty: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_sizing_inspector: Option<String>,
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    #[value(default)]
    pub cooling_sizing_reference: Option<String>,
}

/// 📅️ Documented inputs for annual and monthly installed fan electricity under the Slovenian simplified method.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct MonthlyFanEvidence {
    pub scope: String,
    pub reference: String,
    pub year: u32,
    pub m01_hours: Option<f64>,
    pub m02_hours: Option<f64>,
    pub m03_hours: Option<f64>,
    pub m04_hours: Option<f64>,
    pub m05_hours: Option<f64>,
    pub m06_hours: Option<f64>,
    pub m07_hours: Option<f64>,
    pub m08_hours: Option<f64>,
    pub m09_hours: Option<f64>,
    pub m10_hours: Option<f64>,
    pub m11_hours: Option<f64>,
    pub m12_hours: Option<f64>,
    pub supply_power_kw: Option<f64>,
    pub extract_power_kw: Option<f64>,
    pub control_factor: Option<f64>,
}

impl MonthlyFanEvidence {
    pub fn monthly_hours(&self) -> [Option<f64>; 12] {
        [self.m01_hours, self.m02_hours, self.m03_hours, self.m04_hours, self.m05_hours, self.m06_hours, self.m07_hours, self.m08_hours, self.m09_hours, self.m10_hours, self.m11_hours, self.m12_hours]
    }
}

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct VentSystemDocument {
    pub id: String,
    pub name: String,
    pub system_type: String,
    pub sfp_w_m3_s: f64,
    pub sfp_required_class: u8,
    pub heat_recovery_eta: f64,
    pub oda_class: String,
    pub filter_sup_class: String,
    pub years_since_inspection: u32,
    pub humidification_required_kg_h: f64,
    pub humidification_provided_kg_h: f64,
    pub fan_q_v_m3_s: f64,
    #[dsl(unit = "h")]
    pub fan_t_run_h: f64,
    pub duct_class: String,
    #[dsl(unit = "Pa")]
    pub duct_test_pressure_pa: f64,
    pub duct_leakage_m3_s_m2: f64,
    pub design_airflow_m3_h: f64,
    pub inspection_evidence: Option<VentilationInspectionEvidence>,
    #[cfg_attr(any(test, feature = "test-support"), serde(skip_serializing_if = "Option::is_none"))]
    pub monthly_fan_evidence: Option<MonthlyFanEvidence>,
}

impl Default for VentSystemDocument {
    fn default() -> Self {
        Self {
            id: "vent-central".into(),
            name: "Central AHU".into(),
            system_type: "central_mech".into(),
            sfp_w_m3_s: 950.0,
            sfp_required_class: 3,
            heat_recovery_eta: 0.75,
            oda_class: "ODA2".into(),
            filter_sup_class: "ePM1_55".into(),
            years_since_inspection: 1,
            humidification_required_kg_h: 0.0,
            humidification_provided_kg_h: 0.0,
            fan_q_v_m3_s: 1008.0 / 3600.0,
            fan_t_run_h: 2500.0,
            duct_class: "C".into(),
            duct_test_pressure_pa: 400.0,
            duct_leakage_m3_s_m2: 0.00008,
            design_airflow_m3_h: 1008.0,
            inspection_evidence: None,
            monthly_fan_evidence: None,
        }
    }
}

/// 📥️ The file formats the din16798 inputs are imported from, each through a leaf of the norm exchange contract.
pub const DIN16798_IMPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.json", "stdio.tsv", "stdio.xlsx"];

/// 📤️ The file formats the din16798 inputs and verification report are exported to.
pub const DIN16798_EXPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.docx", "stdio.json", "stdio.pdf", "stdio.tsv", "stdio.xlsx"];

/// 🗿️ The computed-compliance artifact this standard publishes on its app's `report:out` port —
/// lifted out of the pre-migration manifest's inline `.artifact_kind(ArtifactKindSpec { .. })` so the
/// artifact node, not the app, owns its own kind declaration.
pub fn artifact_kind() -> semio_plugin::ArtifactKindSpec {
    semio_plugin::ArtifactKindSpec {
        export_stdio_kinds: DIN16798_EXPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),
        import_stdio_kinds: DIN16798_IMPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),
        ..app_surface::artifact_kind_spec("din16798", "DIN EN 16798", DIN16798_DOCUMENT_SCHEMA)
    }
}

/// 🪪️ This subset's canonical `(artifact_kind, standard, subset)` coordinate (ticket
/// 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §1) — lives at the ARTIFACT level, not
/// under the sibling `editor` module, so a viewer file can read it without ever importing through it.
pub const DIN16798_DIALECT: semio_plugin::app::Dialect = semio_plugin::app::Dialect { artifact_kind: "s.norm-energy.din16798", standard: semio_plugin::app::StandardId("1"), subset: semio_plugin::app::SubsetId::ANY };

pub const DIN16798_DOCUMENT_SCHEMA: &str = "semio.norm.din16798/v1";

#[path = "../../🚪️io/🪶️sqlite/🦀️.rs"]
pub mod sqlite;

#[path = "../../🚪️io/🪞️records/🦀️.rs"]
mod records;
