import argparse
from hashlib import sha256
import json
from pathlib import Path
import re

parser = argparse.ArgumentParser()
parser.add_argument("source_digest")
parser.add_argument("source", type=Path)
parser.add_argument("provenance", type=Path)
parser.add_argument("module", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()
source = args.source.resolve(strict=True)
provenance = args.provenance.resolve(strict=True)
module = args.module.resolve(strict=True)
raw = provenance.read_bytes()
native = json.loads(raw)
if not re.fullmatch(r"[a-f0-9]{64}", args.source_digest):
    raise ValueError("the retained checkout digest is required")
if native.get("schema") != "semio.cargo.provenance-receipt/v1" or Path(native["cwd"]) != source or native.get("status") != 0:
    raise ValueError("this compiler receipt does not identify a successful build from the retained checkout")
receipt = json.loads((module / "🧾️receipt.json").read_text())
component = receipt["wasmSha256"]
bridge = sha256((module / "🌉️bridge.js").read_bytes()).hexdigest()
pins = {}

def decode(value):
    return native["strings"][value] if isinstance(value, int) else value

for unit in native["units"]:
    message = unit["message"]
    if not any("/wasm32-wasip2/" in name.replace("\\", "/") for name in message.get("filenames", [])):
        continue
    for index in unit["inputs"]:
        path, kind, digest = map(decode, native["inputs"][index][:3])
        if kind != "file":
            continue
        path = path.replace("\\", "/")
        if path.startswith(source.as_posix() + "/"):
            relative = path.removeprefix(source.as_posix() + "/")
        else:
            staged = re.search(r"/s/bim-[^/]+/(.+)$", path)
            relative = staged[1] if staged else ""
        if relative.startswith("🌎️hub/🧩️compositions/🏙️bim/🧩️component/") and relative.endswith((".rs", "Cargo.toml")):
            pins.setdefault(relative, set()).add(digest)

source_pins = [
    {"path": path, "sha256": next(iter(hashes))}
    for path, hashes in sorted(pins.items())
    if len(hashes) == 1 and (source / path).is_file()
    and sha256((source / path).read_bytes()).hexdigest() in hashes
]
if not source_pins:
    raise ValueError("no matching BIM component source pins were found in the compiler receipt")
data = {
    "version": 1,
    "sourceDigest": args.source_digest,
    "sourceRoot": str(source),
    "provenance": str(provenance),
    "provenanceSha256": sha256(raw).hexdigest(),
    "componentSha256": component,
    "bridgeSha256": bridge,
    "sourcePins": source_pins[:32],
}
with args.output.open("x", encoding="utf-8") as output:
    json.dump(data, output, ensure_ascii=False, indent=2)
    output.write("\n")
