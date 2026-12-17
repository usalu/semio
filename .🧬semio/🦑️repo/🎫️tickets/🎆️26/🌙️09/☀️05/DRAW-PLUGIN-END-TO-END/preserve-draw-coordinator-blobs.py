"""📦 Preserve verified coordinator versions for a three-way Draw source comparison."""

from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile
import json
import re
import sys


report, store, output = map(Path, sys.argv[1:])
cut = json.loads(report.read_text())
entries = {}
for row in [*cut["items"], *cut["heldScope"]["items"]]:
    version = row["snapshot"]
    if version.get("operation") == "put" and version["sha256"] != row["liveSha256"]:
        entries[row["path"]] = version
missing = []
saved = set()
with ZipFile(output, "x", ZIP_DEFLATED, compresslevel=3) as archive:
    for entry in entries.values():
        digest = entry["sha256"]
        if not re.fullmatch(r"[a-f0-9]{64}", digest):
            raise ValueError(f"Invalid digest: {digest}")
        if digest in saved or digest in missing:
            continue
        blob = store / "v1" / "blobs" / digest[:2] / digest
        try:
            raw = blob.read_bytes()
        except FileNotFoundError:
            missing.append(digest)
            continue
        if len(raw) != entry["bytes"] or sha256(raw).hexdigest() != digest:
            raise OSError(f"Coordinator blob differs from cut: {digest}")
        archive.writestr(digest, raw)
        saved.add(digest)
    archive.writestr("manifest.json", json.dumps({
        "snapshotHlc": cut["snapshotHlc"], "paths": entries, "missing": sorted(missing)
    }, ensure_ascii=False))
with ZipFile(output) as archive:
    for digest in saved:
        if sha256(archive.read(digest)).hexdigest() != digest:
            raise OSError(f"Invalid archive digest: {digest}")
print(json.dumps({"paths": len(entries), "blobs": len(saved), "missing": len(missing)}))
