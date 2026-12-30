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
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[derive(Clone, Debug, Default, PartialEq, protocol::list_delta::__value_derive::ToValue, protocol::list_delta::__value_derive::FromValue, protocol::list_delta::__value_derive::RetireOwned, protocol::list_delta::__dsl_record_derive::DslRecord)]
#[value(rename_all = "camelCase", default)]
/// 🩹️ Sparse patch of the `retaining_walls` row addressed by its key (typed leaves; nested rows through `nest` lanes), with explicit clearing of optional values.
pub struct En1997RetainingWallsPatch {
    pub height: Option<f64>,
    pub embedment: Option<f64>,
    pub base_width: Option<f64>,
    pub stem_thickness: Option<f64>,
    pub backfill_phi_deg: Option<f64>,
    pub backfill_gamma: Option<f64>,
    pub wall_friction_deg: Option<f64>,
    pub earth_pressure_mode: Option<semio_s_artifact_norm_en1997_model::EarthPressureMode>,
    pub wall_movement: Option<semio_s_artifact_norm_en1997_model::WallMovement>,
    pub ocr: Option<f64>,
    pub concrete_gamma: Option<f64>,
    pub surcharge: Option<f64>,
    pub vertical_permanent: Option<f64>,
    pub horizontal_permanent: Option<f64>,
    pub seismic_kh: Option<f64>,
    pub seismic_kv: Option<f64>,
    pub reinforcement_spacing: Option<f64>,
    pub reinforcement_width: Option<f64>,
    pub reinforcement_friction: Option<f64>,
    pub backfill_slope_deg: Option<f64>,
    pub clear_backfill_slope_deg: Option<bool>,
    pub back_batter_deg: Option<f64>,
    pub clear_back_batter_deg: Option<bool>,
    pub base_friction_deg: Option<f64>,
    pub clear_base_friction_deg: Option<bool>,
    pub backfill_saturated_gamma: Option<f64>,
    pub clear_backfill_saturated_gamma: Option<bool>,
    pub weight_arm: Option<f64>,
    pub clear_weight_arm: Option<bool>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_en1997_model::RetainingWall> for En1997RetainingWallsPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_en1997_model::RetainingWall, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.height { row.height = value.clone(); }
        if let Some(value) = &self.embedment { row.embedment = value.clone(); }
        if let Some(value) = &self.base_width { row.base_width = value.clone(); }
        if let Some(value) = &self.stem_thickness { row.stem_thickness = value.clone(); }
        if let Some(value) = &self.backfill_phi_deg { row.backfill_phi_deg = value.clone(); }
        if let Some(value) = &self.backfill_gamma { row.backfill_gamma = value.clone(); }
        if let Some(value) = &self.wall_friction_deg { row.wall_friction_deg = value.clone(); }
        if let Some(value) = &self.earth_pressure_mode { row.earth_pressure_mode = value.clone(); }
        if let Some(value) = &self.wall_movement { row.wall_movement = value.clone(); }
        if let Some(value) = &self.ocr { row.ocr = value.clone(); }
        if let Some(value) = &self.concrete_gamma { row.concrete_gamma = value.clone(); }
        if let Some(value) = &self.surcharge { row.surcharge = value.clone(); }
        if let Some(value) = &self.vertical_permanent { row.vertical_permanent = value.clone(); }
        if let Some(value) = &self.horizontal_permanent { row.horizontal_permanent = value.clone(); }
        if let Some(value) = &self.seismic_kh { row.seismic_kh = value.clone(); }
        if let Some(value) = &self.seismic_kv { row.seismic_kv = value.clone(); }
        if let Some(value) = &self.reinforcement_spacing { row.reinforcement_spacing = value.clone(); }
        if let Some(value) = &self.reinforcement_width { row.reinforcement_width = value.clone(); }
        if let Some(value) = &self.reinforcement_friction { row.reinforcement_friction = value.clone(); }
        if self.clear_backfill_slope_deg == Some(true) { row.backfill_slope_deg = None; } else if self.backfill_slope_deg.is_some() { row.backfill_slope_deg = self.backfill_slope_deg; }
        if self.clear_back_batter_deg == Some(true) { row.back_batter_deg = None; } else if self.back_batter_deg.is_some() { row.back_batter_deg = self.back_batter_deg; }
        if self.clear_base_friction_deg == Some(true) { row.base_friction_deg = None; } else if self.base_friction_deg.is_some() { row.base_friction_deg = self.base_friction_deg; }
        if self.clear_backfill_saturated_gamma == Some(true) { row.backfill_saturated_gamma = None; } else if self.backfill_saturated_gamma.is_some() { row.backfill_saturated_gamma = self.backfill_saturated_gamma; }
        if self.clear_weight_arm == Some(true) { row.weight_arm = None; } else if self.weight_arm.is_some() { row.weight_arm = self.weight_arm; }
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        if later.height.is_some() { self.height = later.height; }
        if later.embedment.is_some() { self.embedment = later.embedment; }
        if later.base_width.is_some() { self.base_width = later.base_width; }
        if later.stem_thickness.is_some() { self.stem_thickness = later.stem_thickness; }
        if later.backfill_phi_deg.is_some() { self.backfill_phi_deg = later.backfill_phi_deg; }
        if later.backfill_gamma.is_some() { self.backfill_gamma = later.backfill_gamma; }
        if later.wall_friction_deg.is_some() { self.wall_friction_deg = later.wall_friction_deg; }
        if later.earth_pressure_mode.is_some() { self.earth_pressure_mode = later.earth_pressure_mode; }
        if later.wall_movement.is_some() { self.wall_movement = later.wall_movement; }
        if later.ocr.is_some() { self.ocr = later.ocr; }
        if later.concrete_gamma.is_some() { self.concrete_gamma = later.concrete_gamma; }
        if later.surcharge.is_some() { self.surcharge = later.surcharge; }
        if later.vertical_permanent.is_some() { self.vertical_permanent = later.vertical_permanent; }
        if later.horizontal_permanent.is_some() { self.horizontal_permanent = later.horizontal_permanent; }
        if later.seismic_kh.is_some() { self.seismic_kh = later.seismic_kh; }
        if later.seismic_kv.is_some() { self.seismic_kv = later.seismic_kv; }
        if later.reinforcement_spacing.is_some() { self.reinforcement_spacing = later.reinforcement_spacing; }
        if later.reinforcement_width.is_some() { self.reinforcement_width = later.reinforcement_width; }
        if later.reinforcement_friction.is_some() { self.reinforcement_friction = later.reinforcement_friction; }
        if later.clear_backfill_slope_deg == Some(true) { self.clear_backfill_slope_deg = Some(true); self.backfill_slope_deg = None; } else if later.backfill_slope_deg.is_some() { self.backfill_slope_deg = later.backfill_slope_deg; self.clear_backfill_slope_deg = None; }
        if later.clear_back_batter_deg == Some(true) { self.clear_back_batter_deg = Some(true); self.back_batter_deg = None; } else if later.back_batter_deg.is_some() { self.back_batter_deg = later.back_batter_deg; self.clear_back_batter_deg = None; }
        if later.clear_base_friction_deg == Some(true) { self.clear_base_friction_deg = Some(true); self.base_friction_deg = None; } else if later.base_friction_deg.is_some() { self.base_friction_deg = later.base_friction_deg; self.clear_base_friction_deg = None; }
        if later.clear_backfill_saturated_gamma == Some(true) { self.clear_backfill_saturated_gamma = Some(true); self.backfill_saturated_gamma = None; } else if later.backfill_saturated_gamma.is_some() { self.backfill_saturated_gamma = later.backfill_saturated_gamma; self.clear_backfill_saturated_gamma = None; }
        if later.clear_weight_arm == Some(true) { self.clear_weight_arm = Some(true); self.weight_arm = None; } else if later.weight_arm.is_some() { self.weight_arm = later.weight_arm; self.clear_weight_arm = None; }
    }
    fn inverse(&self, row: &semio_s_artifact_norm_en1997_model::RetainingWall) -> Self {
        Self {
            height: self.height.as_ref().map(|_| row.height.clone()),
            embedment: self.embedment.as_ref().map(|_| row.embedment.clone()),
            base_width: self.base_width.as_ref().map(|_| row.base_width.clone()),
            stem_thickness: self.stem_thickness.as_ref().map(|_| row.stem_thickness.clone()),
            backfill_phi_deg: self.backfill_phi_deg.as_ref().map(|_| row.backfill_phi_deg.clone()),
            backfill_gamma: self.backfill_gamma.as_ref().map(|_| row.backfill_gamma.clone()),
            wall_friction_deg: self.wall_friction_deg.as_ref().map(|_| row.wall_friction_deg.clone()),
            earth_pressure_mode: self.earth_pressure_mode.as_ref().map(|_| row.earth_pressure_mode.clone()),
            wall_movement: self.wall_movement.as_ref().map(|_| row.wall_movement.clone()),
            ocr: self.ocr.as_ref().map(|_| row.ocr.clone()),
            concrete_gamma: self.concrete_gamma.as_ref().map(|_| row.concrete_gamma.clone()),
            surcharge: self.surcharge.as_ref().map(|_| row.surcharge.clone()),
            vertical_permanent: self.vertical_permanent.as_ref().map(|_| row.vertical_permanent.clone()),
            horizontal_permanent: self.horizontal_permanent.as_ref().map(|_| row.horizontal_permanent.clone()),
            seismic_kh: self.seismic_kh.as_ref().map(|_| row.seismic_kh.clone()),
            seismic_kv: self.seismic_kv.as_ref().map(|_| row.seismic_kv.clone()),
            reinforcement_spacing: self.reinforcement_spacing.as_ref().map(|_| row.reinforcement_spacing.clone()),
            reinforcement_width: self.reinforcement_width.as_ref().map(|_| row.reinforcement_width.clone()),
            reinforcement_friction: self.reinforcement_friction.as_ref().map(|_| row.reinforcement_friction.clone()),
            backfill_slope_deg: if self.backfill_slope_deg.is_some() || self.clear_backfill_slope_deg == Some(true) { row.backfill_slope_deg } else { None },
            clear_backfill_slope_deg: ((self.backfill_slope_deg.is_some() || self.clear_backfill_slope_deg == Some(true)) && row.backfill_slope_deg.is_none()).then_some(true),
            back_batter_deg: if self.back_batter_deg.is_some() || self.clear_back_batter_deg == Some(true) { row.back_batter_deg } else { None },
            clear_back_batter_deg: ((self.back_batter_deg.is_some() || self.clear_back_batter_deg == Some(true)) && row.back_batter_deg.is_none()).then_some(true),
            base_friction_deg: if self.base_friction_deg.is_some() || self.clear_base_friction_deg == Some(true) { row.base_friction_deg } else { None },
            clear_base_friction_deg: ((self.base_friction_deg.is_some() || self.clear_base_friction_deg == Some(true)) && row.base_friction_deg.is_none()).then_some(true),
            backfill_saturated_gamma: if self.backfill_saturated_gamma.is_some() || self.clear_backfill_saturated_gamma == Some(true) { row.backfill_saturated_gamma } else { None },
            clear_backfill_saturated_gamma: ((self.backfill_saturated_gamma.is_some() || self.clear_backfill_saturated_gamma == Some(true)) && row.backfill_saturated_gamma.is_none()).then_some(true),
            weight_arm: if self.weight_arm.is_some() || self.clear_weight_arm == Some(true) { row.weight_arm } else { None },
            clear_weight_arm: ((self.weight_arm.is_some() || self.clear_weight_arm == Some(true)) && row.weight_arm.is_none()).then_some(true),
        }
    }
    fn is_empty(&self) -> bool {
        self.height.is_none() && self.embedment.is_none() && self.base_width.is_none() && self.stem_thickness.is_none() && self.backfill_phi_deg.is_none() && self.backfill_gamma.is_none() && self.wall_friction_deg.is_none() && self.earth_pressure_mode.is_none() && self.wall_movement.is_none() && self.ocr.is_none() && self.concrete_gamma.is_none() && self.surcharge.is_none() && self.vertical_permanent.is_none() && self.horizontal_permanent.is_none() && self.seismic_kh.is_none() && self.seismic_kv.is_none() && self.reinforcement_spacing.is_none() && self.reinforcement_width.is_none() && self.reinforcement_friction.is_none() && self.backfill_slope_deg.is_none() && self.clear_backfill_slope_deg != Some(true) && self.back_batter_deg.is_none() && self.clear_back_batter_deg != Some(true) && self.base_friction_deg.is_none() && self.clear_base_friction_deg != Some(true) && self.backfill_saturated_gamma.is_none() && self.clear_backfill_saturated_gamma != Some(true) && self.weight_arm.is_none() && self.clear_weight_arm != Some(true)
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `retaining_walls` list (rows keyed by `id`).
    pub En1997RetainingWallsRows { removal: En1997RetainingWallsRemoved, insertion: En1997RetainingWallsInserted, relocation: En1997RetainingWallsMoved, modification: En1997RetainingWallsModified, row: semio_s_artifact_norm_en1997_model::RetainingWall, patch: En1997RetainingWallsPatch, list: Vec<semio_s_artifact_norm_en1997_model::RetainingWall>, key: String = by RetainingWallKey }
}
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[derive(Clone, Debug, Default, PartialEq, protocol::list_delta::__value_derive::ToValue, protocol::list_delta::__value_derive::FromValue, protocol::list_delta::__value_derive::RetireOwned, protocol::list_delta::__dsl_record_derive::DslRecord)]
#[value(rename_all = "camelCase", default)]
/// 🩹️ Sparse patch of the `slopes` row addressed by its key (typed leaves; nested rows through `nest` lanes), with explicit clearing of optional values.
pub struct En1997SlopesPatch {
    pub angle_deg: Option<f64>,
    pub height: Option<f64>,
    pub length: Option<f64>,
    pub governing_layer_id: Option<String>,
    pub circle_centre_x: Option<f64>,
    pub circle_centre_z: Option<f64>,
    pub circle_radius: Option<f64>,
    pub width: Option<f64>,
    pub crest_load: Option<f64>,
    pub clear_crest_load: Option<bool>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_en1997_model::Slope> for En1997SlopesPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_en1997_model::Slope, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.angle_deg { row.angle_deg = value.clone(); }
        if let Some(value) = &self.height { row.height = value.clone(); }
        if let Some(value) = &self.length { row.length = value.clone(); }
        if let Some(value) = &self.governing_layer_id { row.governing_layer_id = value.clone(); }
        if let Some(value) = &self.circle_centre_x { row.circle_centre_x = value.clone(); }
        if let Some(value) = &self.circle_centre_z { row.circle_centre_z = value.clone(); }
        if let Some(value) = &self.circle_radius { row.circle_radius = value.clone(); }
        if let Some(value) = &self.width { row.width = value.clone(); }
        if self.clear_crest_load == Some(true) { row.crest_load = None; } else if self.crest_load.is_some() { row.crest_load = self.crest_load; }
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        if later.angle_deg.is_some() { self.angle_deg = later.angle_deg; }
        if later.height.is_some() { self.height = later.height; }
        if later.length.is_some() { self.length = later.length; }
        if later.governing_layer_id.is_some() { self.governing_layer_id = later.governing_layer_id; }
        if later.circle_centre_x.is_some() { self.circle_centre_x = later.circle_centre_x; }
        if later.circle_centre_z.is_some() { self.circle_centre_z = later.circle_centre_z; }
        if later.circle_radius.is_some() { self.circle_radius = later.circle_radius; }
        if later.width.is_some() { self.width = later.width; }
        if later.clear_crest_load == Some(true) { self.clear_crest_load = Some(true); self.crest_load = None; } else if later.crest_load.is_some() { self.crest_load = later.crest_load; self.clear_crest_load = None; }
    }
    fn inverse(&self, row: &semio_s_artifact_norm_en1997_model::Slope) -> Self {
        Self {
            angle_deg: self.angle_deg.as_ref().map(|_| row.angle_deg.clone()),
            height: self.height.as_ref().map(|_| row.height.clone()),
            length: self.length.as_ref().map(|_| row.length.clone()),
            governing_layer_id: self.governing_layer_id.as_ref().map(|_| row.governing_layer_id.clone()),
            circle_centre_x: self.circle_centre_x.as_ref().map(|_| row.circle_centre_x.clone()),
            circle_centre_z: self.circle_centre_z.as_ref().map(|_| row.circle_centre_z.clone()),
            circle_radius: self.circle_radius.as_ref().map(|_| row.circle_radius.clone()),
            width: self.width.as_ref().map(|_| row.width.clone()),
            crest_load: if self.crest_load.is_some() || self.clear_crest_load == Some(true) { row.crest_load } else { None },
            clear_crest_load: ((self.crest_load.is_some() || self.clear_crest_load == Some(true)) && row.crest_load.is_none()).then_some(true),
        }
    }
    fn is_empty(&self) -> bool {
        self.angle_deg.is_none() && self.height.is_none() && self.length.is_none() && self.governing_layer_id.is_none() && self.circle_centre_x.is_none() && self.circle_centre_z.is_none() && self.circle_radius.is_none() && self.width.is_none() && self.crest_load.is_none() && self.clear_crest_load != Some(true)
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `slopes` list (rows keyed by `id`).
    pub En1997SlopesRows { removal: En1997SlopesRemoved, insertion: En1997SlopesInserted, relocation: En1997SlopesMoved, modification: En1997SlopesModified, row: semio_s_artifact_norm_en1997_model::Slope, patch: En1997SlopesPatch, list: Vec<semio_s_artifact_norm_en1997_model::Slope>, key: String = by SlopeKey }
}
/// 🔑️ Key extractor of the foreign `UpliftVariableAction` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UpliftVariableActionKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1997_model::UpliftVariableAction> for UpliftVariableActionKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1997_model::UpliftVariableAction) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `variable_actions` row addressed by its key.
    pub En1997UpliftCasesVariableActionsPatch of semio_s_artifact_norm_en1997_model::UpliftVariableAction { set { category: semio_s_artifact_norm_en1997_model::VariableActionCategory, destabilizing: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `variable_actions` list (rows keyed by `id`).
    pub En1997UpliftCasesVariableActionsRows { removal: En1997UpliftCasesVariableActionsRemoved, insertion: En1997UpliftCasesVariableActionsInserted, relocation: En1997UpliftCasesVariableActionsMoved, modification: En1997UpliftCasesVariableActionsModified, row: semio_s_artifact_norm_en1997_model::UpliftVariableAction, patch: En1997UpliftCasesVariableActionsPatch, list: Vec<semio_s_artifact_norm_en1997_model::UpliftVariableAction>, key: String = by UpliftVariableActionKey }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
    /// 🩹️ Sparse patch of the `uplift_cases` row addressed by its key (typed leaves; nested rows through `nest` lanes).
    pub En1997UpliftCasesPatch of semio_s_artifact_norm_en1997_model::UpliftCase { set { permanent_stabilizing: f64, permanent_destabilizing: f64, pore_pressure: f64, total_stress: f64 } nest { variable_actions: En1997UpliftCasesVariableActionsRows } }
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
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[derive(Clone, Debug, Default, PartialEq, protocol::list_delta::__value_derive::ToValue, protocol::list_delta::__value_derive::FromValue, protocol::list_delta::__value_derive::RetireOwned, protocol::list_delta::__dsl_record_derive::DslRecord)]
#[value(rename_all = "camelCase", default)]
/// 🩹️ Sparse patch of the `anchors` row addressed by its key (typed leaves; nested rows through `nest` lanes), with explicit clearing of optional values.
pub struct En1997AnchorsPatch {
    pub wall_id: Option<String>,
    pub tendon: Option<semio_s_artifact_norm_en1997_model::TendonType>,
    pub head_depth: Option<f64>,
    pub inclination_deg: Option<f64>,
    pub free_length: Option<f64>,
    pub fixed_length: Option<f64>,
    pub fixed_diameter: Option<f64>,
    pub bond_stress: Option<f64>,
    pub design_force: Option<f64>,
    pub tendon_yield_force: Option<f64>,
    pub min_free_length: Option<f64>,
    pub test_factor: Option<f64>,
    pub tests: En1997AnchorsTestsRows,
    pub spacing: Option<f64>,
    pub clear_spacing: Option<bool>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_en1997_model::Anchor> for En1997AnchorsPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_en1997_model::Anchor, capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.wall_id { row.wall_id = value.clone(); }
        if let Some(value) = &self.tendon { row.tendon = value.clone(); }
        if let Some(value) = &self.head_depth { row.head_depth = value.clone(); }
        if let Some(value) = &self.inclination_deg { row.inclination_deg = value.clone(); }
        if let Some(value) = &self.free_length { row.free_length = value.clone(); }
        if let Some(value) = &self.fixed_length { row.fixed_length = value.clone(); }
        if let Some(value) = &self.fixed_diameter { row.fixed_diameter = value.clone(); }
        if let Some(value) = &self.bond_stress { row.bond_stress = value.clone(); }
        if let Some(value) = &self.design_force { row.design_force = value.clone(); }
        if let Some(value) = &self.tendon_yield_force { row.tendon_yield_force = value.clone(); }
        if let Some(value) = &self.min_free_length { row.min_free_length = value.clone(); }
        if let Some(value) = &self.test_factor { row.test_factor = value.clone(); }
        if self.clear_spacing == Some(true) { row.spacing = None; } else if self.spacing.is_some() { row.spacing = self.spacing; }
        let next = self.tests.commit_onto(&row.tests, capability).map_err(|error| error.under(["tests"]))?;
        En1997AnchorsTestsRows::retire_list(std::mem::replace(&mut row.tests, next));
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        if later.wall_id.is_some() { self.wall_id = later.wall_id; }
        if later.tendon.is_some() { self.tendon = later.tendon; }
        if later.head_depth.is_some() { self.head_depth = later.head_depth; }
        if later.inclination_deg.is_some() { self.inclination_deg = later.inclination_deg; }
        if later.free_length.is_some() { self.free_length = later.free_length; }
        if later.fixed_length.is_some() { self.fixed_length = later.fixed_length; }
        if later.fixed_diameter.is_some() { self.fixed_diameter = later.fixed_diameter; }
        if later.bond_stress.is_some() { self.bond_stress = later.bond_stress; }
        if later.design_force.is_some() { self.design_force = later.design_force; }
        if later.tendon_yield_force.is_some() { self.tendon_yield_force = later.tendon_yield_force; }
        if later.min_free_length.is_some() { self.min_free_length = later.min_free_length; }
        if later.test_factor.is_some() { self.test_factor = later.test_factor; }
        if later.clear_spacing == Some(true) { self.clear_spacing = Some(true); self.spacing = None; } else if later.spacing.is_some() { self.spacing = later.spacing; self.clear_spacing = None; }
        self.tests.absorb(later.tests);
    }
    fn inverse(&self, row: &semio_s_artifact_norm_en1997_model::Anchor) -> Self {
        Self {
            wall_id: self.wall_id.as_ref().map(|_| row.wall_id.clone()),
            tendon: self.tendon.as_ref().map(|_| row.tendon.clone()),
            head_depth: self.head_depth.as_ref().map(|_| row.head_depth.clone()),
            inclination_deg: self.inclination_deg.as_ref().map(|_| row.inclination_deg.clone()),
            free_length: self.free_length.as_ref().map(|_| row.free_length.clone()),
            fixed_length: self.fixed_length.as_ref().map(|_| row.fixed_length.clone()),
            fixed_diameter: self.fixed_diameter.as_ref().map(|_| row.fixed_diameter.clone()),
            bond_stress: self.bond_stress.as_ref().map(|_| row.bond_stress.clone()),
            design_force: self.design_force.as_ref().map(|_| row.design_force.clone()),
            tendon_yield_force: self.tendon_yield_force.as_ref().map(|_| row.tendon_yield_force.clone()),
            min_free_length: self.min_free_length.as_ref().map(|_| row.min_free_length.clone()),
            test_factor: self.test_factor.as_ref().map(|_| row.test_factor.clone()),
            tests: self.tests.inverse(&row.tests),
            spacing: if self.spacing.is_some() || self.clear_spacing == Some(true) { row.spacing } else { None },
            clear_spacing: ((self.spacing.is_some() || self.clear_spacing == Some(true)) && row.spacing.is_none()).then_some(true),
        }
    }
    fn is_empty(&self) -> bool {
        self.wall_id.is_none() && self.tendon.is_none() && self.head_depth.is_none() && self.inclination_deg.is_none() && self.free_length.is_none() && self.fixed_length.is_none() && self.fixed_diameter.is_none() && self.bond_stress.is_none() && self.design_force.is_none() && self.tendon_yield_force.is_none() && self.min_free_length.is_none() && self.test_factor.is_none() && self.tests.is_empty() && self.spacing.is_none() && self.clear_spacing != Some(true)
    }
    fn retire_cold(self) {
        self.tests.retire_cold();
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `anchors` list (rows keyed by `id`).
    pub En1997AnchorsRows { removal: En1997AnchorsRemoved, insertion: En1997AnchorsInserted, relocation: En1997AnchorsMoved, modification: En1997AnchorsModified, row: semio_s_artifact_norm_en1997_model::Anchor, patch: En1997AnchorsPatch, list: Vec<semio_s_artifact_norm_en1997_model::Anchor>, key: String = by AnchorKey }
}
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[derive(Clone, Debug, Default, PartialEq, protocol::list_delta::__value_derive::ToValue, protocol::list_delta::__value_derive::FromValue, protocol::list_delta::__value_derive::RetireOwned, protocol::list_delta::__dsl_record_derive::DslRecord)]
#[value(rename_all = "camelCase", default)]
/// 🩹️ Sparse patch of the `embedded_walls` row addressed by its key (typed leaves; nested rows through `nest` lanes), with explicit clearing of optional values.
pub struct En1997EmbeddedWallsPatch {
    pub kind: Option<semio_s_artifact_norm_en1997_model::EmbeddedWallKind>,
    pub retained_height: Option<f64>,
    pub embedment: Option<f64>,
    pub prop_depth: Option<f64>,
    pub thickness: Option<f64>,
    pub backfill_gamma: Option<f64>,
    pub phi_deg: Option<f64>,
    pub delta_active_deg: Option<f64>,
    pub delta_passive_deg: Option<f64>,
    pub surcharge: Option<f64>,
    pub undrained_strength: Option<f64>,
    pub passive_mobilisation: Option<f64>,
    pub clear_passive_mobilisation: Option<bool>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_en1997_model::EmbeddedWall> for En1997EmbeddedWallsPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_en1997_model::EmbeddedWall, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.kind { row.kind = value.clone(); }
        if let Some(value) = &self.retained_height { row.retained_height = value.clone(); }
        if let Some(value) = &self.embedment { row.embedment = value.clone(); }
        if let Some(value) = &self.prop_depth { row.prop_depth = value.clone(); }
        if let Some(value) = &self.thickness { row.thickness = value.clone(); }
        if let Some(value) = &self.backfill_gamma { row.backfill_gamma = value.clone(); }
        if let Some(value) = &self.phi_deg { row.phi_deg = value.clone(); }
        if let Some(value) = &self.delta_active_deg { row.delta_active_deg = value.clone(); }
        if let Some(value) = &self.delta_passive_deg { row.delta_passive_deg = value.clone(); }
        if let Some(value) = &self.surcharge { row.surcharge = value.clone(); }
        if let Some(value) = &self.undrained_strength { row.undrained_strength = value.clone(); }
        if self.clear_passive_mobilisation == Some(true) { row.passive_mobilisation = None; } else if self.passive_mobilisation.is_some() { row.passive_mobilisation = self.passive_mobilisation; }
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        if later.kind.is_some() { self.kind = later.kind; }
        if later.retained_height.is_some() { self.retained_height = later.retained_height; }
        if later.embedment.is_some() { self.embedment = later.embedment; }
        if later.prop_depth.is_some() { self.prop_depth = later.prop_depth; }
        if later.thickness.is_some() { self.thickness = later.thickness; }
        if later.backfill_gamma.is_some() { self.backfill_gamma = later.backfill_gamma; }
        if later.phi_deg.is_some() { self.phi_deg = later.phi_deg; }
        if later.delta_active_deg.is_some() { self.delta_active_deg = later.delta_active_deg; }
        if later.delta_passive_deg.is_some() { self.delta_passive_deg = later.delta_passive_deg; }
        if later.surcharge.is_some() { self.surcharge = later.surcharge; }
        if later.undrained_strength.is_some() { self.undrained_strength = later.undrained_strength; }
        if later.clear_passive_mobilisation == Some(true) { self.clear_passive_mobilisation = Some(true); self.passive_mobilisation = None; } else if later.passive_mobilisation.is_some() { self.passive_mobilisation = later.passive_mobilisation; self.clear_passive_mobilisation = None; }
    }
    fn inverse(&self, row: &semio_s_artifact_norm_en1997_model::EmbeddedWall) -> Self {
        Self {
            kind: self.kind.as_ref().map(|_| row.kind.clone()),
            retained_height: self.retained_height.as_ref().map(|_| row.retained_height.clone()),
            embedment: self.embedment.as_ref().map(|_| row.embedment.clone()),
            prop_depth: self.prop_depth.as_ref().map(|_| row.prop_depth.clone()),
            thickness: self.thickness.as_ref().map(|_| row.thickness.clone()),
            backfill_gamma: self.backfill_gamma.as_ref().map(|_| row.backfill_gamma.clone()),
            phi_deg: self.phi_deg.as_ref().map(|_| row.phi_deg.clone()),
            delta_active_deg: self.delta_active_deg.as_ref().map(|_| row.delta_active_deg.clone()),
            delta_passive_deg: self.delta_passive_deg.as_ref().map(|_| row.delta_passive_deg.clone()),
            surcharge: self.surcharge.as_ref().map(|_| row.surcharge.clone()),
            undrained_strength: self.undrained_strength.as_ref().map(|_| row.undrained_strength.clone()),
            passive_mobilisation: if self.passive_mobilisation.is_some() || self.clear_passive_mobilisation == Some(true) { row.passive_mobilisation } else { None },
            clear_passive_mobilisation: ((self.passive_mobilisation.is_some() || self.clear_passive_mobilisation == Some(true)) && row.passive_mobilisation.is_none()).then_some(true),
        }
    }
    fn is_empty(&self) -> bool {
        self.kind.is_none() && self.retained_height.is_none() && self.embedment.is_none() && self.prop_depth.is_none() && self.thickness.is_none() && self.backfill_gamma.is_none() && self.phi_deg.is_none() && self.delta_active_deg.is_none() && self.delta_passive_deg.is_none() && self.surcharge.is_none() && self.undrained_strength.is_none() && self.passive_mobilisation.is_none() && self.clear_passive_mobilisation != Some(true)
    }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `embedded_walls` list (rows keyed by `id`).
    pub En1997EmbeddedWallsRows { removal: En1997EmbeddedWallsRemoved, insertion: En1997EmbeddedWallsInserted, relocation: En1997EmbeddedWallsMoved, modification: En1997EmbeddedWallsModified, row: semio_s_artifact_norm_en1997_model::EmbeddedWall, patch: En1997EmbeddedWallsPatch, list: Vec<semio_s_artifact_norm_en1997_model::EmbeddedWall>, key: String = by EmbeddedWallKey }
}
