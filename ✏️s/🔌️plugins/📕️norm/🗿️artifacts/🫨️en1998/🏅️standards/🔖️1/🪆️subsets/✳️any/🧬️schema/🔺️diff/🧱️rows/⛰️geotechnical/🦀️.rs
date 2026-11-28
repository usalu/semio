//! 🧱️ EN 1998 diff rows (geotechnical): the sparse field patch, key extractor and keyed row delta of 5 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

/// 🔑️ Key extractor of the foreign `En1998SoilLayer` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998SoilLayerKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998SoilLayer> for En1998SoilLayerKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998SoilLayer) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `En1998Foundation` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998FoundationKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Foundation> for En1998FoundationKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Foundation) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `En1998RetainingWall` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998RetainingWallKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998RetainingWall> for En1998RetainingWallKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998RetainingWall) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Foundation`.
    pub En1998FoundationPatch of semio_s_artifact_norm_en1998_model::En1998Foundation { set { supported_building_id: String, area_m2: f64, p_rd_pa: f64, passive_resistance_n: f64, k_foundation: f64, k_soil: f64, liq_n1_60: f64, liq_fines_percent: f64, liq_depth_m: f64, liq_water_depth_m: f64, liq_unit_weight_n_m3: f64, liq_magnitude: f64, liq_layer_thickness_m: f64, footing_width_m: f64, bearing_axial_n: f64, bearing_shear_n: f64, bearing_moment_nm: f64, bearing_n_max_n: f64, soil_friction_angle_deg: f64, pile_diameter_m: f64, pile_length_m: f64, pile_modulus_pa: f64, pile_subgrade_modulus_n_m3: f64, pile_head_shear_n: f64, pile_head_fixed: f64, pile_interface_depth_m: f64, pile_upper_vs_m_s: f64, pile_lower_vs_m_s: f64, pile_moment_rd_nm: f64, base_friction_angle_deg: f64, base_pore_pressure_pa: f64, pile_axial_load_n: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Foundation` list.
    pub En1998FoundationDelta { removal: En1998FoundationRemoval, insertion: En1998FoundationInsertion, relocation: En1998FoundationRelocation, modification: En1998FoundationModification, row: semio_s_artifact_norm_en1998_model::En1998Foundation, patch: En1998FoundationPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Foundation>, key: String = by En1998FoundationKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998RetainingWall`.
    pub En1998RetainingWallPatch of semio_s_artifact_norm_en1998_model::En1998RetainingWall { set { height_m: f64, phi_deg: f64, soil_gamma: f64, r: f64, h_rd_n_per_m: f64, water_height_m: f64, saturated_gamma: f64, permeability_m_s: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998RetainingWall` list.
    pub En1998RetainingWallDelta { removal: En1998RetainingWallRemoval, insertion: En1998RetainingWallInsertion, relocation: En1998RetainingWallRelocation, modification: En1998RetainingWallModification, row: semio_s_artifact_norm_en1998_model::En1998RetainingWall, patch: En1998RetainingWallPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998RetainingWall>, key: String = by En1998RetainingWallKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998SoilLayer`.
    pub En1998SoilLayerPatch of semio_s_artifact_norm_en1998_model::En1998SoilLayer { set { foundation_id: String, thickness_m: f64, unit_weight_n_m3: f64, shear_wave_velocity_m_s: f64, n1_60: f64, fines_percent: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998SoilLayer` list.
    pub En1998SoilLayerDelta { removal: En1998SoilLayerRemoval, insertion: En1998SoilLayerInsertion, relocation: En1998SoilLayerRelocation, modification: En1998SoilLayerModification, row: semio_s_artifact_norm_en1998_model::En1998SoilLayer, patch: En1998SoilLayerPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998SoilLayer>, key: String = by En1998SoilLayerKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Accelerogram`.
    pub En1998AccelerogramPatch of semio_s_artifact_norm_en1998_model::En1998Accelerogram { set { building_id: String, label: String, samples: String, dt_s: f64, scale_factor: f64 } }
}
/// 🔑️ Key extractor of the foreign `En1998Accelerogram` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998AccelerogramDeltaKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Accelerogram> for En1998AccelerogramDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Accelerogram) -> String {
        row.id.clone()
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Accelerogram` list.
    pub En1998AccelerogramDelta { removal: En1998AccelerogramRemoval, insertion: En1998AccelerogramInsertion, relocation: En1998AccelerogramRelocation, modification: En1998AccelerogramModification, row: semio_s_artifact_norm_en1998_model::En1998Accelerogram, patch: En1998AccelerogramPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Accelerogram>, key: String = by En1998AccelerogramDeltaKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998Slope`.
    pub En1998SlopePatch of semio_s_artifact_norm_en1998_model::En1998Slope { set { governing_layer_id: String, height: f64, angle: f64, friction_angle: f64, cohesion: f64, topographic_amplification: f64, circle_centre_x: f64, circle_centre_z: f64, circle_radius: f64 } }
}
/// 🔑️ Key extractor of the foreign `En1998Slope` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998SlopeDeltaKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998Slope> for En1998SlopeDeltaKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998Slope) -> String {
        row.id.clone()
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998Slope` list.
    pub En1998SlopeDelta { removal: En1998SlopeRemoval, insertion: En1998SlopeInsertion, relocation: En1998SlopeRelocation, modification: En1998SlopeModification, row: semio_s_artifact_norm_en1998_model::En1998Slope, patch: En1998SlopePatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998Slope>, key: String = by En1998SlopeDeltaKey }
}
