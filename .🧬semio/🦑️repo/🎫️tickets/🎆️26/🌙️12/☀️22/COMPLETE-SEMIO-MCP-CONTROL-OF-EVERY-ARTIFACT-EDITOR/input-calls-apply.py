#!/usr/bin/env python3
"""🔬️Puts the input-call counter (behind SEMIO_GUEST_PROFILE) into the gateway's poll session in the build copy. `--check`, `--list`, `--to DIR`."""
import pathlib, sys

LIVE = pathlib.Path("/Users/ueli/Documents/semio")
COPY = pathlib.Path(sys.argv[sys.argv.index("--to") + 1]) if "--to" in sys.argv else LIVE / ".cache/native-mcp/src"
F = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🦀️.rs"
if "--list" in sys.argv:
    print(F); sys.exit()
s = (COPY / F).read_text()
if "fn count_input_call" not in s:
    live = (LIVE / F).read_text()
    helper = live[live.index("/// 🔬️ Behind `SEMIO_GUEST_PROFILE`, prints how many guest calls"):]
    helper = helper[:helper.index("\n}\n") + 3] + "\n"
    old = "                if self.unit.progress().is_some() { self.input_progress_pending = true; }\n                match status {"
    at = s.index("pub enum Phase {")
    at = s.rfind("\n#[", 0, at) + 1
    if s.count(old) != 1:
        sys.exit(f"anchor {s.count(old)} times in {F}")
    s = s[:at] + helper + s[at:].replace(old, old.replace("\n                match status {", "\n                count_input_call(matches!(status, GuestRelayUnitStatus::Complete), self.input_progress_pending);\n                match status {"))
if "--check" not in sys.argv:
    (COPY / F).write_text(s)
print("anchors hold" if "--check" in sys.argv else "applied")
