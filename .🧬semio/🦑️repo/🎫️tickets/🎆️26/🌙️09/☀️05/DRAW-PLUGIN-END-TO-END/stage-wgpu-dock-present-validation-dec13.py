"""🔎 Validate the sealed Dock document route under the actual presentation locks."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated=Path(__file__).parent/"🗑️generated"
name="wgpu-canvas-dock-present-validation-dec13"
parent="wgpu-mounted-canvas-dock-document-route-owned-candidate-dec13"
expected="2298b152f076f26080d591dfe82a27beb5804a19e35be32f3f5ad23521debdfb"

def sha(value):
    return sha256(value).hexdigest()

def once(code,before,after):
    assert code.count(before)==1,(before,code.count(before))
    return code.replace(before,after,1)

bases,dependencies,edits={},{},{}
with ZipFile(generated/(parent+".zip")) as stage, ZipFile(generated/(parent+"-final-peer.zip")) as capture:
    assert sha((generated/(parent+".zip")).read_bytes())==expected
    manifest=json.loads(stage.read("stage.json"))
    guard=json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]
    def read(suffix):
        path,=(p for p in manifest["bases"] if p.endswith(suffix))
        bases[path]=manifest["bases"][path]
        assert guard["effective"].get(path,{}).get("sha256")==bases[path]
        data=stage.read("tree/"+path)
        dependencies[path]=sha(data)
        assert dependencies[path]==manifest["outputs"][path]
        return path,data.decode()

    path,code=read("⚓️dock/🧬️component/🦀️.rs")
    code=once(code,"    /// 🔄 Reuses an unchanged private view",
        """    /// 🔍 Reborrows exactly one live planned window without traversing the Dock tree.
    pub fn current_dock_plan_entry(&self, stamp: [u64; 2], bounds: Rect, entry: usize, window_id: &str) -> Option<Rect> {
        if self.dock_plan_identity(bounds)?.stamp() != stamp { return None; }
        let (window, rect) = self.dock_window_plan.get(entry)?;
        (window == window_id).then_some(*rect)
    }

    /// 🔄 Reuses an unchanged private view""")
    edits[path]=code

    path,code=read("🪀️view-panels/🖱️pointer-input/🦀️.rs")
    code=once(code,"self.acknowledge_presented_input_after_checked(input, witness, &mut (), |_, _| true, |_| present())",
        "self.acknowledge_presented_input_after_checked(input, witness, &mut (), |_, _, _| true, |_| present())")
    code=once(code,"context: &mut C, validate: impl FnOnce(&semio_renderer_wgpu_ui_engine_dump::chrome_ledger::CandidateUi, &mut C) -> bool,",
        "context: &mut C, validate: impl FnOnce(&Self, &semio_renderer_wgpu_ui_engine_dump::chrome_ledger::CandidateUi, &mut C) -> bool,")
    code=once(code,"(witness.0, context, validate, present)?", "(witness.0, context, |engine, context| validate(self, engine, context), present)?")
    marker="    #[cfg(any(test, feature = \"testkit\"))]\n    pub fn publish_retained_hit_registry"
    code=once(code,marker,
        """    /// 📐 Recomputes the viewport from current Shell state while the interaction state is exclusive.
    pub fn current_dock_canvas_bounds(&mut self, theme: &Theme) -> Rect {
        self.as_session().body_rect(theme).inset(theme.panel_inset)
    }

    /// 🔍 Validates the renderer's sealed viewport against the current window and Dock entry.
    pub fn matches_dock_canvas_viewport(
        &self, bounds: Rect, viewport: semio_renderer_wgpu_ui_engine::retained_document_consumer::SceneFrameViewport, window_id: &str,
    ) -> bool {
        use semio_ui_declaration::ui::SurfaceKind;
        let Some(route) = viewport.dock_route().filter(|_| viewport.level() == semio_ui_theme::Level::Window) else { return false };
        if self.dock.dock.mobile != (self.chrome.screen_w <= semio_renderer_wgpu_dock::MODE_DOCK_MOBILE_MAX_WIDTH_PX)
            || self.dock.dock.coarse_pointer != self.dock.shell_hooks.last_input_was_touch() { return false; }
        let Some(window_rect) = self.dock.current_dock_plan_entry(route.publication, bounds, route.entry, window_id) else { return false };
        let Some(kind) = self.docs.window_document_session(window_id, &self.plugins)
            .and_then(|session| self.dock.window_kind_of(session, window_id)).map(|kind| &kind.surface_kind) else { return false };
        if *kind != SurfaceKind::Canvas2d { return false; }
        let current = semio_renderer_wgpu_dock::kind_pane_document_rect(window_rect, self.dock.window_frames.get(window_id), Some(kind));
        let painted = viewport.rect();
        [current.x, current.y, current.w.max(1.0), current.h.max(1.0)].map(f32::to_bits)
            == [painted.x, painted.y, painted.w, painted.h].map(f32::to_bits)
    }

"""+marker)
    edits[path]=code

    path,code=read("📄️retained-document-consumer/🦀️.rs")
    edits[path]=once(code,"pub use semio_ui_wgpu_hosting::scene_slots::{DockDocumentRoute, SceneFrameOutputBatch};",
        "pub use semio_ui_wgpu_hosting::scene_slots::{DockDocumentRoute, SceneFrameOutputBatch, SceneFrameViewport};")

    path,code=read("🖱️scene-interaction/🦀️.rs")
    code=once(code,"    fn source_claim(&self) -> crate::canvas_mounted_source_acquire::CanvasMountedSourceClaim;",
        """    fn source_claim(&self) -> crate::canvas_mounted_source_acquire::CanvasMountedSourceClaim;

    /// 🧷 Accepts only a primary full-viewport payload with a proved paint route.
    fn matches_primary_document_rect(&self, _viewport: semio_ui_theme::geometry::Rect) -> bool { false }""")
    code=once(code,"    fn source_claim(&self) -> crate::canvas_mounted_source_acquire::CanvasMountedSourceClaim { self.source_claim }",
        """    fn source_claim(&self) -> crate::canvas_mounted_source_acquire::CanvasMountedSourceClaim { self.source_claim }

    fn matches_primary_document_rect(&self, viewport: semio_ui_theme::geometry::Rect) -> bool {
        let MountedPainter::Private(painter) = &self.painter else { return false };
        painter.matches_overlay_route(false) &&
            [self.bounds.x, self.bounds.y, self.bounds.w, self.bounds.h].map(f32::to_bits) ==
            [viewport.x, viewport.y, viewport.w, viewport.h].map(f32::to_bits)
    }""")
    code=once(code,"pub fn candidate_canvas_frame_matches(outputs: &mut SceneFrameOutputBatch, engine: &semio_ui_wgpu_engine::Ui, witness: u64) -> bool {",
        """pub fn candidate_canvas_frame_matches(
    outputs: &mut SceneFrameOutputBatch, engine: &semio_ui_wgpu_engine::Ui, witness: u64,
    mut matches_dock_viewport: impl FnMut(semio_ui_wgpu_hosting::scene_slots::SceneFrameViewport, &str) -> bool,
) -> bool {""")
    code=once(code,"    if !COMPLETE_GEOMETRY_AUTHORITY { return false }\n    let Some(documents)",
        "    let Some(documents)")
    code=once(code,"            let owner = &update.owner;\n            let claim = payload.source_claim();",
        """            let owner = &update.owner;
            if !matches_dock_viewport(viewport, &owner.window_id) || !payload.matches_primary_document_rect(viewport.rect()) { return false }
            let claim = payload.source_claim();""")
    code=once(code,"    true\n}\n\n/// 🏁 Publishes a sealed group of Canvas updates",
        "    COMPLETE_GEOMETRY_AUTHORITY\n}\n\n/// 🏁 Publishes a sealed group of Canvas updates")
    edits[path]=code

    path,code=read("🎬️present-step-inner/🦀️.rs")
    prior=code.index("                let result = semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(shell)")
    decl="                let AppInteractionState { shell, input, .. } = interaction;"
    at=code.rindex(decl,0,prior)
    code=code[:at]+code[at:].replace(decl,decl.replace("shell, input, ..","shell, input, theme, .."),1)
    code=once(code,"                let result = semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(shell)\n                    .acknowledge_presented_input_after_checked",
        """                let mut panels = semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(shell);
                let dock_bounds = (!cursor.frame.frame_effects.is_empty()).then(|| panels.current_dock_canvas_bounds(theme));
                let result = panels.acknowledge_presented_input_after_checked""")
    code=once(code,"                    |engine, outputs| { let valid = candidate_canvas_frame_matches(outputs, engine, input_candidate.0); canvas_superseded.set(!valid); valid }, |outputs| {",
        """                    |panels, engine, outputs| {
                        let valid = candidate_canvas_frame_matches(outputs, engine, input_candidate.0, |viewport, window_id| {
                            dock_bounds.is_some_and(|bounds| panels.matches_dock_canvas_viewport(bounds, viewport, window_id))
                        });
                        canvas_superseded.set(!valid);
                        valid
                    }, |outputs| {""")
    edits[path]=code

index=dict(version=1,id=name,lane="agent",parent=dict(name=parent+".zip",sha256=expected),
    bases=bases,dependencies=dependencies,
    requires=["exercise same-lock Dock window validation and live platform acceptance before enabling managed paint"])
out=generated/(name+".zip")
with ZipFile(out,"x") as archive:
    entries={"stage.json":json.dumps(index,ensure_ascii=False,sort_keys=True).encode(),
        **{"tree/"+p:code.encode() for p,code in edits.items()}}
    for key,value in sorted(entries.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(name,sha(out.read_bytes()),len(edits))
