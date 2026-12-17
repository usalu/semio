from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
from base64 import b64decode
import json

root = Path(__file__).parent
archive = root / "🗑️generated/draw-editor-source-address-fusion-dec13.zip"
digest = lambda b: sha256(b).hexdigest()
assert digest(archive.read_bytes()) == "ea0d82b36468c5919ac90a18f593c38c48aa30a1410da5b7a9046ffa2bd4628e"
with ZipFile(archive) as z:
    names = [n for n in z.namelist() if "/🗂️layers-session/🟦️.ts" in n]
    assert len(names) == 1
    session = z.read(names[0]).decode()
assert "[...(layer.segments as unknown[])]" in session
assert "hitLayerAt(this.parseLayers()" in session
assert "paintCompositedLayers(ctx,layers" in session
deps = json.loads((root / "🗑️generated/editor-peer-frame-deps-dec13.json").read_text())
for name, expected in (("local-select", "72fcadf2e324599083a3f314fc61c417bb835cf9e808282fb87bbd07ab736e4f"), ("layer-paint", "0e9f57d0ec981f73b6af54128027d922435fbf9f6a6ad650296bf56139aeefbc")):
    assert digest(b64decode(deps[name]["bytes"])) == expected
local = b64decode(deps["local-select"]["bytes"]).decode()
assert 'layer.kind === "circle"' in local and 'layer.kind === "line"' in local
assert "layer.segments" not in local
painter = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts")
geometry = Path("🧰️framework/🔨️modules/◻️2d/🟦️.ts")
assert digest(painter.read_bytes()) == "967d35f77a178aa45b4cc7911a94c7b1906986d5855fd629806ed715ad085cc4"
assert digest(geometry.read_bytes()) == "8500e7d0a80fa2db5d675ff98c75db86fa0ca8ce1c933f36e300d49a2aebc01b"
assert "new Path2D(pathSegmentsToSvgD(segments))" in painter.read_text()
assert "for (const segment of segments)" in geometry.read_text()
print("pinned React sparse segment seam verified")
