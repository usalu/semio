//! 🧬️ Din18599 keyed sparse diff — scalar setters, id/index/key keyed row diffs and per-field section patches; no whole-snapshot, whole-list or generic value patch.
//!
//! `apply` is the only snapshot writer and is reachable solely through `protocol::apply_diff`, which mints the `ApplyCapability`.
//! `absorb` coalesces same-key entries (patch∘patch, create∘delete, delete∘create) and `DiffAlgebra::inverse` returns the negative
//! diff, read row by row from the base.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

use protocol::list_delta::Keyed as _;

/// 🩹️ Sparse patch of the `zones` row addressed by its key.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599ZonesPatch {
    pub label_en: Option<String>,
    pub label_de: Option<String>,
    pub usage_profile: Option<semio_s_artifact_norm_din18599_model::UsageProfile>,
    pub fan_schedule: Option<Din18599ZonesPatchFanScheduleValue>,
    pub occupancy_profile: Option<Din18599ZonesPatchOccupancyProfileValue>,
    pub facade_daylight: Option<Din18599ZonesPatchFacadeDaylightValue>,
    pub lighting_room_index: Option<Din18599ZonesPatchLightingRoomIndexValue>,
    pub area_m2: Option<f64>,
    pub volume_m3: Option<f64>,
    pub theta_i_heat_c: Option<f64>,
    pub theta_i_cool_c: Option<f64>,
    pub occupants: Option<u32>,
    pub internal_gains_w_m2: Option<f64>,
    pub lighting_power_w_m2: Option<f64>,
    pub thermal_mass_class: Option<semio_s_artifact_norm_din18599_model::ThermalMassClass>,
    pub c_wirk_wh_m2k: Option<f64>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_din18599_model::ThermalZone> for Din18599ZonesPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_din18599_model::ThermalZone, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.label_en {
            row.label_en = value.clone();
        }
        if let Some(value) = &self.label_de {
            row.label_de = value.clone();
        }
        if let Some(value) = &self.usage_profile {
            row.usage_profile = value.clone();
        }
        if let Some(value) = &self.occupancy_profile { row.occupancy_profile = value.value; }
        if let Some(value) = &self.fan_schedule {
            row.fan_schedule = value.value.clone();
        }
        if let Some(value) = &self.facade_daylight { row.facade_daylight = value.value.clone(); }
        if let Some(value) = &self.lighting_room_index { row.lighting_room_index = value.value.clone(); }
        if let Some(value) = &self.area_m2 {
            row.area_m2 = value.clone();
        }
        if let Some(value) = &self.volume_m3 {
            row.volume_m3 = value.clone();
        }
        if let Some(value) = &self.theta_i_heat_c {
            row.theta_i_heat_c = value.clone();
        }
        if let Some(value) = &self.theta_i_cool_c {
            row.theta_i_cool_c = value.clone();
        }
        if let Some(value) = &self.occupants {
            row.occupants = value.clone();
        }
        if let Some(value) = &self.internal_gains_w_m2 {
            row.internal_gains_w_m2 = value.clone();
        }
        if let Some(value) = &self.lighting_power_w_m2 {
            row.lighting_power_w_m2 = value.clone();
        }
        if let Some(value) = &self.thermal_mass_class {
            row.thermal_mass_class = value.clone();
        }
        if let Some(value) = &self.c_wirk_wh_m2k {
            row.c_wirk_wh_m2k = value.clone();
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.label_en.is_some() {
            self.label_en = later.label_en;
        }
        if later.label_de.is_some() {
            self.label_de = later.label_de;
        }
        if later.usage_profile.is_some() {
            self.usage_profile = later.usage_profile;
        }
        if later.occupancy_profile.is_some() { self.occupancy_profile = later.occupancy_profile; }
        if later.fan_schedule.is_some() {
            self.fan_schedule = later.fan_schedule;
        }
        if later.facade_daylight.is_some() { self.facade_daylight = later.facade_daylight; }
        if later.lighting_room_index.is_some() { self.lighting_room_index = later.lighting_room_index; }
        if later.area_m2.is_some() {
            self.area_m2 = later.area_m2;
        }
        if later.volume_m3.is_some() {
            self.volume_m3 = later.volume_m3;
        }
        if later.theta_i_heat_c.is_some() {
            self.theta_i_heat_c = later.theta_i_heat_c;
        }
        if later.theta_i_cool_c.is_some() {
            self.theta_i_cool_c = later.theta_i_cool_c;
        }
        if later.occupants.is_some() {
            self.occupants = later.occupants;
        }
        if later.internal_gains_w_m2.is_some() {
            self.internal_gains_w_m2 = later.internal_gains_w_m2;
        }
        if later.lighting_power_w_m2.is_some() {
            self.lighting_power_w_m2 = later.lighting_power_w_m2;
        }
        if later.thermal_mass_class.is_some() {
            self.thermal_mass_class = later.thermal_mass_class;
        }
        if later.c_wirk_wh_m2k.is_some() {
            self.c_wirk_wh_m2k = later.c_wirk_wh_m2k;
        }
    }

    fn inverse(&self, row: &semio_s_artifact_norm_din18599_model::ThermalZone) -> Self {
        Self {
            label_en: self.label_en.as_ref().map(|_| row.label_en.clone()),
            label_de: self.label_de.as_ref().map(|_| row.label_de.clone()),
            usage_profile: self.usage_profile.as_ref().map(|_| row.usage_profile.clone()),
            occupancy_profile: self.occupancy_profile.as_ref().map(|_| Din18599ZonesPatchOccupancyProfileValue { value: row.occupancy_profile }),
            fan_schedule: self.fan_schedule.as_ref().map(|_| Din18599ZonesPatchFanScheduleValue { value: row.fan_schedule.clone() }),
            facade_daylight: self.facade_daylight.as_ref().map(|_| Din18599ZonesPatchFacadeDaylightValue { value: row.facade_daylight.clone() }),
            lighting_room_index: self.lighting_room_index.as_ref().map(|_| Din18599ZonesPatchLightingRoomIndexValue { value: row.lighting_room_index.clone() }),
            area_m2: self.area_m2.as_ref().map(|_| row.area_m2.clone()),
            volume_m3: self.volume_m3.as_ref().map(|_| row.volume_m3.clone()),
            theta_i_heat_c: self.theta_i_heat_c.as_ref().map(|_| row.theta_i_heat_c.clone()),
            theta_i_cool_c: self.theta_i_cool_c.as_ref().map(|_| row.theta_i_cool_c.clone()),
            occupants: self.occupants.as_ref().map(|_| row.occupants.clone()),
            internal_gains_w_m2: self.internal_gains_w_m2.as_ref().map(|_| row.internal_gains_w_m2.clone()),
            lighting_power_w_m2: self.lighting_power_w_m2.as_ref().map(|_| row.lighting_power_w_m2.clone()),
            thermal_mass_class: self.thermal_mass_class.as_ref().map(|_| row.thermal_mass_class.clone()),
            c_wirk_wh_m2k: self.c_wirk_wh_m2k.as_ref().map(|_| row.c_wirk_wh_m2k.clone()),
        }
    }

    fn is_empty(&self) -> bool {
        self.label_en.is_none() && self.label_de.is_none() && self.usage_profile.is_none() && self.fan_schedule.is_none() && self.occupancy_profile.is_none() && self.facade_daylight.is_none() && self.lighting_room_index.is_none() && self.area_m2.is_none() && self.volume_m3.is_none() && self.theta_i_heat_c.is_none() && self.theta_i_cool_c.is_none() && self.occupants.is_none() && self.internal_gains_w_m2.is_none() && self.lighting_power_w_m2.is_none() && self.thermal_mass_class.is_none() && self.c_wirk_wh_m2k.is_none()
    }
}

/// ☀️ Carries an explicitly set or cleared façade daylight record.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599ZonesPatchFacadeDaylightValue { pub value: Option<semio_s_artifact_norm_din18599_model::FacadeDaylightEvidence> }

/// 💡️ Carries an explicitly set or cleared room-index record.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599ZonesPatchLightingRoomIndexValue { pub value: Option<semio_s_artifact_norm_din18599_model::LightingRoomIndexEvidence> }

/// 🎁️ Carries an explicitly set or cleared fan schedule.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599ZonesPatchFanScheduleValue {
    pub value: Option<semio_s_artifact_norm_din18599_model::FanOperatingSchedule>,
}

#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599ZonesPatchOccupancyProfileValue {
    pub value: Option<semio_s_artifact_norm_din18599_model::OccupancyProfile>,
}

/// 🔑️ Key extractor of the foreign `ThermalZone` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Din18599ZonesRowsKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_din18599_model::ThermalZone> for Din18599ZonesRowsKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_din18599_model::ThermalZone) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `zones` list (rows keyed by `id`).
    pub Din18599ZonesRows { removal: Din18599ZonesRemoved, insertion: Din18599ZonesInserted, relocation: Din18599ZonesMoved, modification: Din18599ZonesModified, row: semio_s_artifact_norm_din18599_model::ThermalZone, patch: Din18599ZonesPatch, list: Vec<semio_s_artifact_norm_din18599_model::ThermalZone>, key: String = by Din18599ZonesRowsKey }
}

/// 🩹️ Sparse patch of the `elements` row addressed by its key.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599ElementsPatch {
    pub label_en: Option<String>,
    pub label_de: Option<String>,
    pub kind: Option<semio_s_artifact_norm_din18599_model::ElementKind>,
    pub zone_id: Option<String>,
    pub area_m2: Option<f64>,
    pub u_value_w_m2k: Option<f64>,
    pub orientation_deg: Option<f64>,
    pub tilt_deg: Option<f64>,
    pub g_value: Option<f64>,
    pub fc: Option<f64>,
    pub transparent_area_ratio: Option<Din18599ElementsPatchTransparentAreaRatioValue>,
    pub adjacency: Option<semio_s_artifact_norm_din18599_model::Adjacency>,
}

/// 🎁️ Carries an explicitly set or cleared transparent area ratio.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599ElementsPatchTransparentAreaRatioValue {
    pub value: Option<f64>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_din18599_model::EnvelopeElement> for Din18599ElementsPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_din18599_model::EnvelopeElement, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.label_en {
            row.label_en = value.clone();
        }
        if let Some(value) = &self.label_de {
            row.label_de = value.clone();
        }
        if let Some(value) = &self.kind {
            row.kind = value.clone();
        }
        if let Some(value) = &self.zone_id {
            row.zone_id = value.clone();
        }
        if let Some(value) = &self.area_m2 {
            row.area_m2 = value.clone();
        }
        if let Some(value) = &self.u_value_w_m2k {
            row.u_value_w_m2k = value.clone();
        }
        if let Some(value) = &self.orientation_deg {
            row.orientation_deg = value.clone();
        }
        if let Some(value) = &self.tilt_deg {
            row.tilt_deg = value.clone();
        }
        if let Some(value) = &self.g_value {
            row.g_value = value.clone();
        }
        if let Some(value) = &self.fc {
            row.fc = value.clone();
        }
        if let Some(update) = &self.transparent_area_ratio {
            row.transparent_area_ratio = update.value;
        }
        if let Some(value) = &self.adjacency {
            row.adjacency = value.clone();
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.label_en.is_some() {
            self.label_en = later.label_en;
        }
        if later.label_de.is_some() {
            self.label_de = later.label_de;
        }
        if later.kind.is_some() {
            self.kind = later.kind;
        }
        if later.zone_id.is_some() {
            self.zone_id = later.zone_id;
        }
        if later.area_m2.is_some() {
            self.area_m2 = later.area_m2;
        }
        if later.u_value_w_m2k.is_some() {
            self.u_value_w_m2k = later.u_value_w_m2k;
        }
        if later.orientation_deg.is_some() {
            self.orientation_deg = later.orientation_deg;
        }
        if later.tilt_deg.is_some() {
            self.tilt_deg = later.tilt_deg;
        }
        if later.g_value.is_some() {
            self.g_value = later.g_value;
        }
        if later.fc.is_some() {
            self.fc = later.fc;
        }
        if later.transparent_area_ratio.is_some() {
            self.transparent_area_ratio = later.transparent_area_ratio;
        }
        if later.adjacency.is_some() {
            self.adjacency = later.adjacency;
        }
    }

    fn inverse(&self, row: &semio_s_artifact_norm_din18599_model::EnvelopeElement) -> Self {
        Self {
            label_en: self.label_en.as_ref().map(|_| row.label_en.clone()),
            label_de: self.label_de.as_ref().map(|_| row.label_de.clone()),
            kind: self.kind.as_ref().map(|_| row.kind.clone()),
            zone_id: self.zone_id.as_ref().map(|_| row.zone_id.clone()),
            area_m2: self.area_m2.as_ref().map(|_| row.area_m2.clone()),
            u_value_w_m2k: self.u_value_w_m2k.as_ref().map(|_| row.u_value_w_m2k.clone()),
            orientation_deg: self.orientation_deg.as_ref().map(|_| row.orientation_deg.clone()),
            tilt_deg: self.tilt_deg.as_ref().map(|_| row.tilt_deg.clone()),
            g_value: self.g_value.as_ref().map(|_| row.g_value.clone()),
            fc: self.fc.as_ref().map(|_| row.fc.clone()),
            transparent_area_ratio: self.transparent_area_ratio.as_ref().map(|_| Din18599ElementsPatchTransparentAreaRatioValue { value: row.transparent_area_ratio }),
            adjacency: self.adjacency.as_ref().map(|_| row.adjacency.clone()),
        }
    }

    fn is_empty(&self) -> bool {
        self.label_en.is_none() && self.label_de.is_none() && self.kind.is_none() && self.zone_id.is_none() && self.area_m2.is_none() && self.u_value_w_m2k.is_none() && self.orientation_deg.is_none() && self.tilt_deg.is_none() && self.g_value.is_none() && self.fc.is_none() && self.transparent_area_ratio.is_none() && self.adjacency.is_none()
    }
}

/// 🔑️ Key extractor of the foreign `EnvelopeElement` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Din18599ElementsRowsKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_din18599_model::EnvelopeElement> for Din18599ElementsRowsKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_din18599_model::EnvelopeElement) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `elements` list (rows keyed by `id`).
    pub Din18599ElementsRows { removal: Din18599ElementsRemoved, insertion: Din18599ElementsInserted, relocation: Din18599ElementsMoved, modification: Din18599ElementsModified, row: semio_s_artifact_norm_din18599_model::EnvelopeElement, patch: Din18599ElementsPatch, list: Vec<semio_s_artifact_norm_din18599_model::EnvelopeElement>, key: String = by Din18599ElementsRowsKey }
}

/// 🩹️ Sparse per-field patch of the `heating` section.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599HeatingPatch {
    pub generation_efficiency: Option<f64>,
    pub distribution_efficiency: Option<f64>,
    pub storage_efficiency: Option<f64>,
    pub transfer_efficiency: Option<f64>,
    pub energy_carrier: Option<String>,
}

impl Din18599HeatingPatch {
    fn apply_to_row(&self, row: &mut semio_s_artifact_norm_din18599_model::HeatingSystem) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.generation_efficiency {
            row.generation_efficiency = value.clone();
        }
        if let Some(value) = &self.distribution_efficiency {
            row.distribution_efficiency = value.clone();
        }
        if let Some(value) = &self.storage_efficiency {
            row.storage_efficiency = value.clone();
        }
        if let Some(value) = &self.transfer_efficiency {
            row.transfer_efficiency = value.clone();
        }
        if let Some(value) = &self.energy_carrier {
            row.energy_carrier = value.clone();
        }
        Ok(())
    }

    fn merge(&mut self, other: Self) {
        if other.generation_efficiency.is_some() {
            self.generation_efficiency = other.generation_efficiency;
        }
        if other.distribution_efficiency.is_some() {
            self.distribution_efficiency = other.distribution_efficiency;
        }
        if other.storage_efficiency.is_some() {
            self.storage_efficiency = other.storage_efficiency;
        }
        if other.transfer_efficiency.is_some() {
            self.transfer_efficiency = other.transfer_efficiency;
        }
        if other.energy_carrier.is_some() {
            self.energy_carrier = other.energy_carrier;
        }
    }

    fn inverse_from_row(&self, row: &semio_s_artifact_norm_din18599_model::HeatingSystem) -> Self {
        Self {
            generation_efficiency: self.generation_efficiency.as_ref().map(|_| row.generation_efficiency.clone()),
            distribution_efficiency: self.distribution_efficiency.as_ref().map(|_| row.distribution_efficiency.clone()),
            storage_efficiency: self.storage_efficiency.as_ref().map(|_| row.storage_efficiency.clone()),
            transfer_efficiency: self.transfer_efficiency.as_ref().map(|_| row.transfer_efficiency.clone()),
            energy_carrier: self.energy_carrier.as_ref().map(|_| row.energy_carrier.clone()),
        }
    }
}

/// 🩹️ Sparse per-field patch of the `dhw` section.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599DhwPatch {
    pub dwelling_count: Option<u32>,
    pub specific_demand_kwh_person_a: Option<f64>,
    pub storage_loss_kwh_a: Option<f64>,
    pub distribution_loss_kwh_a: Option<f64>,
    pub energy_carrier: Option<String>,
}

impl Din18599DhwPatch {
    fn apply_to_row(&self, row: &mut semio_s_artifact_norm_din18599_model::DhwSystem) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = self.dwelling_count {
            row.dwelling_count = value;
        }
        if let Some(value) = &self.specific_demand_kwh_person_a {
            row.specific_demand_kwh_person_a = value.clone();
        }
        if let Some(value) = &self.storage_loss_kwh_a {
            row.storage_loss_kwh_a = value.clone();
        }
        if let Some(value) = &self.distribution_loss_kwh_a {
            row.distribution_loss_kwh_a = value.clone();
        }
        if let Some(value) = &self.energy_carrier {
            row.energy_carrier = value.clone();
        }
        Ok(())
    }

    fn merge(&mut self, other: Self) {
        if other.dwelling_count.is_some() {
            self.dwelling_count = other.dwelling_count;
        }
        if other.specific_demand_kwh_person_a.is_some() {
            self.specific_demand_kwh_person_a = other.specific_demand_kwh_person_a;
        }
        if other.storage_loss_kwh_a.is_some() {
            self.storage_loss_kwh_a = other.storage_loss_kwh_a;
        }
        if other.distribution_loss_kwh_a.is_some() {
            self.distribution_loss_kwh_a = other.distribution_loss_kwh_a;
        }
        if other.energy_carrier.is_some() {
            self.energy_carrier = other.energy_carrier;
        }
    }

    fn inverse_from_row(&self, row: &semio_s_artifact_norm_din18599_model::DhwSystem) -> Self {
        Self {
            dwelling_count: self.dwelling_count.map(|_| row.dwelling_count),
            specific_demand_kwh_person_a: self.specific_demand_kwh_person_a.as_ref().map(|_| row.specific_demand_kwh_person_a.clone()),
            storage_loss_kwh_a: self.storage_loss_kwh_a.as_ref().map(|_| row.storage_loss_kwh_a.clone()),
            distribution_loss_kwh_a: self.distribution_loss_kwh_a.as_ref().map(|_| row.distribution_loss_kwh_a.clone()),
            energy_carrier: self.energy_carrier.as_ref().map(|_| row.energy_carrier.clone()),
        }
    }
}

/// 🩹️ Sparse per-field patch of the `ventilation` section.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599VentilationPatch {
    pub airflow_m3_h: Option<f64>,
    pub heat_recovery_eta: Option<f64>,
    pub fan_power_w: Option<f64>,
}

impl Din18599VentilationPatch {
    fn apply_to_row(&self, row: &mut semio_s_artifact_norm_din18599_model::VentilationSystem) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.airflow_m3_h {
            row.airflow_m3_h = value.clone();
        }
        if let Some(value) = &self.heat_recovery_eta {
            row.heat_recovery_eta = value.clone();
        }
        if let Some(value) = &self.fan_power_w {
            row.fan_power_w = value.clone();
        }
        Ok(())
    }

    fn merge(&mut self, other: Self) {
        if other.airflow_m3_h.is_some() {
            self.airflow_m3_h = other.airflow_m3_h;
        }
        if other.heat_recovery_eta.is_some() {
            self.heat_recovery_eta = other.heat_recovery_eta;
        }
        if other.fan_power_w.is_some() {
            self.fan_power_w = other.fan_power_w;
        }
    }

    fn inverse_from_row(&self, row: &semio_s_artifact_norm_din18599_model::VentilationSystem) -> Self {
        Self {
            airflow_m3_h: self.airflow_m3_h.as_ref().map(|_| row.airflow_m3_h.clone()),
            heat_recovery_eta: self.heat_recovery_eta.as_ref().map(|_| row.heat_recovery_eta.clone()),
            fan_power_w: self.fan_power_w.as_ref().map(|_| row.fan_power_w.clone()),
        }
    }
}

/// 🩹️ Sparse per-field patch of the `cooling` section.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599CoolingPatch {
    pub plant: Option<Din18599CoolingPatchPlantValue>,
}

impl Din18599CoolingPatch {
    fn apply_to_row(&self, row: &mut semio_s_artifact_norm_din18599_model::CoolingSystem) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.plant {
            row.plant = value.value.clone();
        }
        Ok(())
    }

    fn merge(&mut self, other: Self) {
        if other.plant.is_some() {
            self.plant = other.plant;
        }
    }

    fn inverse_from_row(&self, row: &semio_s_artifact_norm_din18599_model::CoolingSystem) -> Self {
        Self {
            plant: self.plant.as_ref().map(|_| Din18599CoolingPatchPlantValue { value: row.plant.clone() }),
        }
    }
}

/// 🩹️ Sparse per-field patch of the `lighting` section.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599LightingPatch {
    pub control_factor: Option<f64>,
}

impl Din18599LightingPatch {
    fn apply_to_row(&self, row: &mut semio_s_artifact_norm_din18599_model::LightingSystem) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.control_factor {
            row.control_factor = value.clone();
        }
        Ok(())
    }

    fn merge(&mut self, other: Self) {
        if other.control_factor.is_some() {
            self.control_factor = other.control_factor;
        }
    }

    fn inverse_from_row(&self, row: &semio_s_artifact_norm_din18599_model::LightingSystem) -> Self {
        Self {
            control_factor: self.control_factor.as_ref().map(|_| row.control_factor.clone()),
        }
    }
}

/// 🩹️ Sparse per-field patch of the `renewables` section.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599RenewablesPatch {
    pub pv_monthly: Option<Din18599RenewablesPatchPvMonthlyValue>,
    pub heat_led_cogeneration: Option<Din18599RenewablesPatchHeatLedCogenerationValue>,
    pub wind_production: Option<Din18599RenewablesPatchWindProductionValue>,
    pub pv_area_m2: Option<f64>,
    pub pv_efficiency: Option<f64>,
    pub solar_thermal_kwh_a: Option<f64>,
}

impl Din18599RenewablesPatch {
    fn apply_to_row(&self, row: &mut semio_s_artifact_norm_din18599_model::Renewables) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.pv_monthly {
            row.pv_monthly = value.value.clone();
        }
        if let Some(value) = &self.wind_production {
            row.wind_production = value.value.clone();
        }
        if let Some(value) = &self.heat_led_cogeneration {
            row.heat_led_cogeneration = value.value.clone();
        }
        if let Some(value) = &self.pv_area_m2 {
            row.pv_area_m2 = value.clone();
        }
        if let Some(value) = &self.pv_efficiency {
            row.pv_efficiency = value.clone();
        }
        if let Some(value) = &self.solar_thermal_kwh_a {
            row.solar_thermal_kwh_a = value.clone();
        }
        Ok(())
    }

    fn merge(&mut self, other: Self) {
        if other.pv_monthly.is_some() {
            self.pv_monthly = other.pv_monthly;
        }
        if other.wind_production.is_some() {
            self.wind_production = other.wind_production;
        }
        if other.heat_led_cogeneration.is_some() {
            self.heat_led_cogeneration = other.heat_led_cogeneration;
        }
        if other.pv_area_m2.is_some() {
            self.pv_area_m2 = other.pv_area_m2;
        }
        if other.pv_efficiency.is_some() {
            self.pv_efficiency = other.pv_efficiency;
        }
        if other.solar_thermal_kwh_a.is_some() {
            self.solar_thermal_kwh_a = other.solar_thermal_kwh_a;
        }
    }

    fn inverse_from_row(&self, row: &semio_s_artifact_norm_din18599_model::Renewables) -> Self {
        Self {
            pv_monthly: self.pv_monthly.as_ref().map(|_| Din18599RenewablesPatchPvMonthlyValue { value: row.pv_monthly.clone() }),
            wind_production: self.wind_production.as_ref().map(|_| Din18599RenewablesPatchWindProductionValue { value: row.wind_production.clone() }),
            heat_led_cogeneration: self.heat_led_cogeneration.as_ref().map(|_| Din18599RenewablesPatchHeatLedCogenerationValue { value: row.heat_led_cogeneration.clone() }),
            pv_area_m2: self.pv_area_m2.as_ref().map(|_| row.pv_area_m2.clone()),
            pv_efficiency: self.pv_efficiency.as_ref().map(|_| row.pv_efficiency.clone()),
            solar_thermal_kwh_a: self.solar_thermal_kwh_a.as_ref().map(|_| row.solar_thermal_kwh_a.clone()),
        }
    }
}

/// 🎁️ Carries an explicitly set or cleared monthly PV record.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599RenewablesPatchPvMonthlyValue {
    pub value: Option<semio_s_artifact_norm_din18599_model::PvMonthlyEvidence>,
}

/// 🌬️ Carries an explicitly set or cleared wind record.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599RenewablesPatchWindProductionValue {
    pub value: Option<semio_s_artifact_norm_din18599_model::WindProductionEvidence>,
}

/// 🎁️ Carries explicitly set or cleared cogeneration evidence.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599RenewablesPatchHeatLedCogenerationValue {
    pub value: Option<semio_s_artifact_norm_din18599_model::HeatLedCogenerationEvidence>,
}

/// 🩹️ Sparse per-field patch of the `climate` section.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599ClimatePatch {
    pub theta_e_c: Option<[f64; 12]>,
    pub g_h_w_m2: Option<[f64; 12]>,
}

impl Din18599ClimatePatch {
    fn apply_to_row(&self, row: &mut semio_s_artifact_norm_din18599_model::MonthlyClimate) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.theta_e_c {
            row.theta_e_c = value.clone();
        }
        if let Some(value) = &self.g_h_w_m2 {
            row.g_h_w_m2 = value.clone();
        }
        Ok(())
    }

    fn merge(&mut self, other: Self) {
        if other.theta_e_c.is_some() {
            self.theta_e_c = other.theta_e_c;
        }
        if other.g_h_w_m2.is_some() {
            self.g_h_w_m2 = other.g_h_w_m2;
        }
    }

    fn inverse_from_row(&self, row: &semio_s_artifact_norm_din18599_model::MonthlyClimate) -> Self {
        Self {
            theta_e_c: self.theta_e_c.as_ref().map(|_| row.theta_e_c.clone()),
            g_h_w_m2: self.g_h_w_m2.as_ref().map(|_| row.g_h_w_m2.clone()),
        }
    }
}

/// 🎁️ Carries the optional `CoolingSystem.plant` value so an explicit `None` stays distinct from an untouched field.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Din18599CoolingPatchPlantValue {
    pub value: Option<semio_s_artifact_norm_din18599_model::CoolingPlant>,
}

/// 🎁️ Distinguishes clearing thermal-bridge evidence from an unchanged field.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct ThermalBridgeCorrectionPatch {
    pub value: Option<semio_s_artifact_norm_din18599_model::ThermalBridgeCorrectionEvidence>,
}

/// 🎁️ Distinguishes clearing air-treatment evidence from an unchanged field.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct AirTreatmentEvidencePatch {
    pub value: Option<semio_s_artifact_norm_din18599_model::AirTreatmentEvidence>,
}

/// 🔺️ Keyed sparse diff of the Din18599 artifact: scalar setters, keyed row diffs and per-field section patches.
#[derive(Clone, Debug, Default, PartialEq, framework_schema::ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.norm-energy.din18599")]
pub struct Din18599Diff {
    #[state(artifact)]
    pub building_category: Option<semio_s_artifact_norm_din18599_model::BuildingCategory>,
    #[state(artifact)]
    pub attachment: Option<semio_s_artifact_norm_din18599_model::Attachment>,
    #[state(artifact)]
    pub use_class: Option<semio_s_artifact_norm_din18599_model::UseClass>,
    #[state(artifact)]
    pub method: Option<semio_s_artifact_norm_din18599_model::CalculationMethod>,
    #[state(artifact)]
    pub net_floor_area_m2: Option<f64>,
    #[state(artifact)]
    pub heated_volume_m3: Option<f64>,
    #[state(artifact)]
    pub geg_qp_factor: Option<f64>,
    #[state(artifact)]
    pub delta_u_wb_w_m2k: Option<f64>,
    #[state(artifact)]
    pub thermal_bridge_correction: Option<ThermalBridgeCorrectionPatch>,
    #[state(artifact)]
    pub air_treatment_evidence: Option<AirTreatmentEvidencePatch>,
    #[state(artifact)]
    pub automation_class: Option<semio_s_artifact_norm_din18599_model::AutomationClass>,
    #[state(artifact)]
    pub construction_state: Option<semio_s_artifact_norm_din18599_model::ConstructionState>,
    #[state(artifact)]
    pub zones: Option<Din18599ZonesRows>,
    #[state(artifact)]
    pub elements: Option<Din18599ElementsRows>,
    #[state(artifact)]
    pub heating: Option<Din18599HeatingPatch>,
    #[state(artifact)]
    pub dhw: Option<Din18599DhwPatch>,
    #[state(artifact)]
    pub ventilation: Option<Din18599VentilationPatch>,
    #[state(artifact)]
    pub cooling: Option<Din18599CoolingPatch>,
    #[state(artifact)]
    pub lighting: Option<Din18599LightingPatch>,
    #[state(artifact)]
    pub renewables: Option<Din18599RenewablesPatch>,
    #[state(artifact)]
    pub climate: Option<Din18599ClimatePatch>,
    #[state(artifact)]
    #[cfg_attr(any(test, feature = "test-support"), serde(skip_serializing_if = "Option::is_none"))]
    #[value(skip_serializing_if = "Option::is_none")]
    pub stated_zeros: Option<semio_s_plugin_norm_compliance::StatedZerosRows>,
}

impl Din18599Diff {
    /// 🔗️ This edit together with what it does to the stated zeros of `base`: a statement goes when the edit changes or removes its own entry.
    pub fn following(mut self, base: &Din18599Snapshot) -> Self {
        if base.stated().is_empty() {
            return self;
        }
        if let Ok(after) = protocol::apply_diff_cold(&self, base) {
            self.stated_zeros = Some(semio_s_plugin_norm_compliance::StatedZerosRows::following(base.stated(), &base.zero_entries(), &after.zero_entries())).filter(|rows| !rows.is_empty());
        }
        self
    }

    /// ↩️ The stated zeros of `base` this edit withdraws; its inverse states them again.
    pub fn withdrawn_zeros(&self, base: &Din18599Snapshot) -> Vec<semio_s_plugin_norm_compliance::StatedZero> {
        let withdrawn = |path: &String| self.stated_zeros.as_ref().is_some_and(|rows| rows.withdrawn.contains(path));
        base.stated().iter().filter(|statement| withdrawn(&statement.path)).cloned().collect()
    }
}

impl protocol::MutationDiff<Din18599Snapshot> for Din18599Diff {}

impl protocol::ColdMutationDiff<Din18599Snapshot> for Din18599Diff {
    fn absorb(&mut self, other: Self) {
        if other.building_category.is_some() {
            self.building_category = other.building_category;
        }
        if other.attachment.is_some() {
            self.attachment = other.attachment;
        }
        if other.use_class.is_some() {
            self.use_class = other.use_class;
        }
        if other.method.is_some() {
            self.method = other.method;
        }
        if other.net_floor_area_m2.is_some() {
            self.net_floor_area_m2 = other.net_floor_area_m2;
        }
        if other.heated_volume_m3.is_some() {
            self.heated_volume_m3 = other.heated_volume_m3;
        }
        if other.geg_qp_factor.is_some() {
            self.geg_qp_factor = other.geg_qp_factor;
        }
        if other.delta_u_wb_w_m2k.is_some() {
            self.delta_u_wb_w_m2k = other.delta_u_wb_w_m2k;
        }
        if other.thermal_bridge_correction.is_some() {
            self.thermal_bridge_correction = other.thermal_bridge_correction;
        }
        if other.air_treatment_evidence.is_some() { self.air_treatment_evidence = other.air_treatment_evidence; }
        if other.automation_class.is_some() {
            self.automation_class = other.automation_class;
        }
        if other.construction_state.is_some() {
            self.construction_state = other.construction_state;
        }
        if let Some(theirs) = other.zones {
            match self.zones.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.zones = Some(theirs),
            }
            self.zones = self.zones.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.elements {
            match self.elements.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.elements = Some(theirs),
            }
            self.elements = self.elements.take().filter(|rows| !rows.is_empty());
        }
        if let Some(theirs) = other.heating {
            match self.heating.as_mut() {
                Some(mine) => mine.merge(theirs),
                None => self.heating = Some(theirs),
            }
        }
        if let Some(theirs) = other.dhw {
            match self.dhw.as_mut() {
                Some(mine) => mine.merge(theirs),
                None => self.dhw = Some(theirs),
            }
        }
        if let Some(theirs) = other.ventilation {
            match self.ventilation.as_mut() {
                Some(mine) => mine.merge(theirs),
                None => self.ventilation = Some(theirs),
            }
        }
        if let Some(theirs) = other.cooling {
            match self.cooling.as_mut() {
                Some(mine) => mine.merge(theirs),
                None => self.cooling = Some(theirs),
            }
        }
        if let Some(theirs) = other.lighting {
            match self.lighting.as_mut() {
                Some(mine) => mine.merge(theirs),
                None => self.lighting = Some(theirs),
            }
        }
        if let Some(theirs) = other.renewables {
            match self.renewables.as_mut() {
                Some(mine) => mine.merge(theirs),
                None => self.renewables = Some(theirs),
            }
        }
        if let Some(theirs) = other.climate {
            match self.climate.as_mut() {
                Some(mine) => mine.merge(theirs),
                None => self.climate = Some(theirs),
            }
        }
        if let Some(theirs) = other.stated_zeros {
            match self.stated_zeros.as_mut() {
                Some(mine) => mine.absorb(theirs),
                None => self.stated_zeros = Some(theirs),
            }
        }
    }

    fn apply(&self, unpublished: &mut Din18599Snapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(value) = &self.building_category {
            next.building_category = value.clone();
        }
        if let Some(value) = &self.attachment {
            next.attachment = value.clone();
        }
        if let Some(value) = &self.use_class {
            next.use_class = value.clone();
        }
        if let Some(value) = &self.method {
            next.method = value.clone();
        }
        if let Some(value) = &self.net_floor_area_m2 {
            next.net_floor_area_m2 = value.clone();
        }
        if let Some(value) = &self.heated_volume_m3 {
            next.heated_volume_m3 = value.clone();
        }
        if let Some(value) = &self.geg_qp_factor {
            next.geg_qp_factor = value.clone();
        }
        if let Some(value) = &self.delta_u_wb_w_m2k {
            next.delta_u_wb_w_m2k = value.clone();
        }
        if let Some(value) = &self.thermal_bridge_correction {
            next.thermal_bridge_correction = value.value.clone();
        }
        if let Some(value) = &self.air_treatment_evidence { next.air_treatment_evidence = value.value.clone(); }
        if let Some(value) = &self.automation_class {
            next.automation_class = value.clone();
        }
        if let Some(value) = &self.construction_state {
            next.construction_state = value.clone();
        }
        if let Some(rows) = &self.zones {
            next.zones = rows.commit_onto(&base.zones, capability).map_err(|error| error.under(["zones"]))?;
        }
        if let Some(rows) = &self.elements {
            next.elements = rows.commit_onto(&base.elements, capability).map_err(|error| error.under(["elements"]))?;
        }
        if let Some(patch) = &self.heating {
            patch.apply_to_row(&mut next.heating).map_err(|error| error.under(["heating"]))?;
        }
        if let Some(patch) = &self.dhw {
            patch.apply_to_row(&mut next.dhw).map_err(|error| error.under(["dhw"]))?;
        }
        if let Some(patch) = &self.ventilation {
            patch.apply_to_row(&mut next.ventilation).map_err(|error| error.under(["ventilation"]))?;
        }
        if let Some(patch) = &self.cooling {
            patch.apply_to_row(&mut next.cooling).map_err(|error| error.under(["cooling"]))?;
        }
        if let Some(patch) = &self.lighting {
            patch.apply_to_row(&mut next.lighting).map_err(|error| error.under(["lighting"]))?;
        }
        if let Some(patch) = &self.renewables {
            patch.apply_to_row(&mut next.renewables).map_err(|error| error.under(["renewables"]))?;
        }
        if let Some(patch) = &self.climate {
            patch.apply_to_row(&mut next.climate).map_err(|error| error.under(["climate"]))?;
        }
        if self.climate.is_some() {
            next.climate_table = semio_s_artifact_norm_din18599_model::din18599_climate_table_child(&next.climate);
        }
        if let Some(rows) = &self.stated_zeros {
            next.stated_zeros = Some(rows.applied(base.stated())).filter(|rows| !rows.is_empty());
        }
        *unpublished = next;
        Ok(())
    }
}

impl protocol::DiffAlgebra<Din18599Snapshot> for Din18599Diff {
    fn is_empty(&self) -> bool {
        self.building_category.is_none() && self.attachment.is_none() && self.use_class.is_none() && self.method.is_none() && self.net_floor_area_m2.is_none() && self.heated_volume_m3.is_none() && self.geg_qp_factor.is_none() && self.delta_u_wb_w_m2k.is_none() && self.thermal_bridge_correction.is_none() && self.air_treatment_evidence.is_none() && self.automation_class.is_none() && self.construction_state.is_none() && self.zones.as_ref().map_or(true, |rows| rows.is_empty()) && self.elements.as_ref().map_or(true, |rows| rows.is_empty()) && self.heating.is_none() && self.dhw.is_none() && self.ventilation.is_none() && self.cooling.is_none() && self.lighting.is_none() && self.renewables.is_none() && self.climate.is_none() && self.stated_zeros.as_ref().map_or(true, |rows| rows.is_empty())
    }
}

impl protocol::ColdDiffAlgebra<Din18599Snapshot> for Din18599Diff {
    fn inverse(&self, base: &Din18599Snapshot) -> Self {
        Self {
            building_category: self.building_category.as_ref().map(|_| base.building_category.clone()),
            attachment: self.attachment.as_ref().map(|_| base.attachment.clone()),
            use_class: self.use_class.as_ref().map(|_| base.use_class.clone()),
            method: self.method.as_ref().map(|_| base.method.clone()),
            net_floor_area_m2: self.net_floor_area_m2.as_ref().map(|_| base.net_floor_area_m2.clone()),
            heated_volume_m3: self.heated_volume_m3.as_ref().map(|_| base.heated_volume_m3.clone()),
            geg_qp_factor: self.geg_qp_factor.as_ref().map(|_| base.geg_qp_factor.clone()),
            delta_u_wb_w_m2k: self.delta_u_wb_w_m2k.as_ref().map(|_| base.delta_u_wb_w_m2k.clone()),
            thermal_bridge_correction: self.thermal_bridge_correction.as_ref().map(|_| ThermalBridgeCorrectionPatch { value: base.thermal_bridge_correction.clone() }),
            air_treatment_evidence: self.air_treatment_evidence.as_ref().map(|_| AirTreatmentEvidencePatch { value: base.air_treatment_evidence.clone() }),
            automation_class: self.automation_class.as_ref().map(|_| base.automation_class.clone()),
            construction_state: self.construction_state.as_ref().map(|_| base.construction_state.clone()),
            zones: self.zones.as_ref().map(|rows| rows.inverse(&base.zones)).filter(|rows| !rows.is_empty()),
            elements: self.elements.as_ref().map(|rows| rows.inverse(&base.elements)).filter(|rows| !rows.is_empty()),
            heating: self.heating.as_ref().map(|patch| patch.inverse_from_row(&base.heating)),
            dhw: self.dhw.as_ref().map(|patch| patch.inverse_from_row(&base.dhw)),
            ventilation: self.ventilation.as_ref().map(|patch| patch.inverse_from_row(&base.ventilation)),
            cooling: self.cooling.as_ref().map(|patch| patch.inverse_from_row(&base.cooling)),
            lighting: self.lighting.as_ref().map(|patch| patch.inverse_from_row(&base.lighting)),
            renewables: self.renewables.as_ref().map(|patch| patch.inverse_from_row(&base.renewables)),
            climate: self.climate.as_ref().map(|patch| patch.inverse_from_row(&base.climate)),
            stated_zeros: self.stated_zeros.as_ref().map(|rows| rows.inverse(base.stated())),
        }
    }
}

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `diff` schema facet.
pub const DIFF_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") };
//#endregion 🍃️FacetLeaves

#[path = "../../🚪️io/📝️text/🔺️diff/🦀️.rs"]
pub mod text;

#[path = "../../🚪️io/💾️binary/🔺️diff/🦀️.rs"]
pub mod binary;
