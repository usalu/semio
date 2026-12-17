"""🪟️ Stage a shared clip for retained Canvas rendering, input and acknowledgement."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

generated = Path(__file__).parent / "🗑️generated"
name = "wgpu-mounted-canvas-scene-clip-candidate-dec13"
parent = "wgpu-mounted-canvas-primary-scene-geometry-candidate-dec13"
expected = "0cecd19c809b4e05888a63439adee4a697ca009203c58d5f6610e7534decbd66"

def sha(data):
    return sha256(data).hexdigest()

def once(code, before, after):
    assert code.count(before) == 1, (before, code.count(before))
    return code.replace(before, after, 1)

packed = generated / (parent + ".zip")
assert sha(packed.read_bytes()) == expected
edits = {}
with ZipFile(packed) as stage, ZipFile(generated / (parent + "-final-peer.zip")) as capture:
    manifest = json.loads(stage.read("stage.json"))
    guard = json.loads(capture.read("manifest.json"))
    assert not guard["guardFailures"]
    def read(suffix):
        path, = (p for p in manifest["bases"] if p.endswith(suffix))
        assert guard["effective"].get(path, {}).get("sha256") == manifest["bases"][path]
        data = stage.read("tree/" + path)
        assert sha(data) == manifest["outputs"][path]
        return path, data.decode()

    path, code = read("📨️scene_slots/🦀️.rs")
    code = once(code, "    pub rect: Rect,", """    pub rect: Rect,
    pub visible_rect: Rect,""")
    assert code.count("layout_epoch, rect, content:") == 4
    code = code.replace("layout_epoch, rect, content:", "layout_epoch, rect, visible_rect: rect, content:")
    code = once(code, "/// 🎞️ Retained producer-consumer cursor", """/// 🪟️ Intersects scene paint bounds with the viewport and an optional ancestor clip.
pub fn visible_scene_rect(bounds: Rect, viewport: Rect, ancestor_clip: Option<Rect>) -> Option<Rect> {
    let checked_extent = |rect: Rect| {
        let extent = [rect.x, rect.y, rect.x + rect.w, rect.y + rect.h];
        (extent.into_iter().all(f32::is_finite) && extent[0] < extent[2] && extent[1] < extent[3]).then_some(extent)
    };
    let [mut left, mut top, mut right, mut bottom] = checked_extent(bounds)?;
    for [x, y, x1, y1] in [Some(viewport), ancestor_clip].into_iter().flatten().map(checked_extent) {
        left = left.max(x);
        top = top.max(y);
        right = right.min(x1);
        bottom = bottom.min(y1);
    }
    let width = right - left;
    let height = bottom - top;
    (width > 0.0 && height > 0.0 && width.is_finite() && height.is_finite()).then_some(Rect::new(left, top, width, height))
}

/// 🎞️ Retained producer-consumer cursor""")
    code = once(code, "    for [x, y, x1, y1] in [Some(viewport), ancestor_clip].into_iter().flatten().map(checked_extent) {",
      "    for rect in [Some(viewport), ancestor_clip].into_iter().flatten() {\n        let [x, y, x1, y1] = checked_extent(rect)?;")
    edits[path] = code

    path, code = read("🚶️retained-paint-walk-and-hits/🦀️.rs")
    code = once(code, "    pub scene_node: Option<(NodeId, f32, f32)>,",
      "    pub scene_node: Option<(NodeId, f32, f32, semio_ui_theme::geometry::Rect)>,")
    edits[path] = code

    for suffix in ("🖥️frame-into-step-and-frame/🦀️.rs", "🎞️frame-step/🦀️.rs"):
        path, code = read(suffix)
        code = once(code, "if let Some((node, origin_x, origin_y)) = frame.scene_node {",
          "if let Some((node, origin_x, origin_y, visible_rect)) = frame.scene_node {")
        code = once(code, "let Some(slot) = scene_slot_for_node(&window.tree, node, origin_x, origin_y) else {",
          "let Some(mut slot) = scene_slot_for_node(&window.tree, node, origin_x, origin_y) else {")
        code = once(code, "                let progress_before = frame.scene_paint.progress_witness();",
          "                slot.visible_rect = visible_rect;\n                let progress_before = frame.scene_paint.progress_witness();")
        if suffix.startswith("🎞️"):
            code = once(code, """                    if scene_host.is_some() && scene_slot_for_node(&window.tree, node, origin_x, origin_y).is_some() {
                        frame.scene_node = Some((node, origin_x, origin_y));
                    }""", """                    if scene_host.is_some() {
                        frame.scene_node = scene_slot_for_node(&window.tree, node, origin_x, origin_y)
                            .map(|slot| (node, origin_x, origin_y, slot.rect));
                    }""")
        else:
            code = once(code, """                    if scene_host.is_some() && scene_slot_for_node(&window.tree, node, origin_x, origin_y).is_some() {
                        frame.scene_node = Some((node, origin_x, origin_y));
                    }""", """                    if scene_host.is_some() {
                        let visible = scene_slot_for_node(&window.tree, node, origin_x, origin_y).and_then(|slot|
                            super::ui_state_and_presented_input::retained_scene_visible_rect(&window.tree, node, slot.rect, viewport_rect));
                        frame.scene_node = visible.map(|clip| (node, origin_x, origin_y, clip));
                    }""")
        edits[path] = code

    path, code = read("🏁️ui-state-and-presented-input/🦀️.rs")
    code = once(code, "/// 🎯 Replays the primary paint origin", """/// 🪟️ Resolves the scene clip in the same viewport coordinates as retained hit registration.
pub(super) fn retained_scene_visible_rect(tree: &UiTree, node: NodeId, bounds: semio_ui_theme::geometry::Rect, viewport: semio_ui_theme::geometry::Rect) -> Option<semio_ui_theme::geometry::Rect> {
    let clip = retained_node_clip(tree, node).map(|clip| offset_rect(clip, viewport.x, viewport.y));
    semio_ui_wgpu_hosting::scene_slots::visible_scene_rect(bounds, viewport, clip)
}

/// 🎯 Replays the primary paint origin""")
    start = code.index("fn primary_scene_paint_rect(")
    end = code.index("// #region engine", start)
    geometry = code[start:end]
    geometry = once(geometry, "-> Option<semio_ui_theme::geometry::Rect>", "-> Option<(semio_ui_theme::geometry::Rect, semio_ui_theme::geometry::Rect)>")
    geometry = once(geometry, """    let rect = slot.rect;
    (rect.w > 0.0 && rect.h > 0.0 && [rect.x, rect.y, rect.x + rect.w, rect.y + rect.h].into_iter().all(f32::is_finite)).then_some(rect)""",
      """    let visible = retained_scene_visible_rect(tree, id, slot.rect, viewport)?;
    Some((slot.rect, visible))""")
    code = code[:start] + geometry + code[end:]
    code = once(code, "candidate_component_scene_primary_rect(", "candidate_component_scene_primary_geometry(")
    start = code.index("    pub fn candidate_component_scene_primary_geometry(")
    end = code.index("    /// 📄 Returns the revision", start)
    code = code[:start] + once(code[start:end], "-> Option<semio_ui_theme::geometry::Rect>",
      "-> Option<(semio_ui_theme::geometry::Rect, semio_ui_theme::geometry::Rect)>") + code[end:]
    edits[path] = code

    path, code = read("🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs")
    code = once(code, "pub fn step(&mut self, scene: &UiComponentSceneNode, ctx: &mut FrameworkWidgetContext<'_>)",
      "pub fn step(&mut self, scene: &UiComponentSceneNode, ctx: &mut FrameworkWidgetContext<'_>, clip: Rect)")
    code = once(code, "            let mut order = CanvasPaintOrder::open(ctx.draw, inner);\n            ctx.draw.push_solid",
      "            let mut order = CanvasPaintOrder::open(ctx.draw, clip);\n            ctx.draw.push_solid")
    edits[path] = code

    path, code = read("🖱️scene-interaction/🦀️.rs")
    code = once(code, "fn matches_primary_scene_rect(&self, _viewport: semio_ui_theme::geometry::Rect)",
      "fn matches_primary_scene_geometry(&self, _bounds: semio_ui_theme::geometry::Rect, _clip: semio_ui_theme::geometry::Rect)")
    code = once(code, "let Some(rect) = engine.candidate_component_scene_primary_rect(",
      "let Some((bounds, clip)) = engine.candidate_component_scene_primary_geometry(")
    code = once(code, "payload.matches_primary_scene_rect(rect)", "payload.matches_primary_scene_geometry(bounds, clip)")
    code = once(code, "    bounds: Rect,\n    hit_control: Option<String>,",
      "    bounds: Rect,\n    painted_clip: Option<Rect>,\n    hit_control: Option<String>,")
    code = once(code, "painter: MountedPainter::Private(painter), source_claim, update, bounds,",
      "painter: MountedPainter::Private(painter), source_claim, update, bounds, painted_clip: None,")
    code = once(code, """        let Some(control) = self.hit_control.take() else { return ScenePaintStep::Fault };
        let target = HitTarget { rect: self.bounds,""",
      """        let Some(rect) = self.painted_clip else { return ScenePaintStep::Fault };
        let Some(control) = self.hit_control.take() else { return ScenePaintStep::Fault };
        let target = HitTarget { rect,""")
    code = once(code, """    fn matches_primary_scene_rect(&self, viewport: semio_ui_theme::geometry::Rect) -> bool {
        let MountedPainter::Private(painter) = &self.painter else { return false };
        painter.matches_overlay_route(false) &&
            [self.bounds.x, self.bounds.y, self.bounds.w, self.bounds.h].map(f32::to_bits) ==
            [viewport.x, viewport.y, viewport.w, viewport.h].map(f32::to_bits)
    }""", """    fn matches_primary_scene_geometry(&self, bounds: Rect, clip: Rect) -> bool {
        let MountedPainter::Private(painter) = &self.painter else { return false };
        let bits = |rect: Rect| [rect.x, rect.y, rect.w, rect.h].map(f32::to_bits);
        painter.matches_overlay_route(false) && bits(self.bounds) == bits(bounds)
            && self.painted_clip.is_some_and(|painted| bits(painted) == bits(clip))
    }""")
    code = once(code, "            && slot.rect == self.bounds",
      "            && slot.rect == self.bounds\n            && self.painted_clip.is_none_or(|clip| clip == slot.visible_rect)")
    code = once(code, """        if grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return ScenePaintStep::Pending;
        }
        *progress = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        match painter.step(scene, ctx) {
            Ok(complete) => {
                self.rendered = complete;""", """        let copied_bytes = if self.painted_clip.is_none() { std::mem::size_of::<Option<Rect>>() } else { 0 };
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied_bytes {
            return ScenePaintStep::Pending;
        }
        *progress = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        match painter.step(scene, ctx, slot.visible_rect) {
            Ok(complete) => {
                if self.painted_clip.is_none() {
                    self.painted_clip = Some(slot.visible_rect);
                    progress.copied_bytes = copied_bytes;
                }
                self.rendered = complete;""")
    edits[path] = code
    updated = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": expected}}
    updated["outputs"] = {**manifest["outputs"], **{p: sha(code.encode()) for p, code in edits.items()}}
    target = generated / (name + ".zip")
    with ZipFile(target, "x") as archive:
        for record in stage.namelist():
            if record == "stage.json":
                data = json.dumps(updated, ensure_ascii=False, sort_keys=True).encode()
            elif record.removeprefix("tree/") in edits:
                data = edits[record.removeprefix("tree/")].encode()
            else:
                data = stage.read(record)
            archive.writestr(ZipInfo(record), data, compress_type=ZIP_DEFLATED)
print(name, sha(target.read_bytes()), len(edits))
