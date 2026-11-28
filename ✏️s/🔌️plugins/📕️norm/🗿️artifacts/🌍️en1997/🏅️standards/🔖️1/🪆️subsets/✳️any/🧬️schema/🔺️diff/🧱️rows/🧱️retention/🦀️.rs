//! 🧱️ EN 1997 diff rows (retention): the sparse field patch, key extractor and keyed row delta of 6 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

/// 🔑️ Key extractor of the foreign `RetainingWall` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RetainingWallKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::RetainingWall> for RetainingWallKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::RetainingWall) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `Slope` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlopeKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::Slope> for SlopeKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::Slope) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `UpliftCase` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UpliftCaseKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::UpliftCase> for UpliftCaseKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::UpliftCase) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `Anchor` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnchorKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::Anchor> for AnchorKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::Anchor) -> String {
        row.id.clone()
    }
}
/// 🔑️ Key extractor of the foreign `EmbeddedWall` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmbeddedWallKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::EmbeddedWall> for EmbeddedWallKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::EmbeddedWall) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `retaining_walls` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997RetainingWallsPatch of semio_s_artifact_norm_en1997_model::RetainingWall { set { height: f64, embedment: f64, base_width: f64, stem_thickness: f64, backfill_phi_deg: f64, backfill_gamma: f64, wall_friction_deg: f64, earth_pressure_mode: semio_s_artifact_norm_en1997_model::EarthPressureMode, wall_movement: semio_s_artifact_norm_en1997_model::WallMovement, ocr: f64, concrete_gamma: f64, surcharge: f64, vertical_permanent: f64, horizontal_permanent: f64, seismic_kh: f64, seismic_kv: f64, reinforcement_spacing: f64, reinforcement_width: f64, reinforcement_friction: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `retaining_walls` list (rows keyed by `id`).
    pub En1997RetainingWallsRows { removal: En1997RetainingWallsRemoved, insertion: En1997RetainingWallsInserted, relocation: En1997RetainingWallsMoved, modification: En1997RetainingWallsModified, row: semio_s_artifact_norm_en1997_model::RetainingWall, patch: En1997RetainingWallsPatch, list: Vec<semio_s_artifact_norm_en1997_model::RetainingWall>, key: String = by RetainingWallKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `slopes` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997SlopesPatch of semio_s_artifact_norm_en1997_model::Slope { set { angle_deg: f64, height: f64, length: f64, governing_layer_id: String, circle_centre_x: f64, circle_centre_z: f64, circle_radius: f64, width: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `slopes` list (rows keyed by `id`).
    pub En1997SlopesRows { removal: En1997SlopesRemoved, insertion: En1997SlopesInserted, relocation: En1997SlopesMoved, modification: En1997SlopesModified, row: semio_s_artifact_norm_en1997_model::Slope, patch: En1997SlopesPatch, list: Vec<semio_s_artifact_norm_en1997_model::Slope>, key: String = by SlopeKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `uplift_cases` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997UpliftCasesPatch of semio_s_artifact_norm_en1997_model::UpliftCase { set { permanent_stabilizing: f64, permanent_destabilizing: f64, variable_destabilizing: f64, pore_pressure: f64, total_stress: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `uplift_cases` list (rows keyed by `id`).
    pub En1997UpliftCasesRows { removal: En1997UpliftCasesRemoved, insertion: En1997UpliftCasesInserted, relocation: En1997UpliftCasesMoved, modification: En1997UpliftCasesModified, row: semio_s_artifact_norm_en1997_model::UpliftCase, patch: En1997UpliftCasesPatch, list: Vec<semio_s_artifact_norm_en1997_model::UpliftCase>, key: String = by UpliftCaseKey }
}
/// 🔑️ Key extractor of the foreign `AnchorTest` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnchorTestKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::AnchorTest> for AnchorTestKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::AnchorTest) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `tests` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997AnchorsTestsPatch of semio_s_artifact_norm_en1997_model::AnchorTest { set { pull_out_resistance: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `tests` list (rows keyed by `id`).
    pub En1997AnchorsTestsRows { removal: En1997AnchorsTestsRemoved, insertion: En1997AnchorsTestsInserted, relocation: En1997AnchorsTestsMoved, modification: En1997AnchorsTestsModified, row: semio_s_artifact_norm_en1997_model::AnchorTest, patch: En1997AnchorsTestsPatch, list: Vec<semio_s_artifact_norm_en1997_model::AnchorTest>, key: String = by AnchorTestKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `anchors` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997AnchorsPatch of semio_s_artifact_norm_en1997_model::Anchor { set { wall_id: String, tendon: semio_s_artifact_norm_en1997_model::TendonType, head_depth: f64, inclination_deg: f64, free_length: f64, fixed_length: f64, fixed_diameter: f64, bond_stress: f64, design_force: f64, tendon_yield_force: f64, min_free_length: f64, test_factor: f64 } nest { tests: En1997AnchorsTestsRows } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `anchors` list (rows keyed by `id`).
    pub En1997AnchorsRows { removal: En1997AnchorsRemoved, insertion: En1997AnchorsInserted, relocation: En1997AnchorsMoved, modification: En1997AnchorsModified, row: semio_s_artifact_norm_en1997_model::Anchor, patch: En1997AnchorsPatch, list: Vec<semio_s_artifact_norm_en1997_model::Anchor>, key: String = by AnchorKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `embedded_walls` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997EmbeddedWallsPatch of semio_s_artifact_norm_en1997_model::EmbeddedWall { set { kind: semio_s_artifact_norm_en1997_model::EmbeddedWallKind, retained_height: f64, embedment: f64, prop_depth: f64, thickness: f64, backfill_gamma: f64, phi_deg: f64, delta_active_deg: f64, delta_passive_deg: f64, surcharge: f64, undrained_strength: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `embedded_walls` list (rows keyed by `id`).
    pub En1997EmbeddedWallsRows { removal: En1997EmbeddedWallsRemoved, insertion: En1997EmbeddedWallsInserted, relocation: En1997EmbeddedWallsMoved, modification: En1997EmbeddedWallsModified, row: semio_s_artifact_norm_en1997_model::EmbeddedWall, patch: En1997EmbeddedWallsPatch, list: Vec<semio_s_artifact_norm_en1997_model::EmbeddedWall>, key: String = by EmbeddedWallKey }
}
