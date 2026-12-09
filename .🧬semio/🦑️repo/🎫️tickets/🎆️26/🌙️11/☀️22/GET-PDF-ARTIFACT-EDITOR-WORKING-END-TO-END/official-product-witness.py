"""🧾 Verify published component receipts against independently hashed compiler outputs."""

import hashlib
import json
import sys
from pathlib import Path


def digest(path):
    hashed = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            hashed.update(chunk)
    return hashed.hexdigest()


def stamp(path):
    info = path.stat()
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns


def witness(module, raw):
    receipt_path = module / "🧾️receipt.json"
    sources_path = module / "🧾️sources.json"
    files = sorted(path for path in module.iterdir() if path.suffix in {".wasm", ".js"} or path.name in {"🔣️.json", "🛂️.descriptor.semio"})
    observed = [raw, receipt_path, sources_path, *files]
    original = {path: stamp(path) for path in observed}
    receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    sources = json.loads(sources_path.read_text(encoding="utf-8"))
    rows = sorted(sources["rows"], key=lambda row: "\0".join(field or "" for field in row).encode())
    source_digest = hashlib.sha256(json.dumps(rows, separators=(",", ":"), ensure_ascii=False).encode()).hexdigest()
    if source_digest != sources["sourceTreeDigest"] or (digest(raw), raw.stat().st_size, source_digest) != (receipt["wasmSha256"], receipt["wasmBytes"], receipt["sourceTreeDigest"]):
        raise ValueError(f"Different compiler output or source receipt at {module}")
    fingerprints = {path.name: digest(path) for path in files}
    if fingerprints["🛂️.descriptor.semio"] != receipt["semanticDescriptorSha256"]:
        raise ValueError(f"Different semantic descriptor at {module}")
    if any(stamp(path) != identity for path, identity in original.items()):
        raise ValueError(f"Component changed during verification at {module}")
    return {"receipt": receipt, "files": fingerprints}


if __name__ == "__main__":
    print(json.dumps(witness(*(Path(argument) for argument in sys.argv[1:])), indent=2, ensure_ascii=False))
