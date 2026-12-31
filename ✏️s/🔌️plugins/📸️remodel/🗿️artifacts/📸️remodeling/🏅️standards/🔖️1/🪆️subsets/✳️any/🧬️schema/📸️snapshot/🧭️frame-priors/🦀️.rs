//! 🧭️ What a capture states about single frames: file name, time, camera pose, position fix, depth and mask. See [`super`].

use semio_framework_value_derive::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

//#region 🔖️Domain
/// 🎯️ A camera pose given with the capture, camera-to-world: `position` is the camera centre, `rotation_wxyz` turns the camera
/// axes (x right, y down, z forward, as in [COLMAP](https://colmap.github.io/format.html)) into the world frame of the source
/// file. A fixed part is kept by the reconstruction, a free one is refined within its accuracy.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct CameraPose {
    #[dsl(coord)]
    pub position: [f64; 3],
    pub rotation_wxyz: Option<[f64; 4]>,
    pub position_fixed: bool,
    pub rotation_fixed: bool,
    pub position_sigma_m: Option<f64>,
    pub rotation_sigma_deg: Option<f64>,
}

/// 🛰️ A WGS 84 position and camera heading read from the picture or video; heading is clockwise from north, pitch above the horizon.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct GeoFix {
    pub latitude_deg: f64,
    pub longitude_deg: f64,
    pub altitude_m: Option<f64>,
    pub horizontal_sigma_m: Option<f64>,
    pub vertical_sigma_m: Option<f64>,
    pub yaw_deg: Option<f64>,
    pub pitch_deg: Option<f64>,
    pub roll_deg: Option<f64>,
}

/// 🥽️ Depth along the optical axis as a 16-bit gray PNG asset: metres = value × `metres_per_unit`, 0 = unknown. The raster
/// covers the field of view of the picture at any resolution. `confidence_asset_id` names an 8-bit gray PNG of the same size.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct DepthReference {
    pub asset_id: String,
    pub width: u32,
    pub height: u32,
    pub metres_per_unit: f64,
    pub confidence_asset_id: Option<String>,
}

/// 🎭️ An 8-bit gray PNG asset over the field of view of the picture: 0 = ignore, anything else = use.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct MaskReference {
    pub asset_id: String,
    pub width: u32,
    pub height: u32,
}

/// 🗂️ Everything a capture states about the frame that shows `asset_id`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[serde(rename_all = "camelCase", default)]
pub struct FramePrior {
    pub asset_id: String,
    pub file_name: String,
    /// ⏱️ Unix milliseconds.
    pub captured_at_ms: Option<f64>,
    #[dsl(block)]
    pub pose: Option<CameraPose>,
    #[dsl(block)]
    pub geo: Option<GeoFix>,
    #[dsl(block)]
    pub depth: Option<DepthReference>,
    #[dsl(block)]
    pub mask: Option<MaskReference>,
}

impl FramePrior {
    /// 🔗️ Every asset id the record names: its frame, then depth, depth confidence and mask.
    pub fn referenced_assets(&self) -> impl Iterator<Item = &String> {
        let depth = self.depth.iter().flat_map(|depth| std::iter::once(&depth.asset_id).chain(depth.confidence_asset_id.iter()));
        std::iter::once(&self.asset_id).chain(depth).chain(self.mask.iter().map(|mask| &mask.asset_id))
    }
}
//#endregion 🔖️Domain
