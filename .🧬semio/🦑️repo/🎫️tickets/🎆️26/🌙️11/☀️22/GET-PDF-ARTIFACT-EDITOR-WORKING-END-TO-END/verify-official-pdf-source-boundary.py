import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import sys


DIGEST = re.compile(r"[a-f0-9]{64}")


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def source_digest(rows):
    ordered = sorted(rows, key=lambda row: "\0".join(part or "" for part in row).encode())
    raw = json.dumps(ordered, ensure_ascii=False, separators=(",", ":")).encode()
    return hashlib.sha256(raw).hexdigest()


def expected_native_sources(stage):
    root = stage / "tree"
    files = {}
    for path in root.rglob("*.rs"):
        local = path.relative_to(root)
        if path.is_file() and not path.is_symlink() and "🧪️tests" not in local.parts and local.name != "🧪️.rs":
            files[local.as_posix()] = sha(path)
    producer = [path for path in files if path.endswith("/✏️editor/📜️source/⚙️producer.rs")]
    editor = [path for path in files if path.endswith("/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🦀️.rs")]
    if len(producer) != 1 or len(editor) != 1:
        raise ValueError("The expected source set must pin the PDF 1.7 editor entry and retained producer")
    return files


def read_publication(module):
    receipt_bytes = (module / "🧾️receipt.json").read_bytes()
    source_bytes = (module / "🧾️sources.json").read_bytes()
    receipt, manifest = json.loads(receipt_bytes), json.loads(source_bytes)
    identity = tuple(receipt.get(k) for k in ("schema", "pluginId", "packageId", "target", "profile"))
    if identity != ("semio.plugin.component-receipt/v1", "stdio-pdf", "semio:stdio-pdf", "wasm32-wasip2", "prototype"):
        raise ValueError("Publication receipt is not the expected PDF editor component")
    rows = manifest.get("rows", [])
    source = {}
    for row in rows:
        if not isinstance(row, list) or len(row) != 2 or not isinstance(row[0], str):
            raise ValueError("Invalid source receipt row")
        name, digest = row
        path = PurePosixPath(name)
        if name in source or path.is_absolute() or path.as_posix() != name or ".." in path.parts or "\\" in name:
            raise ValueError("Duplicate or invalid source receipt path")
        if digest is not None and (not isinstance(digest, str) or not DIGEST.fullmatch(digest)):
            raise ValueError("Invalid source receipt content identity")
        source[name] = digest
    captured = source_digest(rows)
    if manifest.get("schema") != "semio.plugin.component-sources/v1" or captured != manifest.get("sourceTreeDigest") or captured != receipt.get("sourceTreeDigest"):
        raise ValueError("The source manifest digest does not match the publication receipt")
    return receipt_bytes, source_bytes, source


def verify(stage, module):
    expected = expected_native_sources(stage)
    receipt_bytes, source_bytes, observed = read_publication(module)
    absent = sorted(path for path in expected if observed.get(path) is None)
    changed = sorted(path for path in expected if observed.get(path) is not None and observed[path] != expected[path])
    if expected_native_sources(stage) != expected or (module / "🧾️receipt.json").read_bytes() != receipt_bytes or (module / "🧾️sources.json").read_bytes() != source_bytes:
        raise ValueError("The expected candidate or publication receipt changed during verification")
    return {
        "nativePaths": len(expected), "matched": len(expected) - len(absent) - len(changed),
        "missing": absent, "different": changed, "sourceTreeDigest": json.loads(receipt_bytes)["sourceTreeDigest"],
    }


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("usage: verify-official-pdf-source-boundary.py <expected-stage> <published-pdf-module>")
    outcome = verify(*map(Path, sys.argv[1:]))
    print(json.dumps(outcome, ensure_ascii=False, indent=2))
    raise SystemExit(bool(outcome["missing"] or outcome["different"]))
