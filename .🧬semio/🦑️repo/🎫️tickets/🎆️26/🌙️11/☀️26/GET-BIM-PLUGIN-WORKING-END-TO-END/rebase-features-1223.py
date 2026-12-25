#!/usr/bin/env python3
"""🧩️ Three-way merge of BIM plugin folders into a new folder: rebase-features-1223.py BASE OURS THEIRS OUT REPORT."""
import os, shutil, subprocess, sys

SKIP = {"target", ".git", "node_modules", "__pycache__", "MANIFEST.sha256", "NOTE.md", ".DS_Store"}


def files(root):
    found = set()
    for folder, dirs, names in os.walk(root):
        dirs[:] = [d for d in dirs if d not in SKIP]
        found |= {os.path.relpath(os.path.join(folder, n), root) for n in names if n not in SKIP}
    return found


def read(root, rel):
    path = os.path.join(root, rel)
    if not os.path.isfile(path):
        return None
    with open(path, "rb") as handle:
        return handle.read()


def main(base, ours, theirs, out, report):
    if os.path.exists(out):
        sys.exit(f"refusing to overwrite {out}")
    taken = {"ours": [], "theirs": [], "both": [], "conflict": []}
    for rel in sorted(files(base) | files(ours) | files(theirs)):
        b, o, t = read(base, rel), read(ours, rel), read(theirs, rel)
        target = os.path.join(out, rel)
        if o == t or t == b:
            result, kind = o, None if o == b or o == t else "ours"
        elif o == b:
            result, kind = t, "theirs"
        elif o is None or t is None or b"\0" in (o + t):
            result, kind = o if o is not None else t, "conflict"
        else:
            stub = os.path.join(out, ".base")
            os.makedirs(out, exist_ok=True)
            with open(stub, "wb") as handle:
                handle.write(b or b"")
            run = subprocess.run(["git", "merge-file", "-p", "-L", "ours", "-L", "base", "-L", "theirs", os.path.join(ours, rel), stub, os.path.join(theirs, rel)], capture_output=True)
            os.remove(stub)
            result, kind = run.stdout, "both" if run.returncode == 0 else "conflict"
        if kind:
            taken[kind].append(rel)
        if result is not None:
            os.makedirs(os.path.dirname(target), exist_ok=True)
            with open(target, "wb") as handle:
                handle.write(result)
            source = os.path.join(ours if result == o else theirs, rel)
            if os.path.isfile(source):
                shutil.copymode(source, target)
    with open(report, "w", encoding="utf-8") as handle:
        for kind, names in taken.items():
            handle.write(f"## {kind}: {len(names)}\n")
            if kind in ("both", "conflict"):
                handle.writelines(f"- `{name}`\n" for name in names)
    print({kind: len(names) for kind, names in taken.items()})


if __name__ == "__main__":
    main(*sys.argv[1:])
