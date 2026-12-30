"""🧾 Compare preserved and peer bytes with local Git references without changing the index."""

import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys


def git(arguments, data=b""):
    """🔍 Read Git data through the repository tool runner."""
    return subprocess.run(
        ["repo", "tools", "exec", "--light", "git", "--", *arguments],
        input=data, capture_output=True, check=True, timeout=60,
        env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"),
    ).stdout


def checksum(data):
    """🔐 Fingerprint content without storing another copy of it."""
    return hashlib.sha256(data).hexdigest()


def references():
    """📍 Identify the references and exact index bytes used for comparison."""
    return (
        git(["rev-parse", "HEAD", "@{upstream}"]).decode().splitlines(),
        checksum(Path(".git/index").read_bytes()),
    )


def blobs(expressions):
    """📚 Read each distinct bounded Git blob once."""
    request = ("\n".join(expressions) + "\n").encode()
    metadata = git(["cat-file", "--batch-check"], request).decode().splitlines()
    assert len(metadata) == len(expressions)
    objects = {}
    resolved = []
    for row in metadata:
        if row.endswith(" missing"):
            resolved.append(None)
            continue
        oid, kind, size = row.split()
        assert kind == "blob"
        objects[oid] = int(size)
        resolved.append(oid)
    remaining = 32 * 1024 * 1024
    selected = {}
    for oid, size in sorted(objects.items(), key=lambda item: item[1]):
        if size > remaining:
            break
        selected[oid] = size
        remaining -= size
    content = git(["cat-file", "--batch"], ("\n".join(selected) + "\n").encode())
    offset = 0
    hashes = {None: None}
    for oid, size in selected.items():
        end = content.index(b"\n", offset)
        assert content[offset:end].decode() == f"{oid} blob {size}"
        offset = end + 1
        hashes[oid] = checksum(content[offset:offset + size])
        assert content[offset + size:offset + size + 1] == b"\n"
        offset += size + 1
    assert offset == len(content)
    return [hashes.get(oid, "over read budget") for oid in resolved]


report = Path(sys.argv[1])
rows = [
    line.split(" | ")[0:5] for line in report.read_text().splitlines()
    if line.startswith("| `")
]
entries = [(row[0][3:-1], *(field.strip("` |") for field in row[1:])) for row in rows]
assert 0 < len(entries) <= 100
assert len({entry[0] for entry in entries}) == len(entries)
assert all(path and "\n" not in path for path, *_ in entries)
baseline = references()
(head, upstream), index = baseline
hashes = blobs([
    expression
    for path, *_ in entries
    for expression in (f"{head}:{path}", f":{path}", f"{upstream}:{path}")
])
assert references() == baseline
print("# Git references for preserved paths")
print()
print(f"HEAD `{head}`. Tracking ref `{upstream}`. Index SHA-256 `{index}`.")
print()
print("Matches identify byte equality only. The peer observation varies by path and does not establish a folded-store winner or the author of an edit.")
print()
print("| Path | Peer matches | Older capture matches | Later capture matches | HEAD SHA-256 | Index SHA-256 | Tracking SHA-256 |")
print("| --- | --- | --- | --- | --- | --- | --- |")
counts = {}
for position, (path, _, older, later, peer) in enumerate(entries):
    refs = dict(zip(("HEAD", "index", "tracking"), hashes[position * 3:position * 3 + 3]))
    matches = [
        ", ".join(name for name, value in refs.items() if value == digest) or "none"
        if re.fullmatch(r"[a-f0-9]{64}", digest) else "unavailable"
        for digest in (peer, older, later)
    ]
    counts[matches[0]] = counts.get(matches[0], 0) + 1
    print("|", " | ".join([f"`{path}`", *matches, *(value or "missing" for value in refs.values())]), "|")
print()
print("Peer match counts")
print()
for label, count in sorted(counts.items()):
    print(f"- {label} ({count})")
