//! 🧱️ EN 1997 diff rows (ground): the sparse field patch, key extractor and keyed row delta of 7 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

/// 🔑️ Key extractor of the foreign `SoilLayer` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoilLayerKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::SoilLayer> for SoilLayerKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::SoilLayer) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `LabTest` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LabTestKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::LabTest> for LabTestKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::LabTest) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `LayerWater` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerWaterKey;
/// 🔑️ Key extractor of the foreign `CharacteristicBasis` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharacteristicBasisKey;
/// 🔑️ Key extractor of the foreign `Investigation` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InvestigationKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::LayerWater> for LayerWaterKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::LayerWater) -> String {
        row.id.clone()
    }
}
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::CharacteristicBasis> for CharacteristicBasisKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::CharacteristicBasis) -> String {
        row.id.clone()
    }
}
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::Investigation> for InvestigationKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::Investigation) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `layers` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997LayersPatch of semio_s_artifact_norm_en1997_model::SoilLayer { set { soil_type: semio_s_artifact_norm_en1997_model::SoilType, depth_top: f64, depth_bottom: f64, gamma: f64, gamma_prime: f64, phi_prime_deg: f64, cohesion_effective: f64, cohesion_undrained: f64, oedometric_modulus: f64, poisson_ratio: f64, cpt_qc: f64, spt_n: f64, cpt_nkt: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `layers` list (rows keyed by `id`).
    pub En1997LayersRows { removal: En1997LayersRemoved, insertion: En1997LayersInserted, relocation: En1997LayersMoved, modification: En1997LayersModified, row: semio_s_artifact_norm_en1997_model::SoilLayer, patch: En1997LayersPatch, list: Vec<semio_s_artifact_norm_en1997_model::SoilLayer>, key: String = by SoilLayerKey }
}
/// 🔑️ Key extractor of the foreign `LabPoint` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LabPointKey;
/// 🔑️ Key extractor of the foreign `InvestigationReading` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InvestigationReadingKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::LabPoint> for LabPointKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::LabPoint) -> String {
        row.id.clone()
    }
}
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::InvestigationReading> for InvestigationReadingKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::InvestigationReading) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `points` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997LabTestsPointsPatch of semio_s_artifact_norm_en1997_model::LabPoint { set { normal_stress: f64, shear_stress: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `points` list (rows keyed by `id`).
    pub En1997LabTestsPointsRows { removal: En1997LabTestsPointsRemoved, insertion: En1997LabTestsPointsInserted, relocation: En1997LabTestsPointsMoved, modification: En1997LabTestsPointsModified, row: semio_s_artifact_norm_en1997_model::LabPoint, patch: En1997LabTestsPointsPatch, list: Vec<semio_s_artifact_norm_en1997_model::LabPoint>, key: String = by LabPointKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `investigations_readings` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997InvestigationsReadingsPatch of semio_s_artifact_norm_en1997_model::InvestigationReading { set { depth: f64, measurement: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `investigations_readings` list (rows keyed by `id`).
    pub En1997InvestigationsReadingsRows { removal: En1997InvestigationsReadingsRemoved, insertion: En1997InvestigationsReadingsInserted, relocation: En1997InvestigationsReadingsMoved, modification: En1997InvestigationsReadingsModified, row: semio_s_artifact_norm_en1997_model::InvestigationReading, patch: En1997InvestigationsReadingsPatch, list: Vec<semio_s_artifact_norm_en1997_model::InvestigationReading>, key: String = by InvestigationReadingKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `lab_tests` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997LabTestsPatch of semio_s_artifact_norm_en1997_model::LabTest { set { layer_id: String, kind: semio_s_artifact_norm_en1997_model::LabTestKind, void_ratio: f64, preload_stress: f64, drainage_height: f64, consolidation_time: f64, compression_index: f64, swelling_index: f64, stress_increment: f64, secondary_compression_index: f64, design_life: f64 } nest { points: En1997LabTestsPointsRows } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `lab_tests` list (rows keyed by `id`).
    pub En1997LabTestsRows { removal: En1997LabTestsRemoved, insertion: En1997LabTestsInserted, relocation: En1997LabTestsMoved, modification: En1997LabTestsModified, row: semio_s_artifact_norm_en1997_model::LabTest, patch: En1997LabTestsPatch, list: Vec<semio_s_artifact_norm_en1997_model::LabTest>, key: String = by LabTestKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `layer_waters` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997LayerWatersPatch of semio_s_artifact_norm_en1997_model::LayerWater { set { layer_id: String, piezometric_depth: f64, permeability: f64, head_difference: f64, flow_length: f64, well_radius: f64, well_water_depth: f64, influence_radius: f64, well_capacity: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `layer_waters` list (rows keyed by `id`).
    pub En1997LayerWatersRows { removal: En1997LayerWatersRemoved, insertion: En1997LayerWatersInserted, relocation: En1997LayerWatersMoved, modification: En1997LayerWatersModified, row: semio_s_artifact_norm_en1997_model::LayerWater, patch: En1997LayerWatersPatch, list: Vec<semio_s_artifact_norm_en1997_model::LayerWater>, key: String = by LayerWaterKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `characteristic_bases` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997CharacteristicBasesPatch of semio_s_artifact_norm_en1997_model::CharacteristicBasis { set { layer_id: String, parameter: semio_s_artifact_norm_en1997_model::CharacteristicParameter, basis: semio_s_artifact_norm_en1997_model::ParameterBasis } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `characteristic_bases` list (rows keyed by `id`).
    pub En1997CharacteristicBasesRows { removal: En1997CharacteristicBasesRemoved, insertion: En1997CharacteristicBasesInserted, relocation: En1997CharacteristicBasesMoved, modification: En1997CharacteristicBasesModified, row: semio_s_artifact_norm_en1997_model::CharacteristicBasis, patch: En1997CharacteristicBasesPatch, list: Vec<semio_s_artifact_norm_en1997_model::CharacteristicBasis>, key: String = by CharacteristicBasisKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `investigations` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997InvestigationsPatch of semio_s_artifact_norm_en1997_model::Investigation { set { position_x: f64, position_y: f64, ground_level: f64, depth: f64, kind: semio_s_artifact_norm_en1997_model::InvestigationKind } nest { readings: En1997InvestigationsReadingsRows } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `investigations` list (rows keyed by `id`).
    pub En1997InvestigationsRows { removal: En1997InvestigationsRemoved, insertion: En1997InvestigationsInserted, relocation: En1997InvestigationsMoved, modification: En1997InvestigationsModified, row: semio_s_artifact_norm_en1997_model::Investigation, patch: En1997InvestigationsPatch, list: Vec<semio_s_artifact_norm_en1997_model::Investigation>, key: String = by InvestigationKey }
}
