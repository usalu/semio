//! 👁️ Canvas window option — colour-vision simulation. Its command lives in `🎮️commands/👁️set-colour-vision`.

use crate::modes::edit::windows::canvas::config::{DrawingCanvasWindowConfig, DRAWING_VISION_MODES};
use crate::DRAWING_EDITOR_APP_ID;
use semio_plugin::{ActionDescriptor, MeasureSelectItem, WindowMeasure};
use semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels;

//#region 🔖️Measure
/// 👁️ The colour vision the window shows its drawing with.
pub fn measure(config: &DrawingCanvasWindowConfig, labels: &DrawingPlayLabels) -> WindowMeasure {
    let names = [labels.vision_none, labels.vision_protan, labels.vision_deutan, labels.vision_tritan, labels.vision_achroma];
    WindowMeasure::Select {
        id: "drawing-play-measures.vision".into(),
        label: Some(labels.colour_vision.as_str().into()),
        value: config.vision.clone(),
        items: DRAWING_VISION_MODES.iter().zip(names).map(|(mode, name)| MeasureSelectItem { id: format!("drawing-play-measures.vision.{mode}"), value: (*mode).into(), label: name.as_str().into() }).collect(),
        on_change: ActionDescriptor { controller_id: DRAWING_EDITOR_APP_ID.into(), action: "setColourVision".into(), args: None },
    }
}
//#endregion 🔖️Measure
