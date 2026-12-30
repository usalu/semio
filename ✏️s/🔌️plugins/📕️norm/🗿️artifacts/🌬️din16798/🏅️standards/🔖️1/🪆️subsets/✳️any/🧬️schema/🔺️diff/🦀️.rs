//! 🧬️ Din16798 diff schema — sparse scalar fields plus keyed row deltas for every list the document owns.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use framework_schema::ArtifactSchema;
use protocol::{ColdDiffAlgebra, DiffAlgebra, MutationDiff};

use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

//#region 🔖️Rows
/// 🧷️ Sparse patch of one row with absolute setters (`set`) and one optional record (`optional`) whose absence is an explicit flag, because a nested `Option` collapses "unchanged" and "cleared" on the wire.
macro_rules! optional_record_patch {
    ($(#[$meta:meta])* $vis:vis $patch:ident of $row:ty { set { $($set:ident : $set_ty:ty),* $(,)? } optional { $($opt:ident : $opt_ty:ty => $flag:ident),* $(,)? } }) => {
        $(#[$meta])*
        #[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_dsl_record_derive::DslRecord)]
        #[value(rename_all = "camelCase", default)]
        $vis struct $patch { $(pub $set: Option<$set_ty>,)* $(pub $opt: Option<$opt_ty>, pub $flag: Option<bool>,)* }

        impl protocol::list_delta::RowPatch<$row> for $patch {
            fn commit_into(&self, row: &mut $row, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
                $(if let Some(value) = &self.$set { row.$set = value.clone(); })*
                $(if self.$flag == Some(true) { row.$opt = None; } else if let Some(value) = &self.$opt { row.$opt = Some(value.clone()); })*
                Ok(())
            }
            fn absorb(&mut self, later: Self) {
                $(if later.$set.is_some() { self.$set = later.$set; })*
                $(if later.$flag == Some(true) { self.$flag = Some(true); self.$opt = None; } else if later.$opt.is_some() { self.$opt = later.$opt; self.$flag = None; })*
            }
            fn inverse(&self, row: &$row) -> Self {
                Self {
                    $($set: self.$set.as_ref().map(|_| row.$set.clone()),)*
                    $($opt: if self.$opt.is_some() || self.$flag == Some(true) { row.$opt.clone() } else { None },
                    $flag: if (self.$opt.is_some() || self.$flag == Some(true)) && row.$opt.is_none() { Some(true) } else { None },)*
                }
            }
            fn is_empty(&self) -> bool { true $(&& self.$set.is_none())*  $(&& self.$opt.is_none() && self.$flag != Some(true))* }
        }
    };
}

optional_record_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹 Sparse field patch of one `ZoneDocument`.
    pub Din16798ZonePatch of semio_s_artifact_norm_din16798_model::ZoneDocument { set { name: String, usage_type: String, floor_area_m2: f64, occupants: u32, comfort_category: String, pollution_class: String, comfort_model: String, t_op_winter_c: f64, t_op_summer_c: f64, air_speed_m_s: f64, clothing_clo: f64, metabolic_rate_met: f64, rh_percent: f64, outdoor_air_supplied_m3_h: f64, co2_ppm: f64, illuminance_lx: f64, noise_db: f64, turbulence_intensity_percent: f64, vent_method: String, vent_system_id: String, mechanical_cooling: semio_s_artifact_norm_din16798_model::MechanicalCooling } optional { unoccupied_ventilation: semio_s_artifact_norm_din16798_model::UnoccupiedVentilation => clear_unoccupied_ventilation, hourly_comfort: semio_s_artifact_norm_din16798_model::HourlyComfortEvidence => clear_hourly_comfort, local_thermal_comfort: semio_s_artifact_norm_din16798_model::LocalThermalComfortEvidence => clear_local_thermal_comfort, ventilation_effectiveness: f64 => clear_ventilation_effectiveness, ventilation_effectiveness_reference: String => clear_ventilation_effectiveness_reference, local_air_temperature_c: f64 => clear_local_air_temperature_c } }
}

/// 🔑️ Key extractor of the foreign `ZoneDocument` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Din16798ZoneDeltaKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_din16798_model::ZoneDocument> for Din16798ZoneDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_din16798_model::ZoneDocument) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `ZoneDocument` list.
    pub Din16798ZoneDelta { removal: Din16798ZoneRemoval, insertion: Din16798ZoneInsertion, relocation: Din16798ZoneRelocation, modification: Din16798ZoneModification, row: semio_s_artifact_norm_din16798_model::ZoneDocument, patch: Din16798ZonePatch, list: Vec<semio_s_artifact_norm_din16798_model::ZoneDocument>, key: String = by Din16798ZoneDeltaKey }
}

optional_record_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹 Sparse field patch of one `VentSystemDocument`.
    pub Din16798VentSystemPatch of semio_s_artifact_norm_din16798_model::VentSystemDocument { set { name: String, system_type: String, sfp_w_m3_s: f64, sfp_required_class: u8, heat_recovery_eta: f64, oda_class: String, filter_sup_class: String, years_since_inspection: u32, humidification_required_kg_h: f64, humidification_provided_kg_h: f64, fan_q_v_m3_s: f64, fan_t_run_h: f64, duct_class: String, duct_test_pressure_pa: f64, duct_leakage_m3_s_m2: f64, design_airflow_m3_h: f64 } optional { inspection_evidence: semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence => clear_inspection_evidence, monthly_fan_evidence: semio_s_artifact_norm_din16798_model::MonthlyFanEvidence => clear_monthly_fan_evidence } }
}

/// 🔑️ Key extractor of the foreign `VentSystemDocument` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Din16798VentSystemDeltaKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_din16798_model::VentSystemDocument> for Din16798VentSystemDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_din16798_model::VentSystemDocument) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `VentSystemDocument` list.
    pub Din16798VentSystemDelta { removal: Din16798VentSystemRemoval, insertion: Din16798VentSystemInsertion, relocation: Din16798VentSystemRelocation, modification: Din16798VentSystemModification, row: semio_s_artifact_norm_din16798_model::VentSystemDocument, patch: Din16798VentSystemPatch, list: Vec<semio_s_artifact_norm_din16798_model::VentSystemDocument>, key: String = by Din16798VentSystemDeltaKey }
}
//#endregion 🔖️Rows

//#region 🔖️Diff
/// 🔺️ Sparse delta for the Din16798 artifact: the scalar fields a mutation sets and the keyed row deltas of its lists.
#[derive(Clone, Debug, Default, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.norm-energy.din16798")]
pub struct Din16798Diff {
    #[state(artifact)]
    pub annex: Option<semio_s_plugin_norm_compliance::AnnexChoice>,
    #[state(artifact)]
    pub theta_rm_c: Option<f64>,
    #[state(artifact)]
    pub outdoor_co2_ppm: Option<f64>,
    #[state(artifact)]
    pub envelope_n50_h_inv: Option<f64>,
    #[state(artifact)]
    pub envelope_volume_m3: Option<f64>,
    #[state(artifact)]
    pub cellar_area_m2: Option<f64>,
    #[state(artifact)]
    pub cellar_ventilation_m3_h: Option<f64>,
    #[state(artifact)]
    pub night_setback_k: Option<f64>,
    #[state(artifact)]
    pub envelope_pressure_test: Option<semio_s_artifact_norm_din16798_model::EnvelopePressureTestEvidence>,
    #[state(artifact)]
    pub clear_envelope_pressure_test: Option<bool>,
    #[state(artifact)]
    pub site_wind: Option<semio_s_artifact_norm_din16798_model::SiteWindEvidence>,
    #[state(artifact)]
    pub clear_site_wind: Option<bool>,
    #[state(artifact)]
    pub steady_pressure: Option<semio_s_artifact_norm_din16798_model::SteadyPressureEvidence>,
    #[state(artifact)]
    pub clear_steady_pressure: Option<bool>,
    #[state(artifact)]
    pub zones: Din16798ZoneDelta,
    #[state(artifact)]
    pub vent_systems: Din16798VentSystemDelta,
}
//#endregion 🔖️Diff

impl MutationDiff<Din16798Snapshot> for Din16798Diff {}

impl protocol::ColdMutationDiff<Din16798Snapshot> for Din16798Diff {
    fn absorb(&mut self, other: Self) {
        if other.annex.is_some() {
            self.annex = other.annex;
        }
        if other.theta_rm_c.is_some() {
            self.theta_rm_c = other.theta_rm_c;
        }
        if other.outdoor_co2_ppm.is_some() {
            self.outdoor_co2_ppm = other.outdoor_co2_ppm;
        }
        if other.envelope_n50_h_inv.is_some() {
            self.envelope_n50_h_inv = other.envelope_n50_h_inv;
        }
        if other.envelope_volume_m3.is_some() {
            self.envelope_volume_m3 = other.envelope_volume_m3;
        }
        if other.cellar_area_m2.is_some() {
            self.cellar_area_m2 = other.cellar_area_m2;
        }
        if other.cellar_ventilation_m3_h.is_some() {
            self.cellar_ventilation_m3_h = other.cellar_ventilation_m3_h;
        }
        if other.night_setback_k.is_some() {
            self.night_setback_k = other.night_setback_k;
        }
        if other.clear_envelope_pressure_test == Some(true) {
            self.clear_envelope_pressure_test = Some(true);
            self.envelope_pressure_test = None;
        } else if other.envelope_pressure_test.is_some() {
            self.envelope_pressure_test = other.envelope_pressure_test;
            self.clear_envelope_pressure_test = None;
        }
        if other.clear_site_wind == Some(true) { self.clear_site_wind=Some(true); self.site_wind=None; } else if other.site_wind.is_some() { self.site_wind=other.site_wind; self.clear_site_wind=None; }
        if other.clear_steady_pressure == Some(true) { self.clear_steady_pressure=Some(true); self.steady_pressure=None; } else if other.steady_pressure.is_some() { self.steady_pressure=other.steady_pressure; self.clear_steady_pressure=None; }
        self.zones.absorb(other.zones);
        self.vent_systems.absorb(other.vent_systems);
    }

    fn apply(&self, unpublished: &mut Din16798Snapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(value) = self.annex {
            next.annex = value;
        }
        if let Some(value) = self.theta_rm_c {
            next.theta_rm_c = value;
        }
        if let Some(value) = self.outdoor_co2_ppm {
            next.outdoor_co2_ppm = value;
        }
        if let Some(value) = self.envelope_n50_h_inv {
            next.envelope_n50_h_inv = value;
        }
        if let Some(value) = self.envelope_volume_m3 {
            next.envelope_volume_m3 = value;
        }
        if let Some(value) = self.cellar_area_m2 {
            next.cellar_area_m2 = value;
        }
        if let Some(value) = self.cellar_ventilation_m3_h {
            next.cellar_ventilation_m3_h = value;
        }
        if let Some(value) = self.night_setback_k {
            next.night_setback_k = value;
        }
        if self.clear_envelope_pressure_test == Some(true) {
            next.envelope_pressure_test = None;
        } else if let Some(value) = &self.envelope_pressure_test {
            next.envelope_pressure_test = Some(value.clone());
        }
        if self.clear_site_wind == Some(true) { next.site_wind=None; } else if let Some(value)=&self.site_wind { next.site_wind=Some(value.clone()); }
        if self.clear_steady_pressure == Some(true) { next.steady_pressure=None; } else if let Some(value)=&self.steady_pressure { next.steady_pressure=Some(value.clone()); }
        next.zones = self.zones.commit_onto(&base.zones, capability).map_err(|error| error.under(["zones"]))?;
        next.vent_systems = self.vent_systems.commit_onto(&base.vent_systems, capability).map_err(|error| error.under(["ventSystems"]))?;
        *unpublished = next;
        Ok(())
    }
}

impl DiffAlgebra<Din16798Snapshot> for Din16798Diff {
    fn is_empty(&self) -> bool {
        self.annex.is_none()
            && self.theta_rm_c.is_none()
            && self.outdoor_co2_ppm.is_none()
            && self.envelope_n50_h_inv.is_none()
            && self.envelope_volume_m3.is_none()
            && self.cellar_area_m2.is_none()
            && self.cellar_ventilation_m3_h.is_none()
            && self.night_setback_k.is_none()
            && self.envelope_pressure_test.is_none()
            && self.clear_envelope_pressure_test != Some(true)
            && self.site_wind.is_none() && self.clear_site_wind != Some(true)
            && self.steady_pressure.is_none() && self.clear_steady_pressure != Some(true)
            && self.zones.is_empty()
            && self.vent_systems.is_empty()
    }
}

impl protocol::ColdDiffAlgebra<Din16798Snapshot> for Din16798Diff {
    fn inverse(&self, base: &Din16798Snapshot) -> Self {
        Self {
            annex: self.annex.map(|_| base.annex),
            theta_rm_c: self.theta_rm_c.map(|_| base.theta_rm_c),
            outdoor_co2_ppm: self.outdoor_co2_ppm.map(|_| base.outdoor_co2_ppm),
            envelope_n50_h_inv: self.envelope_n50_h_inv.map(|_| base.envelope_n50_h_inv),
            envelope_volume_m3: self.envelope_volume_m3.map(|_| base.envelope_volume_m3),
            cellar_area_m2: self.cellar_area_m2.map(|_| base.cellar_area_m2),
            cellar_ventilation_m3_h: self.cellar_ventilation_m3_h.map(|_| base.cellar_ventilation_m3_h),
            night_setback_k: self.night_setback_k.map(|_| base.night_setback_k),
            envelope_pressure_test: if self.envelope_pressure_test.is_some() || self.clear_envelope_pressure_test == Some(true) { base.envelope_pressure_test.clone() } else { None },
            clear_envelope_pressure_test: if (self.envelope_pressure_test.is_some() || self.clear_envelope_pressure_test == Some(true)) && base.envelope_pressure_test.is_none() { Some(true) } else { None },
            site_wind: if self.site_wind.is_some() || self.clear_site_wind == Some(true) { base.site_wind.clone() } else { None },
            clear_site_wind: if (self.site_wind.is_some() || self.clear_site_wind == Some(true)) && base.site_wind.is_none() { Some(true) } else { None },
            steady_pressure: if self.steady_pressure.is_some() || self.clear_steady_pressure == Some(true) { base.steady_pressure.clone() } else { None },
            clear_steady_pressure: if (self.steady_pressure.is_some() || self.clear_steady_pressure == Some(true)) && base.steady_pressure.is_none() { Some(true) } else { None },
            zones: self.zones.inverse(&base.zones),
            vent_systems: self.vent_systems.inverse(&base.vent_systems),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `diff` schema facet.
pub const DIFF_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") };
//#endregion 🍃️FacetLeaves

#[path = "../../🚪️io/📝️text/🔺️diff/🦀️.rs"]
pub mod text;

#[path = "../../🚪️io/💾️binary/🔺️diff/🦀️.rs"]
pub mod binary;
