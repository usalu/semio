"""📐 Stage the Draw artboard text cursor with one lookup per visited chunk."""
from pathlib import Path
import hashlib
import json
import zipfile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = generated / "draw-mounted-composite-test-dec12.zip"
assert hashlib.sha256(source.read_bytes()).hexdigest() == "219bab9d655efbb2364cb27771c385b125d975c6f736f96a1eea76c7272a4b95"
with zipfile.ZipFile(source) as archive:
    files = {path: archive.read(path) for path in archive.namelist()}
path = next(name for name in files if name.endswith("/📐artboard-work/🦀️.rs"))
assert hashlib.sha256(files[path]).hexdigest() == "f50cdc687ca5c4d68d76164fb8e539bef316d8c6216015a3ad96699eb6d85811"
body = files[path].decode()
start = body.index("                for _ in 0..64 {")
end = body.index("                    let width", start)
body = body[:start] + "                if self.measure_text_turn(&text.content) {\n" + body[end:]
start = body.index("    pub(super) fn step(")
body = body[:start] + (ticket / "draw-artboard-text-advance-dec12.rs").read_text() + "\n" + body[start:]
start = body.index("\n}\n\nimpl ArtboardWork")
body = body[:start] + (ticket / "draw-artboard-text-advance-test-dec12.rs").read_text() + body[start:]
files[path] = body.encode()
target = "draw-mounted-composite-text-dec12"
manifest = json.loads(files["stage.json"])
manifest["id"] = target
files["stage.json"] = json.dumps(manifest, ensure_ascii=False).encode()
destination = generated / (target + ".zip")
with zipfile.ZipFile(destination, "x") as archive:
    for name, value in files.items():
        archive.writestr(zipfile.ZipInfo(name), value, compress_type=zipfile.ZIP_DEFLATED)
print(target, hashlib.sha256(destination.read_bytes()).hexdigest())
