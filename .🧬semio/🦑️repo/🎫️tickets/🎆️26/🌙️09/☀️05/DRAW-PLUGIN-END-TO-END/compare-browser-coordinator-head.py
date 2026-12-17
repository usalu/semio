"""🧭 Classify every frozen browser input against the coordinator and checked-in bytes."""

from collections import Counter
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile
import json
import subprocess
import sys


report, held, archive_path, output = map(Path, sys.argv[1:])
rows = json.loads(report.read_text())["heldScope"]["items"]
head = subprocess.run(["git", "rev-parse", "HEAD"], check=True, capture_output=True, text=True).stdout.strip()
assert head == "2dab52f85178f2288e999a81f1422a5d11c2d98a"
requests = [f"{head}:{row['path']}".encode() for row in rows]
process = subprocess.run(["git", "cat-file", "--batch"], input=b"\n".join(requests) + b"\n",
                         check=True, capture_output=True)
position = 0
results = []
with ZipFile(archive_path) as saved, ZipFile(output, "x", ZIP_DEFLATED, compresslevel=3) as captured:
    present = set()

    def retain(digest, raw):
        if digest not in present:
            captured.writestr(digest, raw)
            present.add(digest)

    for request, row in zip(requests, rows, strict=True):
        end = process.stdout.index(b"\n", position)
        header = process.stdout[position:end]
        position = end + 1
        base = None
        if header != request + b" missing":
            oid, block, length = header.split(b" ")
            assert block == b"blob"
            size = int(length)
            base = process.stdout[position:position + size]
            assert len(base) == size and process.stdout[position + size:position + size + 1] == b"\n"
            position += size + 1
        base_hash = sha256(base).hexdigest() if base is not None else None
        remote = row["snapshot"].get("sha256")
        local_path = held / row["path"]
        local = local_path.read_bytes() if local_path.is_file() else None
        held_hash = sha256(local).hexdigest() if local is not None else None
        assert held_hash == row["retainedSha256"]
        if row["snapshot"].get("operation") == "delete":
            state = "coordinator-deleted"
        elif not remote:
            state = "new-in-local" if base is None else "unrepresented-at-cut"
        elif remote == base_hash:
            state = "coordinator-matches-base"
        elif held_hash == base_hash:
            state = "coordinator-only-change"
        else:
            state = "compare-both-changes"
        results.append({"path": row["path"], "state": state, "headSha256": base_hash,
                        "peerSha256": remote, "heldSha256": held_hash, "liveSha256": row["liveSha256"]})
        if state in {"compare-both-changes", "coordinator-only-change"}:
            peer = saved.read(remote)
            assert sha256(peer).hexdigest() == remote
            retain(remote, peer)
            if base is not None:
                retain(base_hash, base)
            if local is not None:
                retain(held_hash, local)
    assert position == len(process.stdout)
    captured.writestr("manifest.json", json.dumps({
        "head": head, "items": results, "counts": dict(Counter(x["state"] for x in results)),
    }, ensure_ascii=False))
with ZipFile(output) as verified:
    for digest in present:
        assert sha256(verified.read(digest)).hexdigest() == digest
    print(json.dumps(json.loads(verified.read("manifest.json"))["counts"]))
