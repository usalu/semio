"""🖼️ Stage post-reflow desktop panel route issuance and same-lock geometry validation."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-mounted-canvas-desktop-panel-present-candidate-dec13"
parent="wgpu-mounted-canvas-desktop-panel-config-candidate-dec13"
expected="0f03f7f0658482b4e3a451062ee1d85baae2d463a3122908281e126e0f960f49"
packed=generated/(parent+".zip")

def sha(data):
    return sha256(data).hexdigest()

def once(code, old, new):
    assert code.count(old)==1,(old,code.count(old))
    return code.replace(old,new,1)

assert sha(packed.read_bytes())==expected
edits={}
with ZipFile(packed) as source, ZipFile(generated/(parent+"-final-peer.zip")) as capture:
    manifest=json.loads(source.read("stage.json"))
    guard=json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]

    def read(suffix):
        path,=(p for p in manifest["bases"] if p.endswith(suffix))
        assert guard["effective"].get(path,{}).get("sha256")==manifest["bases"][path]
        data=source.read("tree/"+path)
        assert sha(data)==manifest["outputs"][path]
        return path,data.decode()

    path,code=read("🎁️frame-output/🦀️.rs")
    code=once(code,"Desktop { anchor: u8 },","Desktop { anchor: u8, rows: u32 },")
    edits[path]=code

    path,code=read("⚓️dock/🖼️chrome-frame-and-main-window/🦀️.rs")
    code=once(code,"        Some(self.anchor_tab_bar_height(anchor, theme) + document + theme.gap_standard * 2.0)",
      "        Some(Self::anchor_content_height_with_rows(self.anchor_panel_tab_row_count(anchor), document, theme))")
    code=once(code,"""    pub fn anchor_tab_bar_height(&self, anchor: PanelAnchor, theme: &Theme) -> f32 {
        self.anchor_panel_tab_row_slices(anchor).count() as f32 * theme.control_height
    }""","""    pub fn anchor_panel_tab_row_count(&self, anchor: PanelAnchor) -> usize {
        self.anchor_panel_tab_row_slices(anchor).count()
    }

    pub fn anchor_tab_bar_height(&self, anchor: PanelAnchor, theme: &Theme) -> f32 {
        Self::anchor_tab_height_with_rows(self.anchor_panel_tab_row_count(anchor), theme)
    }

    fn anchor_tab_height_with_rows(rows: usize, theme: &Theme) -> f32 {
        rows as f32 * theme.control_height
    }

    /// 📏️ Resolves the preferred panel height from one trusted row measure.
    pub fn anchor_content_height_with_rows(rows: usize, intrinsic_height: f32, theme: &Theme) -> f32 {
        Self::anchor_tab_height_with_rows(rows, theme) + intrinsic_height + theme.gap_standard * 2.0
    }""")
    code=once(code,"        let bar = self.anchor_tab_bar_height(anchor, theme);\n        flowed_anchor_content_rect(anchor.flow().block, panel, bar, theme.gap_standard)",
      """        Self::anchor_content_rect_with_rows(anchor, panel, self.anchor_panel_tab_row_count(anchor), theme)
    }

    /// 📐️ Resolves the leaf viewport from the same row measure used by panel placement.
    pub fn anchor_content_rect_with_rows(anchor: PanelAnchor, panel: Rect, rows: usize, theme: &Theme) -> Rect {
        let bar = Self::anchor_tab_height_with_rows(rows, theme);
        flowed_anchor_content_rect(anchor.flow().block, panel, bar, theme.gap_standard)""")
    edits[path]=code

    path,code=read("🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs")
    route="semio_renderer_wgpu_ui_engine::retained_document_consumer::SceneDocumentRoute"
    code=once(code,"    pub mobile_panel_publication: Option<[u64; 2]>,",
      f"""    pub mobile_panel_publication: Option<[u64; 2]>,
    pub desktop_panel_publication: Option<[u64; 2]>,
    pub desktop_panel_paint: Option<(Rect, Option<{route}>)>,""")
    code=once(code,"""        anchor: PanelAnchor,
        frame_effects: &mut semio_renderer_wgpu_ui_engine::retained_document_consumer::SceneFrameOutputBatch,
        cx:&mut semio_framework_job::StepContext<'_>,
    ) -> Option<bool> {""",
      f"""        anchor: PanelAnchor,
        frame_effects: &mut semio_renderer_wgpu_ui_engine::retained_document_consumer::SceneFrameOutputBatch,
        route: Option<{route}>,
        cx:&mut semio_framework_job::StepContext<'_>,
    ) -> Option<bool> {{""")
    code=once(code,"            render_ui_document_step(&mut cursor.document, &document, content, semio_ui_theme::Level::Panel, &mut ctx, window, controller.as_str(), self.chrome.chrome_build.driver.drag, &mut hosts, Some(frame_effects), cx)",
      "            semio_renderer_wgpu_ui_engine::retained_document_consumer::render_routed_ui_document_step(&mut cursor.document, &document, content, semio_ui_theme::Level::Panel, &mut ctx, window, controller.as_str(), self.chrome.chrome_build.driver.drag, &mut hosts, Some(frame_effects), route, cx)")
    code=once(code,"                cursor.rect = Some(self.anchor_rect(anchor, body, theme));\n                cursor.window = self.dock.anchor_state(anchor).active_tab()",
      "                cursor.desktop_panel_publication = self.dock.desktop_panels.publication();\n                cursor.desktop_panel_paint = None;\n                cursor.rect = Some(self.anchor_rect(anchor, body, theme));\n                cursor.window = self.dock.anchor_state(anchor).active_tab()")
    code=once(code,"                    let _ = self.render_panel_document_opportunity(cursor, window.as_str(), content, panel_draw, overlay, atlas, icons, input, theme, world_resources, anchor, frame_effects, cx);",
      "                    let _ = self.render_panel_document_opportunity(cursor, window.as_str(), content, panel_draw, overlay, atlas, icons, input, theme, world_resources, anchor, frame_effects, None, cx);")
    code=once(code,"""                let content = self.dock.anchor_content_rect(anchor, panel, theme);
                let complete = self.render_panel_document_opportunity(cursor, window.as_str(), content, panel_draw, overlay, atlas, icons, input, theme, world_resources, anchor, frame_effects, cx).unwrap_or(false);""",
      """                let (content, route) = *cursor.desktop_panel_paint.get_or_insert_with(|| {
                    use semio_renderer_wgpu_ui_engine::retained_document_consumer::{PanelDocumentEntry, PanelDocumentRoute, SceneDocumentRoute};
                    let rows = self.dock.anchor_panel_tab_row_count(anchor);
                    let content = ShellDockState::anchor_content_rect_with_rows(anchor, panel, rows, theme);
                    let publication = cursor.desktop_panel_publication.filter(|stamp|
                        self.dock.desktop_panels.publication() == Some(*stamp)
                            && self.dock.anchor_state(anchor).active_tab() == Some(window.as_str()));
                    let route = publication.zip(u32::try_from(rows).ok()).map(|(publication, rows)|
                        SceneDocumentRoute::Panel(PanelDocumentRoute {
                            publication,
                            entry: PanelDocumentEntry::Desktop { anchor: anchor.index() as u8, rows },
                        }));
                    (content, route)
                });
                let complete = self.render_panel_document_opportunity(cursor, window.as_str(), content, panel_draw, overlay, atlas, icons, input, theme, world_resources, anchor, frame_effects, route, cx).unwrap_or(false);""")
    code=once(code,"                let (content, route) = *cursor.desktop_panel_paint.get_or_insert_with(|| {",
      "                let selected_publication = cursor.desktop_panel_publication;\n                let (content, route) = *cursor.desktop_panel_paint.get_or_insert_with(|| {")
    code=once(code,"let publication = cursor.desktop_panel_publication.filter(|stamp|","let publication = selected_publication.filter(|stamp|")
    helper=Path(__file__).with_name("canvas-desktop-panel-shared-rect-dec13.json")
    patch=json.loads(helper.read_text())
    code=once(code,patch["old"],patch["new"])
    edits[path]=code

    path,code=read("🪀️view-panels/🖱️pointer-input/🦀️.rs")
    code=once(code,"""    pub fn current_dock_canvas_bounds(&mut self, theme: &Theme) -> Rect {
        self.as_session().body_rect(theme).inset(theme.panel_inset)
    }""","""    pub fn current_canvas_body(&mut self, theme: &Theme) -> Rect {
        self.as_session().body_rect(theme)
    }""")
    code=once(code,"    #[cfg(any(test, feature = \"testkit\"))]\n    pub fn publish_retained_hit_registry",
      """    /// 🧭 Checks the desktop panel's paint inputs while the Shell and candidate UI are held.
    pub fn matches_desktop_panel_canvas_viewport(
        &self, body: Rect, theme: &Theme,
        viewport: semio_renderer_wgpu_ui_engine::retained_document_consumer::SceneFrameViewport,
        window_id: &str,
        engine: &semio_renderer_wgpu_ui_engine_dump::chrome_ledger::CandidateUi,
    ) -> bool {
        use semio_renderer_wgpu_ui_engine::retained_document_consumer::PanelDocumentEntry;
        if viewport.level() != semio_ui_theme::Level::Panel || self.chrome.mobile_panel_active() {
            return false;
        }
        let Some(route) = viewport.panel_route() else { return false };
        let PanelDocumentEntry::Desktop { anchor, rows } = route.entry else { return false };
        if self.dock.desktop_panels.publication() != Some(route.publication) {
            return false;
        }
        let Some(anchor) = PanelAnchor::ALL.into_iter().find(|candidate| candidate.index() == usize::from(anchor)) else { return false };
        if !self.dock.anchor_open(anchor) || self.dock.anchor_state(anchor).active_tab() != Some(window_id)
            || !self.docs.panel_documents.contains_key(window_id) {
            return false;
        }
        let Some(intrinsic) = engine.surface_content_height(window_id) else { return false };
        let rows = rows as usize;
        let height = semio_renderer_wgpu_shell_dock::ShellDockState::anchor_content_height_with_rows(rows, intrinsic, theme);
        let panel = semio_renderer_wgpu_shell_view_chrome::ChromeViewCtx::desktop_panel_rect(&self.dock, anchor, body, theme, Some(height));
        let current = semio_renderer_wgpu_shell_dock::ShellDockState::anchor_content_rect_with_rows(anchor, panel, rows, theme);
        let painted = viewport.rect();
        [current.x, current.y, current.w.max(1.0), current.h.max(1.0)].map(f32::to_bits)
            == [painted.x, painted.y, painted.w, painted.h].map(f32::to_bits)
    }

    #[cfg(any(test, feature = "testkit"))]
    pub fn publish_retained_hit_registry""")
    edits[path]=code

    path,code=read("🎬️present-step-inner/🦀️.rs")
    code=once(code,"let dock_bounds = (!cursor.frame.frame_effects.is_empty()).then(|| panels.current_dock_canvas_bounds(theme));",
      "let body = (!cursor.frame.frame_effects.is_empty()).then(|| panels.current_canvas_body(theme));")
    code=once(code,"""                            dock_bounds.is_some_and(|bounds| panels.matches_dock_canvas_viewport(bounds, viewport, window_id))""",
      """                            let Some(body) = body else { return false };
                            match viewport.level() {
                                semio_ui_theme::Level::Window => panels.matches_dock_canvas_viewport(body.inset(theme.panel_inset), viewport, window_id),
                                semio_ui_theme::Level::Panel => panels.matches_desktop_panel_canvas_viewport(body, theme, viewport, window_id, engine),
                                _ => false,
                            }""")
    edits[path]=code

    path,code=read("🖱️scene-interaction/🦀️.rs")
    code=once(code,"            if !matches_document_viewport(viewport, &owner.window_id) { return false }",
      "            if owner.kind != semio_ui_declaration::ui::SurfaceKind::Canvas2d || !matches_document_viewport(viewport, &owner.window_id) { return false }")
    edits[path]=code

    updated={**manifest,"id":name,"parent":{"name":packed.name,"sha256":expected}}
    updated["outputs"]={**manifest["outputs"],**{path:sha(code.encode()) for path,code in edits.items()}}
    result=generated/(name+".zip")
    with ZipFile(result,"x") as archive:
        for record in source.namelist():
            if record=="stage.json":
                value=json.dumps(updated,ensure_ascii=False,sort_keys=True).encode()
            elif record.removeprefix("tree/") in edits:
                value=edits[record.removeprefix("tree/")].encode()
            else:
                value=source.read(record)
            archive.writestr(ZipInfo(record),value,compress_type=ZIP_DEFLATED)
print(name,sha(result.read_bytes()),len(edits))
