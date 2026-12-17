import hashlib
import json
import os
import shutil
import sys
import time
from pathlib import Path

receipt_path = Path(sys.argv[1]).resolve()
prefix = sys.argv[2]
owner_pid = int(sys.argv[3])
deadline = time.monotonic() + 450
target = Path(__file__).parent / "🗑️generated" / f"raster-renderer-witness-{prefix}"


def digest(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


while time.monotonic() < deadline:
    if receipt_path.is_file():
        try:
            data = json.loads(receipt_path.read_text())
            break
        except json.JSONDecodeError:
            pass
    try:
        os.kill(owner_pid, 0)
    except ProcessLookupError as error:
        raise RuntimeError("Renderer builder ended before writing its receipt") from error
    time.sleep(0.35)
else:
    raise TimeoutError("Renderer receipt did not appear during the observation window")

assert data["sourceCut"]["digest"].startswith(prefix) and data["kind"] == "wgpu-wasm"
target.mkdir(exist_ok=True)
compiler = Path(data["compiler"]["path"])
for source in (receipt_path, compiler):
    sink = target / source.name
    shutil.copyfile(source, sink)
    assert digest(sink) == digest(source)
assert digest(target / compiler.name) == data["compiler"]["sha256"]
assert digest(data["raw"]["path"]) == data["raw"]["sha256"]
for row in data["outputs"]:
    assert digest(row["path"]) == row["sha256"]
proof = {
    "receipt": str(receipt_path),
    "receiptSha256": digest(target / receipt_path.name),
    "compilerSha256": data["compiler"]["sha256"],
    "rawSha256": data["raw"]["sha256"],
    "outputs": data["outputs"],
    "sourceCut": data["sourceCut"],
    "observedAtMs": time.time_ns() // 1_000_000,
}
(target / "verified.json").write_text(json.dumps(proof, ensure_ascii=False, indent=2) + "\n")
print("RASTER_SLOT_RENDERER_WITNESS", json.dumps(proof, ensure_ascii=False))
