//! 🌀️ What the drawing session does with the curvature tool: one press.

use super::*;

impl DrawingSession {
    /// 🖱️ One curvature press.
    pub(super) fn press_curve_tool(&mut self, pointer: DrawingPointer) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
        let tolerance = self.tolerance();
        self.step(canvas_tool::Event::CurveDown(DrawingCurvePress { pointer, tolerance }))
    }
}
