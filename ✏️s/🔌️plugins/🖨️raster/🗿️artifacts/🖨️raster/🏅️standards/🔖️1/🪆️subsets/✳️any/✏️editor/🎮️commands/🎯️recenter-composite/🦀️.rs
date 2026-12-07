//! 🎯️ The Navigator request to reposition one Composite window.
use crate::{RasterConfig,RasterConfigMutation,RasterSnapshot,RasterMutation};
use crate::modes::edit::windows::composite::config::RasterCompositeWindowConfigSet;
use semio_plugin::{ArtifactView,ConfigView,Emit,Fault};

#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
#[dsl(keyword="recenter-composite")]
pub struct RecenterComposite { pub target_window_id:String, pub x:f64, pub y:f64 }

/// ✅️ Recenter coordinates must be finite.
pub fn valid(x:f64,y:f64)->bool { x.is_finite() && y.is_finite() }

/// 📍️ Produces the position-only update for the addressed Composite window.
pub fn recenter_patch(x:f64,y:f64)->Result<RasterCompositeWindowConfigSet,Fault> {
    if !valid(x,y) { return Err(Fault::from("raster.recenter-invalid")); }
    let patch = RasterCompositeWindowConfigSet {
        x: Some(x), y: Some(y), camera_initialized: Some(true), ..Default::default()
    };
    if !patch.camera_is_valid() { return Err(Fault::from("raster-camera-invalid")); }
    Ok(patch)
}

/// 🪟️ The retained reducer publishes against the target Composite window.
pub fn handle(payload:&RecenterComposite,_doc:&ArtifactView<'_,RasterSnapshot>,_cfg:&ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {
    if !valid(payload.x,payload.y) { return Err(Fault::from("raster.recenter-invalid")); }
    Err(Fault::from("raster-recenter-requires-retained-work"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn recenter_preserves_zoom_and_window_settings() {
        let mut config=crate::modes::edit::windows::composite::config::RasterCompositeWindowConfig::default();
        config.viewport.zoom=2.0; config.selection_merge="add".into(); config.viewport_width=320.0; config.viewport_height=240.0;
        use semio_plugin::WindowConfigApplyMutation;
        use crate::modes::edit::windows::composite::config::RasterCompositeWindowConfigMutation;
        let patch = super::recenter_patch(12.5,-8.25).unwrap();
        let _inverse = RasterCompositeWindowConfigMutation::Set(patch).exchange(&mut config).unwrap();
        assert_eq!((config.viewport.x,config.viewport.y,config.viewport.zoom),(12.5,-8.25,2.0));
        assert_eq!((config.selection_merge.as_str(),config.viewport_width,config.viewport_height,config.camera_initialized),("add",320.0,240.0,true));
    }

    #[test]
    fn finite_coordinates_follow_fixture() {
        let fixture: serde_json::Value=serde_json::from_str(include_str!("fixture.json")).unwrap();
        for point in fixture["valid"].as_array().unwrap() { assert!(super::valid(point[0].as_f64().unwrap(),point[1].as_f64().unwrap())); }
        assert!(!super::valid(f64::NAN,0.0));
        assert!(!super::valid(0.0,f64::INFINITY));
    }
}
