//! 🔭️ Camera, fit, grid and ruler commands of one Canvas window: local window configuration only, never a document mutation.
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::config::{DrawingCanvasWindowConfig, DRAWING_GRID_SPACING_RANGE};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};

/// 🎚️ Applies one view command to the window configuration; `false` leaves the window untouched.
pub fn apply(config: &mut DrawingCanvasWindowConfig, command: &str, pressed: Option<bool>, value: Option<f64>, has_selection: bool) -> Result<bool, Fault> {
    if let Some(zoom) = semio_s_artifact_draw_drawing_geometry::view::drawing_zoom(config.viewport.zoom, command) {
        config.viewport.zoom = zoom;
        config.framed = true;
        return Ok(true);
    }
    match command {
        "fitArtboard" | "fitDrawing" | "fitSelection" => {
            if command == "fitSelection" && !has_selection { return Ok(false); }
            config.fit_scope = match command { "fitArtboard" => "artboard", "fitDrawing" => "drawing", _ => "selection" }.into();
            config.fit_sequence = config.fit_sequence.wrapping_add(1);
            config.framed = false;
        }
        "setGridVisible" => config.grid_visible = pressed.unwrap_or(!config.grid_visible),
        "setRulersVisible" => config.rulers_visible = pressed.unwrap_or(!config.rulers_visible),
        "setGridSpacing" => config.grid_spacing = value.filter(|spacing| DRAWING_GRID_SPACING_RANGE.contains(spacing)).ok_or_else(|| Fault::from("drawing.input.grid-spacing"))?,
        _ => return Ok(false),
    }
    Ok(true)
}

macro_rules! view_command {
    ($module:ident,$name:ident,$keyword:literal $(,$field:ident:$kind:ty)?) => {
        pub mod $module {
            use super::*;
            #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = $keyword)]
            pub struct $name { $(#[value(default, skip_serializing_if = "Option::is_none")] pub $field: $kind)? }
            pub fn handle(_payload: &$name, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
                Ok(Emit::default())
            }
        }
    };
}
view_command!(zoom_in, ZoomIn, "zoom-in");
view_command!(zoom_out, ZoomOut, "zoom-out");
view_command!(zoom_actual, ZoomActual, "zoom-actual");
view_command!(fit_artboard, FitArtboard, "fit-artboard");
view_command!(fit_drawing, FitDrawing, "fit-drawing");
view_command!(fit_selection, FitSelection, "fit-selection");
view_command!(set_grid_visible, SetGridVisible, "grid-visible", pressed: Option<bool>);
view_command!(set_rulers_visible, SetRulersVisible, "rulers-visible", pressed: Option<bool>);

pub mod set_grid_spacing {
    use super::*;
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "grid-spacing")]
    pub struct SetGridSpacing { pub value: f64 }
    pub fn handle(_payload: &SetGridSpacing, _doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
