import argparse
from pathlib import Path
import hashlib
import json
import urllib.parse
import urllib.request

parser = argparse.ArgumentParser()
parser.add_argument("port", type=int, nargs="?")
parser.add_argument("--generation")
parser.add_argument("--verify-current-owners", action="store_true")
arguments = parser.parse_args()

workspace = Path.cwd()
model_root = workspace / ".cache/b/p/m/browser/prototype/component-models/76f9c4358ca90be0d3e5e166"
generation = arguments.generation or json.loads((model_root / "head.json").read_bytes())["generation"]
assert len(generation) == 24 and all(digit in "0123456789abcdef" for digit in generation), generation
assert generation != "afdf553345bfc768f11610bb", "The published Raster guest is still the earlier generation"
root = model_root / generation
receipt = json.loads((root / "🧾️receipt.json").read_bytes())
sources = json.loads((root / "🧾️sources.json").read_bytes())
assert receipt["pluginId"] == "raster" and receipt["target"] == "wasm32-wasip2"
assert sources["sourceTreeDigest"] == receipt["sourceTreeDigest"]
recorded = dict(sources["rows"])
plugin = workspace / "✏️s/🔌️plugins/🖨️raster"
required = (
    "🖌️repaint-canvas/🦀️.rs",
    "🌲️layer-tree-apply/🦀️.rs",
    "🔲write-pixel-region/🦀️.rs",
    "✏️editor/📤️export/🦀️.rs",
    "✏️editor/🧰️scene-helpers/🦀️.rs",
    "📦️coverage/🧵️builder/🦀️.rs",
)
if arguments.verify_current_owners:
    required += (
        "🔲write-pixel-region/🧬️schema/🔣️.json",
        "🥞️flatten-layers/🦀️.rs",
        "🧩️mutation-candidate/🦀️.rs",
        "🎭️mask-from-selection/🧬️schema/🔣️.json",
        "✏️editor/🧵️retained-commands/🦀️.rs",
        "✏️editor/🖥️app/🦀️.rs",
    )
for pattern in required:
    [file] = list(plugin.rglob(pattern))
    relative = file.relative_to(workspace).as_posix()
    assert recorded[relative] == hashlib.sha256(file.read_bytes()).hexdigest(), relative

shared_sources = {
    "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs":
        "5a84ab67e9ce662b4e514cdcbf138ae8384f5c5b18ccf4b6c35dc83a10e7aa36",
    "🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/🦀️.rs":
        "b6c01012ab091270935b358eefbacdf55e84be27a51a0f89903afa54ac8c37b5",
}
for path, expected in shared_sources.items():
    if arguments.verify_current_owners:
        expected = hashlib.sha256((workspace / path).read_bytes()).hexdigest()
    assert recorded[path] == expected, path

wasm = root / "📦️component.wasm"
digest = hashlib.sha256()
with wasm.open("rb") as source:
    for chunk in iter(lambda: source.read(1024 * 1024), b""):
        digest.update(chunk)
assert wasm.stat().st_size == receipt["wasmBytes"]
assert digest.hexdigest() == receipt["wasmSha256"]

if arguments.port is not None:
    port = arguments.port
    path = urllib.parse.quote("/🔌️plugin-modules/🖨️raster/🧾️receipt.json", safe="/")
    with urllib.request.urlopen(f"http://127.0.0.1:{port}{path}", timeout=15) as result:
        assert json.load(result) == receipt, "The browser server returned a different component receipt"

print(json.dumps({"generation": generation, **receipt}))
