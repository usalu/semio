"""📦 Publish a verified worker-status source bundle outside the replica journal."""

import hashlib
import io
import json
import os
import sys
import zipfile
from pathlib import Path


WORKER_STATUS = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status")
REPORTS = (
    "cross-platform-worker-handoff.md",
    "worker-status-and-console-2026-12-16.md",
    "worker-observability-2026-12-16.md",
    "terminal-and-topology-recovery-2026-12-17.md",
    "g1-m05-worker-restoration-2026-12-17.md",
)
SOURCE_EXTENSIONS = {".cs", ".json", ".mjs", ".ps1", ".ts"}


def build_bundle(root, ticket, store):
    """🗂️ Capture only worker-status sources and the selected ticket reports."""
    bundle = io.BytesIO()
    files = sorted(
        [file for file in (root / WORKER_STATUS).rglob("*")
         if file.is_file() and file.suffix in SOURCE_EXTENSIONS]
        + [ticket / name for name in REPORTS]
    )
    if not any(file.name == "Program.cs" for file in files):
        raise ValueError("Windows worker-status source is missing")

    manifest = []
    with zipfile.ZipFile(bundle, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        for file in files:
            relative = file.resolve(strict=True).relative_to(root).as_posix()
            if len(str(file)) > 256 or file.is_symlink():
                raise ValueError(f"Outside the source path policy: {relative}")
            data = file.read_bytes()
            digest = hashlib.sha256(data).hexdigest()
            archive.writestr(zipfile.ZipInfo(relative), data, zipfile.ZIP_DEFLATED)
            manifest.append({
                "path": relative, "bytes": len(data), "sha256": digest,
                "blobPresent": (store / "v1" / "blobs" / digest[:2] / digest).is_file(),
            })
        receipt = {"version": 1, "origin": "g1-m05", "files": manifest}
        archive.writestr(zipfile.ZipInfo("MANIFEST.json"), json.dumps(receipt, ensure_ascii=False))

    data = bundle.getvalue()
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        for row in manifest:
            if hashlib.sha256(archive.read(row["path"])).hexdigest() != row["sha256"]:
                raise ValueError(f"Archive verification failed for {row['path']}")
    return data, manifest


def publish(root, ticket, store):
    """📤 Publish a content-addressed bundle and verify the bytes on the network share."""
    data, manifest = build_bundle(root, ticket, store)
    digest = hashlib.sha256(data).hexdigest()
    drop = store / "handoffs" / "g1-m05"
    drop.mkdir(parents=True, exist_ok=True)
    drop.resolve(strict=True).relative_to(store)
    target = drop / f"worker-status-{digest}.zip"
    temporary = drop / f".worker-status-{os.getpid()}.part"
    if not target.exists():
        try:
            with temporary.open("xb") as stream:
                stream.write(data)
                stream.flush()
                os.fsync(stream.fileno())
            temporary.replace(target)
        finally:
            temporary.unlink(missing_ok=True)
    if hashlib.sha256(target.read_bytes()).hexdigest() != digest:
        raise OSError("Shared handoff checksum differs")
    print(json.dumps({
        "archive": target.relative_to(store).as_posix(),
        "sha256": digest,
        "files": len(manifest),
        "blobsPresent": sum(row["blobPresent"] for row in manifest),
    }))


if __name__ == "__main__":
    publish(*(Path(argument).resolve(strict=True) for argument in sys.argv[1:]))
