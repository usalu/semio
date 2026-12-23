//! 🫧️ `shell-surfaces` staging of `navbar-footer-and-overlays`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ShellChrome
impl SurfaceState {
    /// ⏳️ Every node graph whose evaluation is unsettled: its host, bounds, whether it runs and how far it got.
    pub fn graph_evaluation_rows(&self) -> Vec<(&str, Rect, bool, usize, usize)> {
        use semio_renderer_wgpu_engine_graph::node_graph::{node_graph_evaluation, GraphEvaluationPhase};
        self.node_graph_states
            .iter()
            .filter_map(|(host_id, surface)| {
                let evaluation = node_graph_evaluation(host_id)?;
                (evaluation.phase != GraphEvaluationPhase::Idle).then(|| (host_id.as_str(), surface.bounds, evaluation.phase == GraphEvaluationPhase::Running, evaluation.done, evaluation.total))
            })
            .collect()
    }

    /// 🫳️ Every node graph that marks values resting on a held control, with the id and name of each marked node.
    pub fn graph_provisional_rows(&self) -> Vec<(&str, Vec<(String, String)>)> {
        self.node_graph_states.iter().map(|(host_id, _)| (host_id.as_str(), semio_renderer_wgpu_engine_graph::node_graph::node_graph_provisional(host_id))).filter(|(_, nodes)| !nodes.is_empty()).collect()
    }

    /// 🏷️ Every node graph with labelled marks: its host and each mark's target, name and label.
    pub fn graph_mark_rows(&self) -> Vec<(&str, Vec<(String, String, String)>)> {
        self.node_graph_states.iter().map(|(host_id, _)| (host_id.as_str(), semio_renderer_wgpu_engine_graph::node_graph::node_graph_mark_names(host_id))).filter(|(_, marks)| !marks.is_empty()).collect()
    }

    /// 🪟️ Records one box of chrome painted this frame on every node graph it lies over.
    pub fn note_node_graph_chrome(&mut self, chrome: Rect) {
        for (host_id, surface) in self.node_graph_states.iter() {
            if let Some(local) = surface_obscured_rect(surface.bounds, chrome) {
                self.node_graph_obscured.entry(host_id.clone()).or_default().push(local);
            }
        }
    }

    /// 🎞️ Advances the view of every node graph against the chrome this frame painted over it.
    pub fn step_node_graph_views(&self, now_ms: f64, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<(), String> {
        for (host_id, surface) in self.node_graph_states.iter() {
            let chrome = self.node_graph_obscured.get(host_id).map(Vec::as_slice).unwrap_or_default();
            semio_renderer_wgpu_engine_graph::node_graph::node_graph_step_view(host_id, &surface.controller_id, chrome, now_ms, input).map_err(|fault| format!("node graph view refused by the action queue: {fault:?}"))?;
        }
        Ok(())
    }

    /// ⏳️🖼️ Each live World3d surface with the compute-status document it published — the one input
    /// both the status pill and the cancel control read.
    pub fn world3d_status_rows(&self) -> Vec<(&str, Rect, Option<&str>)> {
        self.world3d_states.iter().map(|(surface_id, world)| (surface_id.as_str(), world.session.bounds, self.world3d_status.get(surface_id).map(String::as_str))).collect()
    }
}

/// 🛟️ One box of chrome as `[x0, y0, x1, y1]` local to a surface and clipped to it, or `None` where it misses.
pub fn surface_obscured_rect(bounds: Rect, chrome: Rect) -> Option<[f64; 4]> {
    let local = [(chrome.x - bounds.x).max(0.0), (chrome.y - bounds.y).max(0.0), (chrome.x + chrome.w - bounds.x).min(bounds.w), (chrome.y + chrome.h - bounds.y).min(bounds.h)];
    (local[0] < local[2] && local[1] < local[3]).then(|| local.map(f64::from))
}

//#endregion ShellChrome

