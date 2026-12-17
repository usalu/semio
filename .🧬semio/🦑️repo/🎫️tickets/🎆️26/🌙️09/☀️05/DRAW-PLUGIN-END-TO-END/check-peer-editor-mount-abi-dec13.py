"""🖼 Type-check the exact peer Editor Canvas body against the cached native ABI."""
from hashlib import sha256
from pathlib import Path
import sys
ticket = Path(__file__).parent.resolve()
archive = ticket / "🗑️generated/draw-editor-mounted-peer-dec13.zip"
assert sha256(archive.read_bytes()).hexdigest() == "b1ab0ea3d130de2ca0bc57abc6380e2238f6c933ec47309e8ac548564260dba4"
runner = ticket / "check-draw-mounted-surface-native-dec12.py"
body = runner.read_text()
a = 'inputs = ("draw-release-verification-dec12.zip", "draw-mounted-surface-callers-dec12.zip")'
assert body.count(a) == 1
body = body.replace(a, 'inputs = ("draw-editor-mounted-peer-dec13.zip",)')
a = 'out = generated / f"surface-native-{role}"'
assert body.count(a) == 1
body = body.replace(a, 'out = generated / "ec"')
role = sys.argv[1]
assert role in ("editor","editor-canvas")
a = 'scene_abi and crate in ("semio_s_artifact_draw_drawing_scene", "semio_s_artifact_draw_drawing_scene_paint", "semio_s_artifact_draw_drawing_scene_mounted")'
assert body.count(a)==1
body = body.replace(a, 'scene_abi and (crate in ("semio_s_artifact_draw_drawing_scene", "semio_s_artifact_draw_drawing_scene_paint", "semio_s_artifact_draw_drawing_scene_mounted") or (scene_abi / f"lib{crate}.rmeta").is_file())')
a = '        artifact = scene_abi / f"lib{crate}.rmeta"'
assert body.count(a)==1
body = body.replace(a, a + '\n        if not artifact.is_file(): artifact = scene_abi / f"lib{crate}.rlib"')
sys.argv = [str(runner), role]
exec(compile(body, str(runner), "exec"), {"__file__":str(runner),"__name__":"__main__"})
