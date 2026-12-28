//! 🫧️ `shell-surfaces` staging of `keyboard-and-palette`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ShellInput
impl SettleState {
    /// 🫀️ Arms the runtime-owned settle lane — the settle twin of [`Self::owe_refresh`], and the ONE
    /// way a producer says "there is a chain here to converge". Declaring is all a producer may do:
    /// the frame loop is the only caller of [`Self::settle_pump_step`], so nothing converges inside a
    /// boot, a dispatch or a pointer handler any more.
    pub fn owe_settle(&mut self) {
        self.settle_pump.owed = true;
    }
}

impl SurfaceState {
    /// ⏳️ Every live World3d surface whose own published status says its producer is working, with
    /// that status — the one input both halves of a pump step read.
    pub fn live_compute_surfaces(&self) -> impl Iterator<Item = (String, World3dComputeStatus)> + '_ {
        self.world3d_status.iter().filter(|(surface_id, _)| self.world3d_states.contains_key(surface_id.as_str())).filter_map(|(surface_id, json)| {
            let status = world3d_compute_status(Some(json.as_str()));
            status.computing.then(|| (surface_id.clone(), status))
        })
    }

    fn world3d_drop_host<'a>(&self, target: Option<&'a semio_renderer_wgpu_contracts::ScenePointerTarget>, x: f32, y: f32) -> Option<&'a str> {
        let target = target?;
        let state = self.world3d_states.get(&target.host_id)?;
        (target.kind == semio_ui_declaration::ui::SurfaceKind::World3d
            && self.world3d_window_ids.get(&target.host_id) == Some(&target.window_id)
            && state.session.surface_id == target.surface_id
            && state.session.bounds.contains(x, y)).then_some(target.host_id.as_str())
    }

    pub fn graph_drop_surface<'a>(&'a self, target: Option<&'a semio_renderer_wgpu_contracts::ScenePointerTarget>, x: f32, y: f32) -> Option<(&'a str, Rect, &'a str)> {
        let target = target?;
        let surface = self.node_graph_states.get(&target.host_id)?;
        (target.kind == semio_ui_declaration::ui::SurfaceKind::NodeGraph
            && surface.window_id == target.window_id
            && surface.surface_id == target.surface_id
            && surface.bounds.contains(x, y)).then_some((target.host_id.as_str(), surface.bounds, surface.controller_id.as_str()))
    }

    pub fn sync_world3d_catalogue_drop_preview(&mut self, target: Option<&semio_renderer_wgpu_contracts::ScenePointerTarget>, x: f32, y: f32, drag_data: &HashMap<String, String>) {
        let Some((object_kind, mesh_url)) = semio_renderer_wgpu_engine_graph::node_graph::puzzle3d_catalogue_drag_payload(drag_data) else {
            self.clear_world3d_catalogue_drop_previews();
            return;
        };
        let owner = self.world3d_drop_host(target, x, y);
        for (host, state) in self.world3d_states.iter_mut() {
            if Some(host.as_str()) == owner {
                world3d_update_catalogue_drop_preview(&mut state.session, &mut state.camera, &mut state.gumball, &mut state.scene, x, y, &object_kind, mesh_url.as_deref());
            } else {
                world3d_clear_catalogue_drop_preview(&mut state.gumball);
            }
        }
    }

    pub fn clear_world3d_catalogue_drop_previews(&mut self) {
        for state in self.world3d_states.values_mut() {
            world3d_clear_catalogue_drop_preview(&mut state.gumball);
        }
    }

    pub fn world3d_catalogue_drop_action(&self, target: Option<&semio_renderer_wgpu_contracts::ScenePointerTarget>, x: f32, y: f32, drag_data: &HashMap<String, String>) -> Option<ActionDescriptor> {
        let target = target?;
        let host = self.world3d_drop_host(Some(target), x, y)?;
        let state = self.world3d_states.get(host)?;
        let (object_kind, _) = semio_renderer_wgpu_engine_graph::node_graph::puzzle3d_catalogue_drag_payload(drag_data)?;
        let origin = world3d_catalogue_drop_origin(&state.session, &state.camera, &state.scene, x, y)?;
        Some(ActionDescriptor {
            controller_id: state.session.controller_id.clone(),
            action: "addObjectKind".into(),
            args: semio_renderer_wgpu_host_base::action_args_json!({
                "objectKind": object_kind, "origin": origin, "windowId": target.window_id.as_str(), "surfaceId": target.surface_id.as_str()
            }),
        })
    }
}

//#endregion ShellInput

