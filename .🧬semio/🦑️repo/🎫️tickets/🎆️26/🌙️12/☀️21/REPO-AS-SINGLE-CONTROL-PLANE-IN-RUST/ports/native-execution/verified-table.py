#!/usr/bin/env python3
"""🧾️ Writes the table and the order list for apply-verified.py and compares the result with the tested copy: python3 -I verified-table.py <repository> <tested copy> <new folder> <patch>…"""
import hashlib, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

root, tested, out, patches = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(sys.argv[3]).resolve(), [Path(word).resolve() for word in sys.argv[4:]]
digest = lambda path: hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None
touched = sorted(set().union(*(re.findall(r"^(?:\+\+\+|---) [ab]/(\S.*?)(?:\t.*)?$", patch.read_text("utf-8"), re.M) for patch in patches)))
with tempfile.TemporaryDirectory(dir=tested.parent) as folder:
    stage = Path(folder).resolve()
    for name in touched:
        if (root / name).is_file():
            (stage / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(root / name, stage / name)
    table = {name: {"start": digest(root / name)} for name in touched}
    for patch in patches:
        done = subprocess.run(["git", "apply", "--whitespace=nowarn", str(patch)], cwd=stage, capture_output=True, text=True, env={**os.environ, "GIT_CEILING_DIRECTORIES": str(stage.parent)})
        if done.returncode: sys.exit(f"{patch.name}: {done.stderr[-800:]}")
    for name in touched: table[name]["final"] = digest(stage / name)
wrong = [name for name in touched if digest(tested / name) != table[name]["final"]]
if wrong: sys.exit(f"{len(wrong)} files of the tested copy differ: " + ", ".join(wrong[:8]))
out.mkdir(parents=True, exist_ok=True)
(out / "table.json").write_text(json.dumps(table, ensure_ascii=False, indent=1) + "\n", "utf-8")
(out / "order.txt").write_text("".join(f"{os.path.relpath(patch, root)}\n" for patch in patches), "utf-8")
print(len(patches), "patches,", len(touched), "files,", sum(row["start"] is None for row in table.values()), "new,", sum(row["final"] is None for row in table.values()), "deleted; the tested copy is equal")
