//! 🔎️ Remodeling play app — what the Frames window shows beside the pictures themselves: the depth or confidence picture
//! of the cursored frame, or two pictures side by side with lines between their correspondences. The views and their
//! controls are the ones the viewer shows.

use crate::editor::remodeling::modes::capture::windows::frames::{config::RemodelingFrameCursor, cursored_frame};
use crate::editor::remodeling::modes::model::windows::model::options::point_colours::choice;
use crate::editor::remodeling::transient::RemodelingTransient;
use semio_plugin::{Locale, UiAssemblyResult};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::REMODELING_PLAY_APP_ID;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::inspection::{DepthFrame, Inspected, InspectionControls};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

/// 🔎️ What the Frames window shows for the chosen picture kind; `None` for a document without sparse points.
pub fn inspection(scene: &RemodelingSnapshot, cursor: &RemodelingFrameCursor, chosen: &RemodelingTransient, locale: Locale) -> UiAssemblyResult<Option<Inspected>> {
    if scene.results.sparse.is_none() {
        return Ok(None);
    }
    let at = cursored_frame(scene, cursor).map(|(stream, index)| (stream.id.as_str(), index));
    InspectionControls { controller: REMODELING_PLAY_APP_ID, prefix: "remodeling-frames", locale }.pictures(scene, &choice(chosen), ("Picture", "Foto"), DepthFrame::Cursor(at)).map(Some)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
