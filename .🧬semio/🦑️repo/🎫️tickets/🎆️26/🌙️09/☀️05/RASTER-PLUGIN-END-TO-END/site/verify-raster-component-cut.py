"""🧾️ Compares a published Raster component model and module with a held source cut."""

import hashlib
import json
import re
import sys
from pathlib import Path


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def sha(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def require(condition, message):
    """🧷️ Enforce exact component evidence even when Python runs optimized."""
    if not condition:
        raise ValueError(message)


held = Path(sys.argv[1]).resolve(strict=True)
browser = Path(sys.argv[2]).resolve(strict=True)
expected_cut = sys.argv[3]
require(len(sys.argv) == 4 or sys.argv[4:] == ["--model-only"], "Unknown component verification arguments")
model_only = len(sys.argv) == 5
require(re.fullmatch(r"[a-f0-9]{64}", expected_cut), "Expected Raster source cut must be a full lowercase SHA-256 digest")
require(load(held / ".snapshot.json")["digest"] == expected_cut, "Held Raster source cut differs from the requested cut")

models = []
for head_path in (browser / "component-models").glob("*/head.json"):
    head = load(head_path)
    model = head_path.parent / head["generation"]
    receipt = load(model / "🧾️receipt.json")
    if receipt["pluginId"] == "raster":
        models.append((head_path, head, model, receipt))
require(len(models) == 1, f"Expected one current Raster component, found {len(models)}")
head_path, head, model, receipt = models[0]
module = browser / "modules" / "🖨️raster"
require(receipt["profile"] == "release" and receipt["target"] == "wasm32-wasip2", "Raster component is not a browser release")

require(receipt["semanticDescriptorSha256"] == sha(model / "🛂️.descriptor.semio"), "Raster model descriptor digest differs")
require((model / "📦️component.wasm").stat().st_size == receipt["wasmBytes"], "Raster component Wasm length differs")
require(sha(model / "📦️component.wasm") == receipt["wasmSha256"], "Raster component Wasm digest differs")

roster = load(model / "🧾️sources.json")
require(roster["sourceTreeDigest"] == receipt["sourceTreeDigest"], "Raster source roster and receipt differ")
recorded = dict(roster["rows"])
require(recorded and len(recorded) == len(roster["rows"]), "Raster source roster is empty or has duplicate paths")

published = Path("🌎️hub/🧩️compositions/🖨️raster/🧩️component")
descriptor_names = ("🔣️.json", "🛂️.descriptor.semio")
for name in descriptor_names:
    require((published / name).as_posix() not in recorded, f"A generated Raster descriptor is a compiler input: {name}")
with (held / ".snapshot.rows").open(encoding="utf-8") as entries:
    matching = {}
    for entry in entries:
        kind, path, digest, *_ = entry.rstrip("\n").split("\t", 3)
        if path in recorded:
            matching[path] = (kind, digest)
mismatch = [
    path for path, digest in recorded.items()
    if (path in matching if digest is None else matching.get(path) != ("f", digest))
]
require(not mismatch, f"{len(mismatch)} source rows differ: {mismatch[:10]}")
for name in descriptor_names:
    require((published / name).read_bytes() == (model / name).read_bytes(), f"Published Raster descriptor differs: {name}")
require(load(head_path) == head, "Raster model changed during verification")
if not model_only:
    require(receipt == load(module / "🧾️receipt.json"), "Raster module and model receipts differ")
    require(load(module / "🔣️.json") == load(model / "🔣️.json"), "Raster browser descriptor differs from the model descriptor")
    require((module / "🛂️.descriptor.semio").read_bytes() == (model / "🛂️.descriptor.semio").read_bytes(), "Raster browser semantic descriptor differs from the model")
    transpile = load(module / "🧾️transpile.json")
    require(transpile["optimization"] == "applied", "Raster browser optimization was not applied")
    require(transpile["rawComponentSha256"] == receipt["wasmSha256"], "Raster optimizer input differs from the release component")
    require(load(head_path) == head and load(module / "🧾️receipt.json") == receipt, "Raster component changed during verification")
print(json.dumps({
    "heldCut": expected_cut, "component": str(model), "module": None if model_only else str(module),
    "wasmSha256": receipt["wasmSha256"], "sourceRows": len(recorded), "sourceTreeDigest": receipt["sourceTreeDigest"],
}, ensure_ascii=False))
