"""🧳 Copies every local path the join could move aside into a preservation folder outside the checkout, keeping relative paths, and records SHA-256s.

Inputs: the `join --adopt --dry-run` log, the NUL-separated `git status --porcelain -z` output, the preservation root, the folded fleet manifest (`🗑️generated/fold-inventory`, hex path, hlc, kind, sha256) and the NUL-separated `git ls-files -co --exclude-standard` output.
Nothing in the checkout is moved, deleted or rewritten.
"""
import hashlib
import os
import re
import shutil
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import unquote

worktree = Path("/Users/ueli/Documents/semio")
ticket = Path(__file__).resolve().parent
log, status, target, fleet, listed = (Path(argument) for argument in sys.argv[1:6])
headers = {"only here": "publish", "older versions": "stale", "changed here and in the fleet": "conflict", "changed here only": "edit", "identical": None, "missing here": None}
category, chosen = None, {}
for line in log.read_text(errors="replace").splitlines():
    header = re.match(r"^  (\d+) (.*)$", line)
    if header:
        category = next((value for key, value in headers.items() if header.group(2).startswith(key)), "other")
        continue
    example = re.match(r"^      for example (.+)$", line)
    if example and category:
        chosen.setdefault(example.group(1), category)
        continue
    item = re.match(r"^  (\S.*?): (changed here and in the fleet|older versions|the fleet wins|changed here only|only here)", line)
    if item:
        kind = "conflict" if item.group(2).startswith("changed here and") else "edit" if item.group(2).startswith("changed here only") else "publish" if item.group(2) == "only here" else "stale"
        chosen.setdefault(item.group(1), kind)
entries = status.read_bytes().split(b"\0")
index = 0
while index < len(entries):
    entry = entries[index].decode(errors="surrogateescape")
    index += 1
    if len(entry) < 4:
        continue
    code, name = entry[:2], entry[3:]
    if code[0] in "RC":
        index += 1
    if "D" not in code:
        chosen.setdefault(name, "git-untracked" if code == "??" else "git-modified")
heads = {}
for row in fleet.read_text().splitlines():
    encoded, _, kind, content = row.split("\t")
    heads[bytes.fromhex(encoded).decode(errors="surrogateescape")] = content if kind == "put" else None


def local_digest(name):
    path = worktree / name
    try:
        return name, hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() and not path.is_symlink() else None
    except OSError:
        return name, None


visible = {name.decode(errors="surrogateescape") for name in listed.read_bytes().split(b"\0") if name}
candidates = sorted(set(heads) | visible)
with ThreadPoolExecutor(16) as pool:
    for name, digest in pool.map(local_digest, candidates, chunksize=256):
        if digest is None:
            continue
        if name not in heads:
            if name in visible:
                chosen.setdefault(name, "fold-local-only")
        elif heads[name] is None:
            chosen.setdefault(name, "fold-fleet-deleted")
        elif heads[name] != digest:
            chosen.setdefault(name, "fold-differs")
chosen.setdefault("Cargo.lock", "requested")
for file in ticket.rglob("*"):
    if file.is_file() and "🗑️generated" not in file.parts:
        chosen.setdefault(file.relative_to(worktree).as_posix(), "ticket")
rows, missing = [], []
for name, kind in sorted(chosen.items()):
    source = worktree / name
    if not source.exists() and not source.is_symlink():
        decoded = unquote(name)
        source, name = worktree / decoded, decoded
    if source.is_symlink() or not source.is_file():
        missing.append((kind, name))
        continue
    destination = target / name
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, destination)
    digest = hashlib.sha256(destination.read_bytes()).hexdigest()
    rows.append(f"{digest}\t{kind}\t{name}")
manifest = target / "SHA256SUMS.tsv"
manifest.write_text("\n".join(rows) + "\n")
(target / "MISSING.tsv").write_text("".join(f"{kind}\t{name}\n" for kind, name in missing))
counts = {}
for row in rows:
    counts[row.split("\t")[1]] = counts.get(row.split("\t")[1], 0) + 1
print({"copied": len(rows), "missing": len(missing), "by": counts, "manifest": str(manifest)})
