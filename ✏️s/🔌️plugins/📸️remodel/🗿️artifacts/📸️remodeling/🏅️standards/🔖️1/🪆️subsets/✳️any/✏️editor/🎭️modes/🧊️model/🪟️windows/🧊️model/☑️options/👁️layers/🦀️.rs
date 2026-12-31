//! 👁️ Remodeling play app — the Model window's `remodeling.layers` toggle group: which point-cloud/mesh
//! layers the 3D scene draws. Supplied per frame from the LIVE config by
//! `ArtifactEditor::window_measures`, never frozen into the manifest (a manifest-frozen snapshot could not
//! reflect a toggle the user just flipped).

use crate::editor::remodeling::modes::model::windows::model::config::RemodelingLayerVisibility;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::remodeling_window_action;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use semio_ui_locale::LabelText;
use semio_plugin::WindowMeasure;

//#region 🔖️Measure
pub fn measure(layers: &RemodelingLayerVisibility, meshed: bool, labels: &RemodelingLabels) -> WindowMeasure {
    let toggle = |id: &str, icon: &str, label: LabelText, pressed: bool, layer: &str| WindowMeasure::Toggle {
        id: format!("remodeling-measure-layer-{id}"),
        icon_id: icon.into(),
        label: Some(label.into()),
        pressed,
        text: None,
        on_change: remodeling_window_action("setLayerVisibility", Some(semio_framework_value::DslValue::object([("layer".to_string(), semio_framework_value::DslValue::String(layer.to_string())), ("visible".to_string(), semio_framework_value::DslValue::Bool(!pressed))]))),
    };
    WindowMeasure::Group {
        id: "remodeling-measure-layers".into(),
        label: labels.layers.into(),
        default_open: Some(true),
        active_utility_id: None,
        value: None,
        min: None,
        max: None,
        step: None,
        ready: None,
        loading: None,
        waiting: None,
        on_change: None,
        children: vec![
            toggle("mesh", "box", labels.layer_mesh, layers.mesh, "mesh"),
            toggle("dense", "cloud", labels.layer_dense, RemodelingLayerVisibility::shown(layers.dense, meshed), "dense"),
            toggle("sparse", "sparkles", labels.layer_sparse, RemodelingLayerVisibility::shown(layers.sparse, meshed), "sparse"),
            toggle("cameras", "camera", labels.layer_cameras, RemodelingLayerVisibility::shown(layers.cameras, meshed), "cameras"),
            toggle("photos", "image", labels.layer_photos, RemodelingLayerVisibility::shown(layers.photos, meshed), "photos"),
            toggle("gcps", "crosshair", labels.layer_gcps, layers.gcps, "gcps"),
            toggle("motion", "activity", labels.layer_motion, layers.motion, "motion"),
        ],
    }
}
//#endregion 🔖️Measure

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
