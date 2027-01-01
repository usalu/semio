//! 📷️ Remodeling play app — the Model window's recovered camera controls: previous, next and view from the camera.

use crate::editor::remodeling::modes::model::windows::model::config::RemodelingModelView;
use semio_plugin::WindowMeasure;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::remodeling_window_action;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use semio_ui_locale::LabelText;

//#region 🔖️Measure
/// 🎚️ The group of camera toggles; the view toggle stays pressed while the window looks through the camera.
pub fn measure(view: &RemodelingModelView, labels: &RemodelingLabels) -> WindowMeasure {
    let toggle = |id: &str, icon: &str, label: LabelText, pressed: bool, action: &str| WindowMeasure::Toggle {
        id: format!("remodeling-measure-camera-{id}"),
        icon_id: icon.into(),
        label: Some(label.into()),
        pressed,
        text: None,
        on_change: remodeling_window_action(action, None),
    };
    WindowMeasure::Group {
        id: "remodeling-measure-cameras".into(),
        label: labels.layer_cameras.into(),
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
            WindowMeasure::Action { id: "remodeling-measure-camera-previous".into(), icon_id: "chevron-left".into(), label: labels.camera_previous.into(), on_activate: remodeling_window_action("previousCamera", None) },
            WindowMeasure::Action { id: "remodeling-measure-camera-next".into(), icon_id: "chevron-right".into(), label: labels.camera_next.into(), on_activate: remodeling_window_action("nextCamera", None) },
            toggle("view", "eye", labels.camera_view, view.viewing, "viewCamera"),
        ],
    }
}
//#endregion 🔖️Measure
