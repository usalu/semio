"""🧩 Compose the measured partial close into the guarded product painter draft."""
from pathlib import Path
from difflib import unified_diff
import runpy
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).resolve().parent
step = runpy.run_path(str(ticket / 'stage-wgpu-group-stepped-painter-dec13.py'))
base, painter, source = step['previous']['base'], step['candidate'], step['source']
painter += '\n' + (ticket / 'canvas-painter-close-dec13.rs').read_text().split('\n', 1)[1]
patch = ''.join(unified_diff(base.splitlines(keepends=True), painter.splitlines(keepends=True), fromfile=str(source), tofile=str(source)))
old = (ticket / 'wgpu-group-stepped-painter-dec13.patch').read_text()
marker = '\n--- ' + str(step['previous']['state'])
assert old.count(marker) == 1
patch += old[old.index(marker) + 1:]
patch = patch.replace('render_canvas_shape_fill, CanvasGroupPainter, CanvasCandidatePaintError,', 'render_canvas_shape_fill, CanvasGroupPainter, CanvasCandidatePaintError, CanvasPainterClose, CanvasPainterCloseError, CanvasPainterCloseStep,')
patch = patch.replace('CanvasGroup, CanvasScope, CanvasScopeError, CanvasScopeIdentity, CanvasScopeOp, canvas_scope_plan,', 'CanvasGroup, CanvasScope, CanvasScopeError, CanvasScopeIdentity, CanvasScopeOp, canvas_scope_plan, CanvasLayerRetirement, CanvasLayerRetirementBlocker,')
with ZipFile(ticket / '🗑️generated' / 'wgpu-group-scopes-dec13.zip') as archive:
    wire_name, = [name for name in archive.namelist() if name.endswith('editor-ink-gumball-and-canvas-layer-wire/🦀️.rs')]
    wire_base = archive.read(wire_name).decode()
wire = Path(wire_name.removeprefix('tree/'))
wire_candidate = wire_base + '\n' + (ticket / 'canvas-layer-retirement-dec13.rs').read_text().split('\n', 1)[1]
patch += ''.join(unified_diff(wire_base.splitlines(keepends=True), wire_candidate.splitlines(keepends=True), fromfile=str(wire), tofile=str(wire)))
root = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎨️scene-canvas2d/🦀️.rs')
root_base = root.read_text()
root_candidate = root_base
for name, filename in [('scope_retirement','canvas-scope-plan-retirement-dec13.rs'), ('group_retirement','canvas-group-list-retirement-dec13.rs'), ('source_retirement','canvas-source-list-retirement-dec13.rs'), ('field_retirement','canvas-layer-field-retirement-dec13.rs'), ('parts_retirement','canvas-painter-retirement-parts-dec13.rs')]:
    body = (ticket / filename).read_text().split('\n', 1)[1]
    root_candidate += '\nmod ' + name + ' {\n' + body + '\n}\n'
root_candidate += '\nmod raster_retirement { pub use crate::canvas2d::raster_retirement::*; }\n'
patch += ''.join(unified_diff(root_base.splitlines(keepends=True), root_candidate.splitlines(keepends=True), fromfile=str(root), tofile=str(root)))
packet = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🪣️packet-image-and-blend/🦀️.rs')
packet_base = packet.read_text()
packet_candidate = packet_base + '\npub(crate) mod raster_retirement {\nuse super::*;\n' + (ticket / 'canvas-raster-requests-retirement-dec13.rs').read_text().split('\n', 1)[1] + '\n}\n'
patch += ''.join(unified_diff(packet_base.splitlines(keepends=True), packet_candidate.splitlines(keepends=True), fromfile=str(packet), tofile=str(packet)))
canvas = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🦀️.rs')
canvas_base = canvas.read_text()
canvas_candidate = canvas_base + '\npub(crate) use packet_image_and_blend::raster_retirement;\n'
patch += ''.join(unified_diff(canvas_base.splitlines(keepends=True), canvas_candidate.splitlines(keepends=True), fromfile=str(canvas), tofile=str(canvas)))
(ticket / 'canvas-painter-close-dec13.patch').write_text(patch)
for index, text in enumerate((painter, root_candidate, packet_candidate, canvas_candidate, wire_candidate)):
    output = ticket / '🗑️generated' / f'canvas-close-parse-{index}.rs'
    output.write_text(text)
    try:
        subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--', '--edition=2024', '-Zunpretty=ast-tree', str(output)], check=True, stdout=subprocess.DEVNULL)
    finally:
        output.unlink(missing_ok=True)
print('Canvas painter typed close: five composed source paths passed Rust parsing')
