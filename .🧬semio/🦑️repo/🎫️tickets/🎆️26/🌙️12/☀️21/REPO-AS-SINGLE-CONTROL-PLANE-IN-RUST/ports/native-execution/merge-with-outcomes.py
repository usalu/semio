#!/usr/bin/env python3
"""🪢️ Builds the common end state of my first seven patches and the turns with the outcome packages, on copies of only the touched files: python3 -I merge-with-outcomes.py <repository> <new scratch folder>
Leaves base, mine, theirs and merged side by side; a file with conflict marks is named."""
import os, re, shutil, subprocess, sys
from pathlib import Path

here = Path(__file__).resolve().parent
root, work = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
if work.exists():
    sys.exit("a new folder is needed")
source = (here / "order-with-outcomes.py").read_text("utf-8").split("theirs = [")[0]
scope = {"__file__": str(here / "order-with-outcomes.py")}
exec(source, scope)
names, first, theirs = scope["names"], scope["first"], scope["turns"] + scope["packages"]
sides = {"mine": first, "theirs": theirs}
every = set().union(*(names(patch) for patches in sides.values() for patch in patches))
for side in ("base", *sides):
    for name in every:
        if (root / name).is_file():
            (work / side / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(root / name, work / side / name)
environment = {**os.environ, "GIT_CEILING_DIRECTORIES": str(work)}
apply = lambda side, *words: subprocess.run(["git", "apply", *words], cwd=work / side, capture_output=True, text=True, env=environment).returncode
for side, patches in sides.items():
    for patch in patches:
        if apply(side, str(patch)):
            left = [name for name in sorted(names(patch)) if apply(side, f"--include={name}", str(patch))]
            print(side, patch.name, "left out:", *(name[-80:] for name in left))
            if side == "mine" or set(left) & set().union(*map(names, first)):
                sys.exit("a file of mine is among them")
shutil.copytree(work / "theirs", work / "merged")
touched = set().union(*map(names, first))
for name in sorted(touched):
    base, mine, their, merged = (work / side / name for side in ("base", "mine", "theirs", "merged"))
    if not mine.is_file():
        merged.unlink(missing_ok=True)
    elif not their.is_file() or not base.is_file():
        if their.is_file():
            print("both create", name)
        merged.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(mine, merged)
    elif their.read_bytes() != base.read_bytes():
        done = subprocess.run(["git", "merge-file", "-p", "--diff3", str(their), str(base), str(mine)], capture_output=True)
        merged.write_bytes(done.stdout)
        print("conflicts" if done.returncode else "merged", done.returncode, name[-90:])
    else:
        shutil.copy(mine, merged)
print(len(every), "files,", len(touched), "of them mine")
