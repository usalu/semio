//! 🪀️ `shell-view-panels` staging of `window-actions-and-commands`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, PartialEq, Eq)]
enum StagedPanePaintChoice { Ordinary, Staged, Retire }

#[cfg(not(target_arch = "wasm32"))]
fn staged_pane_paint_choice(held: bool, current: bool) -> StagedPanePaintChoice {
    match (held, current) {
        (true, true) => StagedPanePaintChoice::Staged,
        (true, false) => StagedPanePaintChoice::Retire,
        _ => StagedPanePaintChoice::Ordinary,
    }
}

//#region ActionPanelAndUtilities
//#region 🎬️WindowActionsAndSearchPanes
impl<'ctx> PanelsViewCtx<'ctx> {
    pub fn chrome_accessibility_checked(&self, id: &str, kind: &HitKind) -> Option<bool> {
        self.input.widget_maps
            .toggle_metas
            .get(id)
            .map(|(pressed, _)| *pressed)
            .or_else(|| (kind == &HitKind::Toggle).then(|| self.dock.panel_tab_anchor(id).is_some_and(|anchor| self.dock.anchor_open(anchor) && self.dock.anchor_state(anchor).path.first().is_some_and(|path| path == id))))
    }

    pub fn chrome_accessibility_pressed(&self, id: &str, kind: &HitKind) -> Option<bool> {
        if !matches!(kind, HitKind::PanelTab | HitKind::Toggle) {
            return None;
        }
        let anchor = self.dock.panel_tab_anchor(id);
        (kind == &HitKind::PanelTab || anchor.is_some()).then(|| anchor.is_some_and(|anchor| self.dock.anchor_state(anchor).path.iter().any(|path| path == id)))
    }

    pub fn chrome_accessibility_selected(&self, id: &str, _kind: &HitKind) -> Option<bool> {
        if let Some((palette, index)) = ShellPaletteKind::row_index(id) {
            return Some(match palette {
                ShellPaletteKind::Search => self.commands.search_selected == index,
                ShellPaletteKind::Find => self.commands.find_selected == index,
            });
        }
        None
    }

    /// 🖌️ One paint opportunity of one window's Actions OR Search pane body: the panel backdrop once,
    /// then its retained document through the same stepped paint the Measures overlay takes, then its
    /// hit registry above the window body's. `true` once the body is off the walk's critical path —
    /// painted, absent, folded, or faulted after its opportunity ceiling.
    ///
    /// ⚖️ Each body reads its own fold, matching the two independent React pane controls.
    #[allow(clippy::too_many_arguments, reason = "the chrome walk's own paint context, forwarded unchanged")]
    pub fn paint_window_pane_body_step(
        &mut self,
        search: bool,
        cursor: &mut ShellChromeChildCursor,
        draw: &mut DrawList,
        overlay: &mut Option<&mut DrawList>,
        atlas: &mut FontAtlas,
        icons: &IconAtlas,
        input: &mut InputState<ActionDescriptor>,
        theme: &Theme,
        window_id: &str,
        window_rect: Rect,
        world_resources: &mut infinite_world::world::World3dBuildContext,
        cx:&mut semio_framework_job::StepContext<'_>,
    ) -> bool {
        let Some((owner, _)) = self.dock.mounted_window(&self.docs, &self.plugins, window_id) else { return true };
        let controller = owner.app.controller_id.clone();
        let interaction_input = self.windows.window_interaction_input(window_id, owner.app.scopes.window_catalogue);
        let folded = if search { !interaction_input && self.windows.window_search_folded(window_id) } else { self.windows.window_actions_folded(window_id) };
        if folded || !surface_fits_overlay(theme, window_rect) {
            return true;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let staged = if !search {
            let mount = self.windows.window_control_mounts.get(window_id);
            let held = self.docs.native_staged_panes.get(window_id);
            let current = held.is_some_and(|pane| mount.is_some_and(|mount| pane.matches(&owner.plugin_id, owner.instance_id, &owner.app.id, window_id, mount, pane.surface())));
            match staged_pane_paint_choice(held.is_some(), current) {
                StagedPanePaintChoice::Staged => true,
                StagedPanePaintChoice::Retire => {
                    if self.docs.retire_native_staged_pane(window_id).is_err() { return false; }
                    false
                }
                StagedPanePaintChoice::Ordinary => false,
            }
        } else { false };
        #[cfg(target_arch = "wasm32")]
        let staged = false;
        let mut ordinary = if staged { None } else if search {
            self.docs.window_search_documents.remove(window_id)
        } else {
            self.docs.window_actions_documents.remove(window_id)
        };
        #[cfg(not(target_arch = "wasm32"))]
        let (document, surface) = if staged {
            let pane = self.docs.native_staged_panes.get(window_id).expect("current staged pane retained for this synchronous walk");
            (pane.document(), pane.engine_surface())
        } else {
            let Some(document) = ordinary.as_ref() else { return true };
            (document, if search { window_search_surface_id(window_id) } else { window_actions_surface_id(window_id) })
        };
        #[cfg(target_arch = "wasm32")]
        let (document, surface) = {
            let Some(document) = ordinary.as_ref() else { return true };
            (document, if search { window_search_surface_id(window_id) } else { window_actions_surface_id(window_id) })
        };
        let document_owner = document.root_identity();
        if cursor.pane_document_owner != document_owner {
            cursor.pane_document_owner = document_owner;
            cursor.document = UiDocumentFrameCursor::default();
            cursor.scalar = 0;
            cursor.flag = false;
        }
        let height = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_content_height(&surface).unwrap_or(theme.control_height * 2.0);
        let rect = match (search, interaction_input) {
            (true, true) => window_interaction_rect(theme, window_rect, height),
            (true, false) => window_search_rect(theme, window_rect, height),
            (false, true) => {
                let surface = window_search_surface_id(window_id);
                let content = semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_content_height(&surface).unwrap_or(theme.control_height * 2.0);
                let line = window_interaction_rect(theme, window_rect, content);
                semio_renderer_wgpu_shell_window_actions::window_actions_above_interaction(theme, window_rect, height, line)
            }
            (false, false) => window_actions_rect(theme, window_rect, height),
        };
        if !cursor.flag {
            draw.push_solid([rect.x, rect.y, rect.w, rect.h], theme.panel);
            cursor.flag = true;
        }
        let complete = {
            let scroll_offsets = &mut self.input.scroll_offsets;
            let collapsed_sections = &mut self.input.collapsed_sections;
            let open_selects = &mut self.input.open_selects;
            let widget_maps = &mut self.input.widget_maps_staging;
            let mut hosts = semio_renderer_wgpu_scene_state::SceneEngineHosts { chrome_labels: scene_chrome_labels(self.prefs.locale_id == "de"), world3d_states: &mut self.surfaces.world3d_states, world_resources, window_id: surface.as_str() };
            let viewport_height_for_widgets = draw.screen_height();
            let mut ctx = framework_widget_context(draw, overlay.as_deref_mut(), atlas, Some(icons), input, theme, scroll_offsets, collapsed_sections, open_selects, Some(widget_maps), viewport_height_for_widgets);
            ctx.pick_clip = Some(rect);
            cursor.document.set_authored_raster_roster(false);
            render_ui_document_step(&mut cursor.document, document, rect, semio_ui_theme::Level::Pane, &mut ctx, surface.as_str(), controller.as_str(), self.chrome.chrome_build.driver.drag, &mut hosts, cx)
        };
        if let Some(document) = ordinary.take() {
            if search {
                self.docs.window_search_documents.insert(window_id.to_string(), document);
            } else {
                self.docs.window_actions_documents.insert(window_id.to_string(), document);
            }
        }
        if complete {
            self.as_session().note_retained_body_painted(&surface);
        } else {
            if document_opportunity_remains(cursor, SHELL_WINDOW_PAINT_OPPORTUNITIES) {
                return false;
            }
            self.as_session().record_document_paint_fault(&surface);
        }
        push_chrome_group_border(draw, rect, theme);
        if staged {
            self.input.register_read_only_retained_body(&surface);
        } else {
            self.input.register_retained_body_hits(&surface, rect, input);
        }
        true
    }
}

//#endregion 🎬️WindowActionsAndSearchPanes
//#endregion ActionPanelAndUtilities


#[cfg(all(test, not(target_arch = "wasm32")))]
mod staged_pane_paint_tests {
    use super::*;
    #[test]
    fn neutral_vectors_choose_the_current_pane_and_retire_stale_owners() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("staged-paint.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let actual = staged_pane_paint_choice(row["held"].as_bool().unwrap(), row["current"].as_bool().unwrap());
            let expected = match row["choice"].as_str().unwrap() {
                "ordinary" => StagedPanePaintChoice::Ordinary,
                "staged" => StagedPanePaintChoice::Staged,
                "retire" => StagedPanePaintChoice::Retire,
                _ => panic!("invalid fixture"),
            };
            assert_eq!(actual, expected, "{}", row["id"]);
        }
    }
}
