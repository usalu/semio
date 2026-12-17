"""🧾 Verify the locally published Draw artifact bytes and identify staged source differences."""
import hashlib
import json
import re
from pathlib import Path, PurePosixPath
import zipfile

ticket = Path(__file__).parent
root = Path(".cache/b/p/m/browser/prototype")
model_base = root / "component-models/285067b377def16ed6e8c388"
browser = root / "modules/🖍️draw"
head = (model_base / "head.json").read_bytes()
model = model_base / json.loads(head)["generation"]
receipt_bytes = (model / "🧾️receipt.json").read_bytes()
assert receipt_bytes == (browser / "🧾️receipt.json").read_bytes()
receipt = json.loads(receipt_bytes)
assert receipt["pluginId"] == "draw" and receipt["profile"] == "prototype"
source_bytes = (model / "🧾️sources.json").read_bytes()
assert source_bytes == (browser / "🧾️sources.json").read_bytes()
source = json.loads(source_bytes)
assert len(dict(source["rows"])) == len(source["rows"])
source_digest = hashlib.sha256(json.dumps(source["rows"], ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()
assert source_digest == source["sourceTreeDigest"] == receipt["sourceTreeDigest"]
transpile_bytes = (browser / "🧾️transpile.json").read_bytes()
transpile = json.loads(transpile_bytes)
assert hashlib.sha256(receipt_bytes).hexdigest() == transpile["componentReceiptSha256"]
assert receipt["wasmSha256"] == transpile["rawComponentSha256"] == transpile["transpile"]["key"]["inputs"]["component"]
with (model / "📦️component.wasm").open("rb") as stream:
    assert stream.read(8) == bytes.fromhex("0061736d0d000100")
    stream.seek(0)
    assert hashlib.file_digest(stream, "sha256").hexdigest() == receipt["wasmSha256"]
assert (model / "📦️component.wasm").stat().st_size == receipt["wasmBytes"]
for row in transpile["transpile"]["files"]:
    path = PurePosixPath(row["path"])
    assert not path.is_absolute() and ".." not in path.parts
    file = browser / path
    assert file.is_file() and not file.is_symlink(), path
    if row["path"] == "semio_hub_draw_component.js":
        relocated = file.read_text()
        prefix = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/"
        pattern = r"(from [\x27\x22])" + re.escape(prefix) + r"([\w-]+)\.js"
        restored, replacements = re.subn(pattern, lambda match: match[1] + "@bytecodealliance/preview2-shim/" + match[2], relocated)
        assert replacements == 4 and len(restored.encode()) == row["bytes"], path
        assert hashlib.sha256(restored.encode()).hexdigest() == row["sha256"], path
    else:
        assert file.stat().st_size == row["bytes"], path
        with file.open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == row["sha256"], path
assert head == (model_base / "head.json").read_bytes()
assert receipt_bytes == (browser / "🧾️receipt.json").read_bytes()
assert transpile_bytes == (browser / "🧾️transpile.json").read_bytes()

published = dict(source["rows"])
results = {}
for artifact in (
    "draw-mounted-composite-dec12.zip",
    "draw-plugin-archive-frontier-r2-dec12.zip",
):
    with zipfile.ZipFile(ticket / "🗑️generated" / artifact) as archive:
        members = {n.removeprefix("tree/"): hashlib.sha256(archive.read(n)).hexdigest() for n in archive.namelist() if n.startswith("tree/")}
        comparison = {"exact": [], "different": [], "uncaptured": []}
        for path, digest in members.items():
            status = "exact" if published.get(path) == digest else "different" if published.get(path) else "uncaptured"
            comparison[status].append(path)
        results[artifact] = comparison
print(json.dumps({
    "component": receipt["wasmSha256"],
    "sourceTreeDigest": source_digest,
    "sourceRows": len(published),
    "transpileFiles": len(transpile["transpile"]["files"]),
    "stages": results,
}, ensure_ascii=False, indent=2))
