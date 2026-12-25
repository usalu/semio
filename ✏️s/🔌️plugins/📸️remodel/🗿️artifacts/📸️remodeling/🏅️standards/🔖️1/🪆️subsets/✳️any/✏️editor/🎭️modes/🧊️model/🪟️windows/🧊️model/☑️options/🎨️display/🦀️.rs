//! 🎨️ Remodeling play app — the Model window's display mode select.

use crate::editor::remodeling::modes::model::windows::model::config::RemodelingModelView;
use semio_plugin::{MeasureSelectItem, WindowMeasure};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::remodeling_window_action;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::RemodelingDisplay;

//#region 🔖️Measure
/// 🎚️ The select of solid, wireframe, textured and normal shading, dispatching `setDisplayMode{value}`.
pub fn measure(view: &RemodelingModelView, labels: &RemodelingLabels) -> WindowMeasure {
    let label = |display: RemodelingDisplay| match display {
        RemodelingDisplay::Solid => labels.display_solid.as_str(),
        RemodelingDisplay::Wireframe => labels.display_wireframe.as_str(),
        RemodelingDisplay::Textured => labels.display_textured.as_str(),
        RemodelingDisplay::Normals => labels.display_normals.as_str(),
    };
    WindowMeasure::Select {
        id: "remodeling-measure-display".into(),
        label: Some(labels.display_mode.into()),
        value: view.display().word().into(),
        items: RemodelingDisplay::ALL.into_iter().map(|display| MeasureSelectItem { id: format!("remodeling-measure-display-{}", display.word()), value: display.word().into(), label: label(display).into() }).collect(),
        on_change: remodeling_window_action("setDisplayMode", None),
    }
}
//#endregion 🔖️Measure
