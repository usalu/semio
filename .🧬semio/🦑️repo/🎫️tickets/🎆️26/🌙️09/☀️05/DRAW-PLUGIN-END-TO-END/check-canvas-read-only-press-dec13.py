"""🧪 Run exact presented pan bridge functions with a controllable window and command pump."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
stage = generated / "wgpu-canvas-read-only-press-checked-dec13.zip"
assert sha256(stage.read_bytes()).hexdigest() == "7e1aaeec11beed315f8b167cdc0a877134abba52b44ac5a46fefd5cfefa07232"
with ZipFile(stage) as archive:
    def source(suffix):
        name, = (name for name in archive.namelist() if name.endswith(suffix))
        return archive.read(name).decode()
    dispatch = source("📕️close-scene-pointer-and-dispatch/🦀️.rs")
    commands = source("📋️receipts-drop-and-clipboard/🦀️.rs")
    intents = source("🎬️scene-intents-and-clipboard/🦀️.rs")
    pointer = source("⌨️scene-input/🦀️.rs")
    interaction = source("🖱️scene-interaction/🦀️.rs")
    shell = source("♿️access-and-routing/🦀️.rs")

router_call = generated / "wgpu-canvas-read-only-scene-only-call-dec13.zip"
assert sha256(router_call.read_bytes()).hexdigest() == "ac1384f0a8b48f8fea8a286f54f4d5ba338d4a14b6acd21fb2e478acffc943a3"
with ZipFile(router_call) as archive:
    change = json.loads(archive.read("stage.json"))
    for source, suffix in ((dispatch, "📕️close-scene-pointer-and-dispatch/🦀️.rs"), (shell, "♿️access-and-routing/🦀️.rs")):
        path, = (path for path in change["bases"] if path.endswith(suffix))
        assert change["dependencies"][path] == sha256(source.encode()).hexdigest()
        if path.endswith("♿️access-and-routing/🦀️.rs"):
            shell = archive.read("tree/" + path).decode()
        else:
            dispatch = archive.read("tree/" + path).decode()
assert "down && !read_only_canvas_press && !canvas_target_changed" in shell

def between(text, first, last):
    i = text.index(first)
    return text[i:text.index(last, i)]

assert shell.index("self.open_context_menu(body.x + local_x") < shell.index("let read_only_canvas_press")
assert "read_only_canvas_pan: true, .. } => semio_renderer_wgpu_scene_render::canvas_read_only_pan_pointer_down_into(" in interaction
assert "if down && button == 0 && !read_only_pan" in pointer
assert "if down { read_only_pan || button == 1" in pointer

cases = json.loads((ticket / "canvas-read-only-press-cases-dec13.json").read_text())
with sqlite3.connect(":memory:") as db:
    oracle = """
       with press(tool, kind, button, node, win, epoch, offset, hit, closing) as (values(?,?,?,?,?,?,?,?,?)),
            admission as (select *, kind='canvas' and button='primary' and hit as probe from press),
            route as (select *, probe and tool='transformMove' as dispatch from admission)
       select dispatch and node=1 and win='owned' and epoch='none' and not offset and not closing, probe, dispatch from route
    """
    for row in cases:
        assert db.execute(oracle, row[:9]).fetchone() == tuple(row[9:])
    print("SQLite", sqlite3.sqlite_version, "independently checked", len(cases), "read-only press cases", flush=True)

rows = "".join("(" + ",".join(json.dumps(value) for value in row) + "),\n" for row in cases)
constant = "const CASES: [(&str, &str, &str, u32, &str, &str, bool, bool, bool, bool, u32, u32); " + str(len(cases)) + "] = [\n" + rows + "];\n"
body = (ticket / "canvas-read-only-press-native-dec13.rs").read_text()
body = body.replace("INTENT\n", between(intents, "#[derive(Clone, Copy)]", "pub struct SceneInteractionIntent"))
body = body.replace("    WITNESS\n", between(commands, "#[derive(Clone, Copy)]\npub(super) struct ReadOnlyCanvasPanPress", "pub(super) fn apply_ui_commands_with_canvas_pan"))
body = body.replace("    SCENE_COMMAND\n", between(commands, "pub fn pointer_button_code", "/// 🎬️") + between(commands, "fn apply_scene_ui_command_with_canvas_pan", "//#endregion RetainedEngineCutover"))
body = body.replace(" DISPATCH }", "\n" + between(dispatch, "pub fn dispatch_presented_ui_pointer_event", "//#endregion RetainedEngineCutover") + "}")
body += constant

out = generated / "crp"
out.mkdir(exist_ok=True)
entry = out / "bridge.rs"
binary = out / "bridge"
entry.write_text(body)
subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "-Awarnings", "--test",
                "-C", "debuginfo=0", str(entry), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
