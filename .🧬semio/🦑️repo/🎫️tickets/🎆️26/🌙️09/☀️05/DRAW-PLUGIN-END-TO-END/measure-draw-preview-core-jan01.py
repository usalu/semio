"""📏️ Measures streaming gzip tradeoffs for the exact installed Draw core."""

import gzip
import json
from pathlib import Path
import sys
import time
import zlib


def core_path(root: Path) -> Path:
    manifest = json.loads((root / "semio-release.json").read_bytes())
    rows = [file for file in manifest["files"] if file["path"].endswith(".wasm.gz.bin") and "/🖍️draw/" in file["path"]]
    return root / max(rows, key=lambda row: row["bytes"])["path"]


def emitted(source: Path, level: int) -> dict:
    counted = expanded = 0
    started = time.monotonic()
    encoder = zlib.compressobj(level, wbits=31)
    with gzip.open(source, "rb") as stream:
        while chunk := stream.read(1024 * 1024):
            counted += len(encoder.compress(chunk))
            expanded += len(chunk)
    counted += len(encoder.flush())
    return {"level": level, "bytes": counted, "expandedBytes": expanded, "seconds": round(time.monotonic() - started, 3)}


if __name__ == "__main__":
    path = core_path(Path(sys.argv[1]))
    print(json.dumps({"installed": path.name, "bytes": path.stat().st_size}), flush=True)
    for level in map(int, sys.argv[2:]):
        print(json.dumps(emitted(path, level)), flush=True)
