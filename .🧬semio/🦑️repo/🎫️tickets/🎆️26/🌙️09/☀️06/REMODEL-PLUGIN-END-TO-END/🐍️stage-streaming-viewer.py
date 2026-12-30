"""🎚️ Stage the existing bounded memory stream and the independent Viewer photo control."""
import argparse
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("live", type=Path)
parser.add_argument("pinned", type=Path)
parser.add_argument("remodel", type=Path)
parser.add_argument("--apply", action="store_true")
args = parser.parse_args()

grant = Path("🧰️framework/🔨️modules/⏱️trace/🧮️memory/🎚️grant/🟦️.ts")
worker = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts")
viewer = args.remodel / "👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️model"
writes = {}

def exact(source, old, new):
    if new in source:
        return source
    if source.count(old) != 1:
        raise ValueError(f"Expected one anchor {old!r}, found {source.count(old)}")
    return source.replace(old, new)

def change(relative, old, new):
    path = args.pinned / relative
    source = writes.get(path)
    if source is None:
        source = path.read_text()
    writes[path] = exact(source, old, new)

implementation = (args.live / grant).read_text()
start = implementation.index("/** 🪚️ Rewrites a core memory section")
end = implementation.index("/** 🎫️ The `quotas` value", start)
target = args.pinned / grant
pinned_grant = target.read_text()
if "export function grantWasmMemoryStreamV1(" not in pinned_grant:
    writes[target] = pinned_grant.rstrip() + "\n\n" + implementation[start:end].rstrip() + "\n"

change(worker, "import { setWasmMemoryMaximumV1 }", "import { grantWasmMemoryStreamV1 }")
change(worker, "const setWasmMemoryMaximum = ${setWasmMemoryMaximumV1.toString()};", "const grantWasmMemoryStream = ${grantWasmMemoryStreamV1.toString()};")
change(
    worker,
    "async (bytes) => WebAssembly.compile(setWasmMemoryMaximum(new Uint8Array(await bytes.arrayBuffer()), memoryBytes))",
    'async (bytes) => WebAssembly.compileStreaming(new Response(grantWasmMemoryStream(bytes.body, memoryBytes), { headers: { "content-type": "application/wasm" } }))',
)
change(viewer / "🦀️.rs", '                layer("cameras", "camera", name("Cameras", "Kameras"), show.cameras),', '                layer("cameras", "camera", name("Cameras", "Kameras"), show.cameras),\n                layer("photos", "image", name("Photos", "Fotos"), show.photos),')
change(viewer / "🦀️.rs", "if show.cameras && requests.is_some_and(semio_plugin::WindowResourceRequests::receives_content)", "if show.photos && requests.is_some_and(semio_plugin::WindowResourceRequests::receives_content)")
for relative in ("🎚️config/🦀️.rs", "🧪️tests/🔬️unit/🦀️.rs"):
    path = viewer / relative
    writes[args.pinned / path] = (args.live / path).read_text()

for path, body in writes.items():
    if args.apply:
        path.write_text(body)
    print("Staged" if args.apply else "Validated", path.relative_to(args.pinned))
