"""🧺 Wire mounted original Canvas work to the funded raster suppression path."""
import difflib
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-suppression-dec13"
packed = generated / f"{name}.zip"
expected_parent = "938c1ae9ff3ffdc3efbe52d03249eda511a0beed4ac27a05ebbad985fe3ae9f4"
assert sha256(packed.read_bytes()).hexdigest() == expected_parent

def replace(source, old, updated):
    assert source.count(old) == 1, old
    return source.replace(old, updated, 1)

with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    path, = (part for part in manifest["outputs"] if part.endswith("🧺️mounted-canvas-rasters/🦀️.rs"))
    previous = source.read("tree/" + path)
    assert sha256(previous).hexdigest() == manifest["outputs"][path]
    original = previous.decode()

updated = replace(original, "use semio_renderer_wgpu_scene_canvas2d", "use semio_ui_draw_contract::{DrawList, RasterSuppressionCursor};\nuse semio_renderer_wgpu_scene_canvas2d")
updated = replace(updated, "    closing: bool,", """    closing: bool,
    draw_suppression: RasterSuppressionCursor,
    overlay_suppression: RasterSuppressionCursor,""")
updated = replace(updated, "impl MountedCanvasRasters {", """fn suppress_draw(
    draw: &mut DrawList,
    cursor: &mut RasterSuppressionCursor,
    key: &str,
    cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    let offered = cx.fuel_remaining();
    let Some((work, demand)) = draw.next_raster_suppression_turn(cursor, key, offered) else {
        return Ok(true);
    };
    if offered < work || !cx.retained_work_can_enter(demand) { return Ok(false); }
    let grant = effect_grant(cx.retained_grant(), demand);
    let deadline = cx.original_absolute_deadline_us();
    cx.with_original_work_loan(work, deadline, |cx| {
        original_step(cx, grant, |effect| match draw.raster_suppression_step(cursor, key, offered, effect) {
            Ok(progress) => FrameCanvasRasterStep::Pending(progress),
            Err(_) => FrameCanvasRasterStep::Fault("mounted Canvas raster suppression refused", Default::default()),
        })?;
        Ok(false)
    })
}

impl ActiveCanvasRaster {
    fn suppress_failed_content(
        &mut self,
        input: &mut semio_ui_prepared::PreparedRenderInput,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let Some(key) = self.conversion.failed_content_key() else { return Ok(false) };
        if !suppress_draw(&mut input.draw, &mut self.draw_suppression, key, cx)? {
            return Ok(true);
        }
        if let Some(draw) = input.overlay.as_mut() {
            if !suppress_draw(draw, &mut self.overlay_suppression, key, cx)? {
                return Ok(true);
            }
        }
        let bytes = 2 * std::mem::size_of::<RasterSuppressionCursor>() + 2 * std::mem::size_of::<bool>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(true); }
        let grant = effect_grant(cx.retained_grant(), demand);
        let deadline = cx.original_absolute_deadline_us();
        cx.with_original_work_loan(1, deadline, |cx| {
            original_step(cx, grant, |effect| match effect.performed(1) {
                Ok(true) if self.conversion.begin_discard_content() => {
                    self.draw_suppression = Default::default();
                    self.overlay_suppression = Default::default();
                    FrameCanvasRasterStep::Pending(RetainedCloneProgress {
                        copied_items: 1, copied_bytes: bytes, ..Default::default()
                    })
                }
                Ok(false) => FrameCanvasRasterStep::Pending(Default::default()),
                _ => FrameCanvasRasterStep::Fault("mounted Canvas raster discard admission refused", Default::default()),
            })
        })?;
        Ok(true)
    }
}

impl MountedCanvasRasters {""")
updated = replace(updated, """        if let Some(active) = self.active.as_mut() {
            if !active.conversion.terminal_is_empty() {""", """        if let Some(active) = self.active.as_mut() {
            if !active.conversion.discarding_content() && active.suppress_failed_content(input, cx)? {
                return Ok(Pending);
            }
            if !active.conversion.terminal_is_empty() {""")
updated = replace(updated, """                    original_step(cx, effect_grant(grant, demand), |effect| active.conversion.step(input, effect))
                        .map(|step| matches!(step, RetainedCloneStep::Complete(_)))""", """                    original_step(cx, effect_grant(grant, demand), |effect| {
                        if active.conversion.discarding_content() {
                            return active.conversion.discard_content_step(effect);
                        }
                        let step = active.conversion.step(input, effect);
                        match step {
                            FrameCanvasRasterStep::Fault(_, progress) if active.conversion.failed_content_key().is_some() =>
                                FrameCanvasRasterStep::Pending(progress),
                            _ => step,
                        }
                    })
                    .map(|step| matches!(step, RetainedCloneStep::Complete(_)))""")
updated = replace(updated, "let header = std::mem::size_of::<FrameCanvasRasterConversion>();", """let header = std::mem::size_of::<FrameCanvasRasterConversion>() + 2 * std::mem::size_of::<RasterSuppressionCursor>();""")
updated = replace(updated, "preview_generation), closing: false,", """preview_generation), closing: false,
                    draw_suppression: Default::default(), overlay_suppression: Default::default(),""")

with (ticket / "canvas-mounted-raster-suppression-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
    patch.writelines(difflib.unified_diff(
        original.splitlines(keepends=True), updated.splitlines(keepends=True), "a/" + path, "b/" + path
    ))
print(path, sha256(previous).hexdigest(), sha256(updated.encode()).hexdigest())
