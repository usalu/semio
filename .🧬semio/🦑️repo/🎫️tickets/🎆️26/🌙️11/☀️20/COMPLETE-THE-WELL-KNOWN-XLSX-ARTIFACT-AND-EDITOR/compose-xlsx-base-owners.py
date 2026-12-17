"""Combine independent exact XLSX package cuts without refreshing stale bases."""
from collections import defaultdict
from difflib import SequenceMatcher, unified_diff
from hashlib import sha256
from pathlib import Path
import json
import sys
import tomllib

ticket = Path(sys.argv[1])
standard = Path(sys.argv[2])
generated = ticket / "🗑️generated"
combined = generated / "xlsx-base-owners"
if len(sys.argv) > 3:
    combined = combined / "-".join(sys.argv[3:])
combined.mkdir(parents=True, exist_ok=True)
copy = generated / "copy-writer"
copy_source = standard / "✏️editor/📋️clipboard"
copy_hashes = json.loads((copy / "preimages.json").read_text())["local"]
plans = defaultdict(list)

def get_hash(data):
    return sha256(data).hexdigest() if data is not None else None

def add(path, base, candidate, content, owner):
    assert get_hash(content) == candidate, f"{owner}: {path}"
    plans[path].append((base, content, owner))

add(copy_source / "🦀️.rs", copy_hashes["base"], copy_hashes["candidate"],
    (copy / "local-after.rs").read_bytes(), "copy")
add(copy_source / "copy-packet.rs", None, copy_hashes["new_module"],
    (copy / "copy-packet.rs").read_bytes(), "copy")
for stage in ("workbook-edit-owner", *sys.argv[3:]):
    path = generated / stage
    for name, row in json.loads((path / "paths.json").read_text()).items():
        candidate = row["candidate"]
        first = path / candidate if candidate is not None else None
        if first is not None and not first.exists():
            first = path / "blobs" / candidate
        if first is not None and not first.exists() and "file" in row:
            first = path / row["file"]
        add(Path(name), row["base"], candidate, first.read_bytes() if first is not None else None, stage)

def merge(base, changes, file):
    if len(changes) == 1:
        return changes[0][1]
    if base is None or any(content is None for _, content, _ in changes):
        assert len({content for _, content, _ in changes}) == 1, f"creation or deletion conflict: {file}"
        return changes[0][1]
    original = base.decode().splitlines(keepends=True)
    edits = {}
    for _, content, owner in changes:
        replacement = content.decode().splitlines(keepends=True)
        for opcode, begin, end, start, stop in SequenceMatcher(None, original, replacement, autojunk=False).get_opcodes():
            if opcode == "equal":
                continue
            edit = replacement[start:stop]
            if (begin, end) in edits:
                previous, prior_owner = edits[(begin, end)]
                if edit == previous:
                    continue
                assert begin == end, f"same-range conflict: {file}: {prior_owner} and {owner}"
                edit = previous + [line for line in edit if line not in previous]
            edits[(begin, end)] = (edit, owner)
    ordered = sorted(edits)
    assert all(previous[1] <= following[0] for previous, following in zip(ordered, ordered[1:])), f"overlap: {file}"
    for begin, end in reversed(ordered):
        original[begin:end] = edits[(begin, end)][0]
    return "".join(original).encode()

receipt = {}
patch = []
for path, changes in sorted(plans.items()):
    base = path.read_bytes() if path.exists() else None
    digest = get_hash(base)
    assert all(preimage == digest for preimage, _, _ in changes), f"stale source: {path}"
    candidate = merge(base, changes, path)
    if base is None and candidate is not None and path.name == "faults.rs":
        candidate = candidate.rstrip(b"\n") + b"\n"
    new = get_hash(candidate)
    if path.name == "Cargo.toml" and candidate is not None:
        tomllib.loads(candidate.decode())
    for key, data in ((digest, base), (new, candidate)):
        if key is not None:
            (combined / key).write_bytes(data)
    receipt[path.as_posix()] = {"base": digest, "candidate": new}
    patch += unified_diff(base.decode().splitlines(keepends=True) if base is not None else [],
        candidate.decode().splitlines(keepends=True) if candidate is not None else [],
        f"a/{path}" if base is not None else "/dev/null", f"b/{path}" if candidate is not None else "/dev/null")
(combined / "paths.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
(combined / "combined.patch").write_text("".join(patch))
print(f"{len(receipt)} exact combined paths")
