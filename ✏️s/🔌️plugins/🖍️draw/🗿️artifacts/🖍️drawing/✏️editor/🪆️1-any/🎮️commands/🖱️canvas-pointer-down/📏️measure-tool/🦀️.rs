//! 📏️ The measure tool: a drag between two points reads length, angle, width and height. Nothing enters the document; the
//! line stays in the window until the next press.
use super::*;
use semio_plugin::{Emit, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_geometry::generators::constrain_drag;
use semio_s_artifact_draw_drawing_geometry::measure::span;

/// 📏️ The utility id of the tool.
pub const MEASURE_UTILITY: &str = "measure";

/// 🗣️ `template` with `{length}`, `{angle}`, `{width}` and `{height}` filled in, in document pixels to two places.
pub fn measure_readout(template: &str, from: [f64; 2], to: [f64; 2]) -> String {
    let measured = span(from, to);
    let shown = |value: f64| ((value * 100.0).round() / 100.0).to_string();
    template.replace("{length}", &shown(measured.length)).replace("{angle}", &shown(measured.angle)).replace("{width}", &shown(measured.width)).replace("{height}", &shown(measured.height))
}

/// 📏️ The line to paint: the running drag, else the one the window kept.
pub fn measured(preview: &DrawingGesturePreview, kept: &str) -> Option<[f64; 4]> {
    let context = &preview.context;
    if preview.phase == DrawingGesturePreviewPhase::Shape && context.utility == MEASURE_UTILITY {
        let (start, end) = constrain_drag("shapeLine", context.start, context.cursor, context.constrained, false);
        return Some([start[0], start[1], end[0], end[1]]);
    }
    let values = kept.split(' ').map(str::parse).collect::<Result<Vec<f64>, _>>().ok()?;
    <[f64; 4]>::try_from(values).ok()
}

impl DrawingSession {
    /// 📏️ Ends a measuring drag: a drag of some length is kept and announced, a click clears.
    pub(super) fn release_measure(&mut self, world: [f64; 2], constrained: bool) -> Emit<DrawingMutation, NoConfigMutation> {
        let (start, end) = constrain_drag("shapeLine", self.tool.context().start, world, constrained, false);
        let _ = self.cancel();
        let mut emit = Emit::default();
        if span(start, end).length < self.threshold() {
            self.window_transient.measured.clear();
        } else {
            self.window_transient.measured = format!("{} {} {} {}", start[0], start[1], end[0], end[1]);
            emit.effects.push(Effect::Notify { message: measure_readout(self.labels.measure_readout.as_str(), start, end) });
        }
        emit
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
