"""🔐️ Check custody of the held Architect proof module and its packed cores."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("run")
parser.add_argument("capture", type=Path)
parser.add_argument("module", type=Path)
parser.add_argument("--site", type=Path)
args = parser.parse_args()
capture = args.capture.resolve(strict=True)
module = args.module.resolve(strict=True)
ticket = Path(__file__).parent
run = Path(".cache/f/runs") / args.run
record = json.loads((run / "run.json").read_text())
assert record["id"] == args.run and record["state"] == "finished" and record["exitCode"] == 0
assert record["command"] == f"repo tools exec --light repo -- dev browser-describe architect --snapshot-root={capture}"
snapshot = json.loads((capture / ".snapshot.json").read_text())
assert snapshot["digest"].startswith(capture.name)
with (run / "output.log").open(errors="replace") as stream:
    assert any(line.strip() == f"[snapshot] source root {capture} digest {snapshot['digest']}" for line in stream)

def digest(path, decompressed=False):
    with (gzip.open(path, "rb") if decompressed else path.open("rb")) as source:
        return hashlib.file_digest(source, "sha256").hexdigest()

receipt_file = module / "🧾️receipt.json"
receipt = json.loads(receipt_file.read_text())
sources = json.loads((module / "🧾️sources.json").read_text())
transpile = json.loads((module / "🧾️transpile.json").read_text())
assert (receipt["pluginId"], receipt["profile"], receipt["target"]) == ("architect", "prototype", "wasm32-wasip2")
assert sources["sourceTreeDigest"] == receipt["sourceTreeDigest"]
assert transpile["componentReceiptSha256"] == digest(receipt_file)
assert transpile["rawComponentSha256"] == receipt["wasmSha256"]
assert transpile["optimization"] == "omitted"
rows = dict(sources["rows"])
edited = [
    line for line in (ticket / "release-stage/FILES.txt").read_text().splitlines()
    if line.endswith("/🦀️.rs") and "/🧪️tests/" not in line
]
assert len(edited) >= 6
for path in edited:
    full = (capture / path).resolve(strict=True)
    assert full.is_relative_to(capture)
    assert rows.get(path) == digest(full), f"Source receipt differs from the held editor patch: {path}"
core_rows = [entry for entry in transpile["transpile"]["files"] if entry["path"].endswith(".wasm")]
assert len(core_rows) == 3
for entry in core_rows:
    core = module / entry["path"]
    assert core.parent == module and core.stat().st_size == entry["bytes"]
    assert digest(core) == entry["sha256"]
    if args.site:
        deployed = args.site / "🔌️plugin-modules/🏛️architect" / (entry["path"] + ".gz.bin")
        assert digest(deployed, decompressed=True) == entry["sha256"]
if args.site:
    deployed_receipt = args.site / "🔌️plugin-modules/🏛️architect/🧾️receipt.json"
    assert deployed_receipt.read_bytes() == receipt_file.read_bytes()
print(f"Verified capture {snapshot['digest']}, {len(edited)} editor sources, {len(core_rows)} cores and module {receipt['wasmSha256']}")
