"""🧩 Stage the retained host route with fail-closed grouped Canvas ownership."""
from pathlib import Path
from difflib import unified_diff
import subprocess

ticket = Path(__file__).resolve().parent
source = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs')
base = source.read_text()
needle = '''        match cursor.bind(slot.node) {
'''
assert base.count(needle) == 1
guard = '''        if matches!(&slot.content, semio_ui_wgpu_hosting::scene_slots::SlotContent::Scene(scene) if scene.component_kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d) {
            return semio_ui_wgpu_hosting::scene_slots::ScenePaintStep::Fault;
        }
'''
candidate = base.replace(needle, guard + needle, 1)
needle = '''    }
}

/// 🧲️ Hands a World3d surface'''
assert candidate.count(needle) == 1
hook = '''    }

    fn paint_retained_slot_step(
        &mut self, slot: &semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>, cursor: &mut semio_ui_wgpu_hosting::scene_slots::ScenePaintCursor,
        output: &mut semio_ui_wgpu_hosting::scene_slots::SceneFrameOutput, draw: &mut semio_ui_draw_contract::DrawList,
        atlas: &mut semio_ui_text::FontAtlas, icons: Option<&semio_ui_draw_contract::IconAtlas>,
        grant: semio_framework_job::RetainedCloneGrant, progress: &mut semio_framework_job::RetainedCloneProgress,
    ) -> semio_ui_wgpu_hosting::scene_slots::ScenePaintStep {
        use semio_ui_wgpu_hosting::scene_slots::{ScenePaintStep, SlotContent};
        if !matches!(&slot.content, SlotContent::Scene(scene) if scene.component_kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d) {
            return self.paint_slot_step(slot, cursor, draw, atlas, icons);
        }
        match cursor.bind(slot.node) {
            Ok(true) => {},
            Ok(false) => return ScenePaintStep::Pending,
            Err(_) => return ScenePaintStep::Fault,
        }
        let Some(effects) = output.get_mut::<CanvasMountedFrameEffects>() else { return ScenePaintStep::Fault };
        let viewport_height = draw.screen_height();
        let mut ctx = framework_widget_context(draw, None, atlas, icons, self.input, self.theme, self.scroll_offsets, self.collapsed_sections, self.open_selects, None, viewport_height);
        effects.paint_slot(slot, cursor, &mut ctx, grant, progress)
    }
}

/// 🧲️ Hands a World3d surface'''
candidate = candidate.replace(needle, hook, 1)
module = (ticket / 'canvas-mounted-frame-effects-dec13.rs').read_text().split('\n', 1)[1]
candidate += '\nmod canvas_mounted_frame_effects {\n' + module + '\n}\npub use canvas_mounted_frame_effects::{CanvasMountedFrameEffects, CanvasMountedPayload, CANVAS_FRAME_SLOTS};\n'
patch = ''.join(unified_diff(base.splitlines(keepends=True), candidate.splitlines(keepends=True), fromfile=str(source), tofile=str(source)))
(ticket / 'canvas-mounted-adapter-dec13.patch').write_text(patch)
output = ticket / '🗑️generated' / 'canvas-mounted-adapter-check.rs'
output.write_text(candidate)
try:
    subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--', '--edition=2024', '-Zunpretty=ast-tree', str(output)], check=True, stdout=subprocess.DEVNULL)
finally:
    output.unlink(missing_ok=True)
print('Mounted Canvas adapter: guarded source and Rust syntax verified')
