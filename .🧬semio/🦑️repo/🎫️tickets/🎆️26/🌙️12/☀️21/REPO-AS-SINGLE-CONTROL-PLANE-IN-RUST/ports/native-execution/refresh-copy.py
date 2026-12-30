#!/usr/bin/env python3
"""🔄️ Takes files that changed on live since the copy was made into the copy, except files of the given patches: python3 -I refresh-copy.py <repository> <copy> <patch>…"""
import os, re, shutil, subprocess, sys
from pathlib import Path

root, copy = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
mine = {name for word in sys.argv[3:] for name in re.findall(r"^(?:\+\+\+|---) [ab]/(\S.*?)(?:\t.*)?$", Path(word).read_text("utf-8"), re.M)}
listed = subprocess.run(["git", "ls-files", "-z", "-co", "--exclude-standard"], cwd=root, capture_output=True, check=True).stdout.decode().split("\0")
private = lambda name: any(part == "secrets" or part.startswith(".env") for part in name.split("/"))
names = [name for name in set(listed) if name and not name.startswith(".🧬semio/🦑️repo/🎫️tickets/") and not private(name) and not name.endswith((".orig", ".rej"))]
taken, clash, gone = [], [], []
for name in sorted(names):
    live, held = root / name, copy / name
    if live.is_symlink() or not live.is_file():
        if held.is_file() and not live.exists() and name not in mine: held.unlink(); gone.append(name)
        continue
    if held.is_file() and held.stat().st_size == live.stat().st_size and held.stat().st_mtime >= live.stat().st_mtime: continue
    if name in mine: continue
    if held.is_file() and held.read_bytes() == live.read_bytes(): continue
    held.parent.mkdir(parents=True, exist_ok=True); held.unlink(missing_ok=True); shutil.copy2(live, held); taken.append(name)
print("taken:", len(taken), *("  " + name[-110:] for name in taken), "removed: " + str(len(gone)), *("  " + name[-110:] for name in gone), sep="\n")
