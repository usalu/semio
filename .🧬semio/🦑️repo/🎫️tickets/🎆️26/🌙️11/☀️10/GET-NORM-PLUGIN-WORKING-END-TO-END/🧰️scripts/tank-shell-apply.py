#!/usr/bin/env python3
"""🛢️ Apply a reviewed tank patch only to its exact retained preimages."""
from pathlib import Path
import hashlib
import json
import os
import re
import runpy

TICKET = Path(__file__).resolve().parent.parent
FINGERPRINT = TICKET / "tank-shell-source-fingerprints-1001.json"
RECEIPT = TICKET / "tank-shell-applied-fingerprints.json"
PATCHES = ("tank-shell-integration.patch", "tank-shell-fixtures.patch")

def sha(data): return hashlib.sha256(data).hexdigest()

def plans():
    groups = {}
    originals = {}
    for patch in PATCHES:
        lines = (TICKET / patch).read_text().splitlines(keepends=True)
        i = 0
        while i < len(lines):
            if not lines[i].startswith("--- "): raise ValueError(f"invalid patch header {patch}:{i}")
            before = lines[i][4:].rstrip("\n")
            target = lines[i + 1][6:].rstrip("\n")
            if not lines[i + 1].startswith("+++ b/"): raise ValueError(f"invalid destination {target}")
            i += 2
            path = Path(target)
            if target not in originals:
                originals[target] = None if before == "/dev/null" else path.read_bytes()
            if (before == "/dev/null") != (originals[target] is None): raise ValueError(f"inconsistent source {target}")
            old = [] if originals[target] is None else originals[target].decode("utf-8").splitlines(keepends=True)
            while i < len(lines) and lines[i].startswith("@@ "):
                match = re.match(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", lines[i])
                if not match: raise ValueError(f"invalid hunk {target}")
                start = int(match[1]); start = start - 1 if start else 0
                pos = start; removed = added = 0; replacement = []; i += 1
                while i < len(lines) and not lines[i].startswith(("@@ ", "--- ")):
                    op = lines[i][0]; value = lines[i][1:]; i += 1
                    if i < len(lines) and lines[i].startswith("\\ No newline"):
                        value = value.removesuffix("\n"); i += 1
                    if op in " -":
                        if pos >= len(old) or old[pos] != value: raise ValueError(f"preimage mismatch {target}:{pos + 1}")
                        pos += 1; removed += 1
                    if op in " +": replacement.append(value); added += 1
                    if op not in " +-": raise ValueError(f"invalid hunk line {target}")
                if removed != int(match[2] or 1) or added != int(match[4] or 1): raise ValueError(f"hunk length {target}")
                groups.setdefault(target, []).append((start, pos, replacement))
    post = {}
    for target, edits in groups.items():
        old = [] if originals[target] is None else originals[target].decode("utf-8").splitlines(keepends=True)
        out = []; pos = 0
        for start, end, replacement in sorted(edits, key=lambda x: x[0]):
            if start < pos: raise ValueError(f"overlapping hunks {target}")
            out.extend(old[pos:start]); out.extend(replacement); pos = end
        out.extend(old[pos:]); post[target] = "".join(out).encode("utf-8")
    return originals, post

def main():
    if RECEIPT.exists(): raise SystemExit("postimage receipt exists; refusing to reapply")
    os.environ["TANK_SHELL_FINGERPRINT_NAME"] = FINGERPRINT.name
    verify = runpy.run_path(str(TICKET / "🧰️scripts/tank-shell-fingerprint.py"))
    expected = json.loads(FINGERPRINT.read_text())
    if verify["current"]() != expected: raise SystemExit("retained preimage fingerprint changed")
    originals, post = plans()
    if len(post) != 859: raise SystemExit(f"unexpected target count: {len(post)}")
    for target, original in originals.items():
        path = Path(target)
        if original is None:
            if path.exists() or path.is_symlink(): raise SystemExit(f"new target appeared: {target}")
        elif path.is_symlink() or path.read_bytes() != original: raise SystemExit(f"target changed: {target}")
    if verify["current"]() != expected: raise SystemExit("preimage fingerprint changed before application")
    written = []; created_dirs = []
    try:
        for target in sorted(post):
            path = Path(target); original = originals[target]
            if original is None:
                if path.exists() or path.is_symlink(): raise RuntimeError(f"new target appeared: {target}")
                missing = []; parent = path.parent
                while not parent.exists(): missing.append(parent); parent = parent.parent
                for directory in reversed(missing): directory.mkdir(); created_dirs.append(directory)
                with path.open("xb") as file: file.write(post[target])
            else:
                if path.is_symlink() or path.read_bytes() != original: raise RuntimeError(f"target changed during application: {target}")
                path.write_bytes(post[target])
            written.append(target)
        for target in written:
            if Path(target).read_bytes() != post[target]: raise RuntimeError(f"postimage changed during application: {target}")
        receipt = {"version": 1, "preimageFingerprint": FINGERPRINT.name, "patches": expected["patches"], "postimages": {name: sha(data) for name, data in sorted(post.items())}}
        RECEIPT.write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n")
    except BaseException:
        for target in reversed(written):
            path = Path(target)
            if path.is_file() and not path.is_symlink() and path.read_bytes() == post[target]:
                if originals[target] is None: path.unlink()
                else: path.write_bytes(originals[target])
        for directory in reversed(created_dirs):
            try: directory.rmdir()
            except OSError: pass
        raise
    print(f"Applied {len(post)} exact postimages and retained SHA-256 receipt; no Git mutation used.")

if __name__ == "__main__": main()
