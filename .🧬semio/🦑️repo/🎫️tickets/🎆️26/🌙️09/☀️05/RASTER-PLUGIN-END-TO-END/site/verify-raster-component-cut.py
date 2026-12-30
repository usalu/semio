"""🧾️ Compares a published Raster component model and module with a held source cut."""

import hashlib
import json
import sys
from pathlib import Path


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def sha(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


held = Path(sys.argv[1]).resolve(strict=True)
browser = Path(sys.argv[2]).resolve(strict=True)
expected_cut = sys.argv[3]
assert load(held / ".snapshot.json")["digest"] == expected_cut

models = []
for head_path in (browser / "component-models").glob("*/head.json"):
    head = load(head_path)
    model = head_path.parent / head["generation"]
    receipt = load(model / "🧾️receipt.json")
    if receipt["pluginId"] == "raster":
        models.append((head_path, head, model, receipt))
assert len(models) == 1, f"Expected one current Raster component, found {len(models)}"
head_path, head, model, receipt = models[0]
module = browser / "modules" / "🖨️raster"
assert receipt == load(module / "🧾️receipt.json")
assert receipt["profile"] == "release" and receipt["target"] == "wasm32-wasip2"

authored = held / "🌎️hub/🧩️compositions/🖨️raster/🧩️component"
for name in ("🔣️.json", "🛂️.descriptor.semio"):
    assert (authored / name).read_bytes() == (model / name).read_bytes(), f"Canonical descriptor differs: {name}"
assert receipt["semanticDescriptorSha256"] == sha(model / "🛂️.descriptor.semio")
assert (module / "🛂️.descriptor.semio").read_bytes() == (model / "🛂️.descriptor.semio").read_bytes()
assert (model / "📦️component.wasm").stat().st_size == receipt["wasmBytes"]
assert sha(model / "📦️component.wasm") == receipt["wasmSha256"]

roster = load(model / "🧾️sources.json")
assert roster["sourceTreeDigest"] == receipt["sourceTreeDigest"]
recorded = dict(roster["rows"])
assert len(recorded) == len(roster["rows"])
with (held / ".snapshot.rows").open(encoding="utf-8") as entries:
    matching = {}
    for entry in entries:
        kind, path, digest, *_ = entry.rstrip("\n").split("\t", 3)
        if path in recorded and kind == "f":
            matching[path] = digest
mismatch = [path for path, digest in recorded.items() if matching.get(path) != digest]
assert not mismatch, f"{len(mismatch)} source rows differ: {mismatch[:10]}"
assert load(module / "🧾️transpile.json")["optimization"] == "applied"
assert load(head_path) == head and load(module / "🧾️receipt.json") == receipt
print(json.dumps({"heldCut": expected_cut, "component": str(model), "module": str(module), "wasmSha256": receipt["wasmSha256"], "sourceRows": len(recorded), "sourceTreeDigest": receipt["sourceTreeDigest"]}, ensure_ascii=False))
