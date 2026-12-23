"""🧩️ Puts the trace-lane edits of the content page law into a framework tree: `stage.py <root> red|green`."""
import sys, pathlib
root, state = sys.argv[1], sys.argv[2]
P = root + "/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
def sub(path, old, new):
    text = open(path, encoding="utf-8").read()
    if new and new in text:
        return
    assert text.count(old) >= 1, (path, old[:60])
    open(path, "w", encoding="utf-8").write(text.replace(old, new, 1))
window = P + "/🪟️window/🦀️.rs"
if state == "green" and "fn trace_reserve" not in open(window, encoding="utf-8").read():
    text = open(window, encoding="utf-8").read()
    start = text.find("/// 📼️ Longest trace lane text")
    if start >= 0:
        open(window, "w", encoding="utf-8").write(text[:start] + text[text.index("/// 🧮️ The credits one publication", start):])
    room = pathlib.Path(__file__).with_name("🐍️content-page-room.py").read_text(encoding="utf-8").replace("root=sys.argv[1]", "root=" + repr(root))
    exec(room, {})
constant = "/// 📼️ Longest trace lane text the host appends to a scene surface after its window has rendered it: one full delta, base64url encoded.\npub const TOOL_RUN_TRACE_LANE_TEXT_BYTES: usize = semio_framework_tool_run::TOOL_RUN_TRACE_PAGE_BYTES_MAX.div_ceil(3) * 4;\n\n"
anchor = "/// 📎️ What the trace lane of a scene" if state == "green" else "/// 🧮️ The credits one publication"
if "pub const TOOL_RUN_TRACE_LANE_TEXT_BYTES" not in open(window, encoding="utf-8").read():
    sub(window, anchor, constant + anchor)
spend = "        room.spend(trace_reserve(schema)?);\n"
body = open(window, encoding="utf-8").read()
if "fn trace_reserve" in body and state == "red":
    open(window, "w", encoding="utf-8").write(body.replace(spend, ""))
elif "fn trace_reserve" in body and spend not in body:
    sub(window, "        Ok(room)\n", spend + "        Ok(room)\n")
cargo = P + "/🪟️window/📦️packages/🦀️rust/Cargo.toml"
if "semio-framework-tool-run = " not in open(cargo, encoding="utf-8").read():
    sub(cargo, "[dependencies]\n", '[dependencies]\nsemio-framework-tool-run = { path = "../../../../../../../🔨️modules/⏯️tool-run/📦️packages/🦀️rust" }\n')
library = P + "/🦀️.rs"
if "TOOL_RUN_TRACE_LANE_TEXT_BYTES" not in open(library, encoding="utf-8").read():
    sub(library, "    scene_surface_within_credits,\n", "    scene_surface_within_credits,\n    TOOL_RUN_TRACE_LANE_TEXT_BYTES,\n")
if "inject_tool_run_trace_lane_into, tool_run_scene_surface};" not in open(library, encoding="utf-8").read():
    sub(library, "pub use app::{FRAMEWORK_TOOL_RUN_BODY_KEY", "pub use semio_plugin_tool_run::{inject_tool_run_trace_lane_into, tool_run_scene_surface};\npub use app::{FRAMEWORK_TOOL_RUN_BODY_KEY")
panel = P + "/⏯️tool-run/🪧️panel-groups/🦀️.rs"
if state == "green" and "tool-run-panel.attempts" not in open(panel, encoding="utf-8").read():
    attempts = pathlib.Path(__file__).with_name("🐍️content-page-attempts.py").read_text(encoding="utf-8").replace("root=sys.argv[1]", "root=" + repr(root))
    exec(attempts, {"sys": sys})
