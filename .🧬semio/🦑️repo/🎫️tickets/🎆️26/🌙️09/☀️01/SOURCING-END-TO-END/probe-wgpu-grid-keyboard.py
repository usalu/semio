"""Check the exact native Grid navigation and merge against the shared fixture."""
import json
from pathlib import Path
import subprocess

ticket = Path(__file__).parent
host = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost")
source = (host / "🎯️targets/🧊️wgpu/🦀️.rs").read_text()
fixture = json.loads((host / "🧪️tests/🧫️fixtures/⌨️grid-selection.json").read_text())
count = len({row.get("interactionId", row["id"]) for row in fixture["instances"] if not (row.get("disabled") or row.get("provisional"))})
functions = []
for name in ("move_index", "merge_mode"):
    start = source.index(f"pub fn {name}(")
    end = source.index("\n}", start) + 2
    functions.append(source[start:end])
checks = [f"let count = {count};", "let mut index = 0;"]
for step in fixture["keyboardSequence"]:
    key = json.dumps(step["key"])
    if "merge" in step:
        shift, ctrl = (str(step.get(name, False)).lower() for name in ("shift", "ctrl"))
        expected = json.dumps(step["merge"])
        checks.append(f"assert_eq!(move_index(index, count, {key}), None);")
        checks.append(f"assert_eq!(merge_mode(None, {shift}, {ctrl}), {expected});")
    else:
        checks.append(f"index = move_index(index, count, {key}).unwrap();")
    checks.append(f'assert_eq!(index, {step["index"]});')
out = ticket / "🗑️generated" / "native-dec10"
out.mkdir(parents=True, exist_ok=True)
program = out / "wgpu-grid-keys.rs"
binary = out / "wgpu-grid-keys"
program.write_text("\n".join([*functions, "fn main() {", *checks, "}"]))
rustc = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
subprocess.run([rustc, "--edition=2024", "-o", binary, program], check=True)
subprocess.run([binary.resolve()], check=True)
print(f"Extracted WGPU Rust navigation and merge: {len(fixture['keyboardSequence'])} shared cases passed")
