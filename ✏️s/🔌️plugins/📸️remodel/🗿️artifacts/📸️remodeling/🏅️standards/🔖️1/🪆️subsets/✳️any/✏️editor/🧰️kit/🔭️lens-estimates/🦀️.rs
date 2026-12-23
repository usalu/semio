//! 🔭️ What a reconstruction learned about the lenses it refined (the `lens-estimates` asset, schema beside this file),
//! and the calibration "Calibrate cameras" writes from it.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_asset, remodeling_asset_dimensions, CameraCalibration, MediaStream, RemodelingSnapshot};

pub const LENS_ESTIMATES_ASSET_ID: &str = "lens-estimates";
pub const LENS_ESTIMATES_MIME: &str = "application/json";

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct LensEstimates {
    pub lenses: Vec<StreamLensEstimate>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct StreamLensEstimate {
    pub stream_id: String,
    /// 📐️ Width and height of the raster the pixel values refer to.
    pub extent: [u32; 2],
    pub focal: [f64; 2],
    pub principal: [f64; 2],
    pub focal_sigma: f64,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub radial: Option<RadialEstimate>,
    pub rms_px: f64,
    pub cameras: u32,
    pub observations: u32,
}

/// 🫧️ The refined radial coefficients `k1`, `k2` and their one-sigma.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct RadialEstimate {
    pub coefficients: [f64; 2],
    pub sigma: [f64; 2],
}

/// 🎥️ The calibration a stream reads: the camera it names, else one carrying its own id.
pub fn stream_camera_id(stream: &MediaStream) -> &str {
    stream.camera_id.as_deref().unwrap_or(&stream.id)
}

impl StreamLensEstimate {
    /// 📏️ This estimate on a raster of `width` by `height`.
    pub fn on_raster(&self, width: u32, height: u32) -> Self {
        let sx = f64::from(width) / f64::from(self.extent[0].max(1));
        let sy = f64::from(height) / f64::from(self.extent[1].max(1));
        Self { extent: [width, height], focal: [self.focal[0] * sx, self.focal[1] * sy], principal: [(self.principal[0] + 0.5) * sx - 0.5, (self.principal[1] + 0.5) * sy - 0.5], focal_sigma: self.focal_sigma * sx, rms_px: self.rms_px * sx, ..self.clone() }
    }

    /// 🎯️ The calibration this estimate gives the camera `held`; tangential and sixth-order terms and a fisheye
    /// lens's coefficients are kept.
    pub fn calibration(&self, id: &str, held: Option<&CameraCalibration>) -> CameraCalibration {
        let held_model = held.map(|camera| camera.model.as_str());
        let mut distortion = held.map_or([0.0; 5], |camera| camera.distortion);
        let model = match self.radial.filter(|_| held_model != Some("fisheye")) {
            Some(radial) => {
                distortion[0] = radial.coefficients[0] as f32;
                distortion[1] = radial.coefficients[1] as f32;
                "brownConrady"
            }
            None => held_model.unwrap_or("pinhole"),
        };
        CameraCalibration {
            id: id.to_string(),
            label: held.map_or_else(|| id.to_string(), |camera| camera.label.clone()),
            model: model.into(),
            fx: self.focal[0],
            fy: self.focal[1],
            cx: self.principal[0],
            cy: self.principal[1],
            skew: held.map_or(0.0, |camera| camera.skew),
            distortion,
            rms_reprojection_px: Some(self.rms_px as f32),
            locked: false,
        }
    }
}

/// 🔭️ The stored estimates of the document's streams, each on the raster of its stream's stored frames.
pub fn lens_estimates(scene: &RemodelingSnapshot) -> Vec<StreamLensEstimate> {
    let decoded = remodeling_asset(scene, LENS_ESTIMATES_ASSET_ID)
        .and_then(|asset| base64_codec::base64_standard_decode(asset.data.as_bytes()).ok())
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|text| semio_framework_pack_json::from_json_str::<LensEstimates>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok())
        .unwrap_or_default();
    decoded
        .lenses
        .into_iter()
        .filter_map(|lens| {
            let stream = scene.streams.iter().find(|stream| stream.id == lens.stream_id)?;
            let (width, height) = stream.frames.first().and_then(|frame| remodeling_asset_dimensions(scene, &frame.asset_id)).unwrap_or((lens.extent[0], lens.extent[1]));
            Some(lens.on_raster(width, height))
        })
        .collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
