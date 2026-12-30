#!/usr/bin/env python3
"""✂️ Cuts and proves the patch from the resolved scratch folder: python3 -I cut-with-outcomes.py <scratch folder>
with-outcomes/after-packages.patch replaces my first seven patches when the packages went in first.
"""
import difflib, os, re, shutil, subprocess, sys
from pathlib import Path

here, work = Path(__file__).resolve().parent, Path(sys.argv[1]).resolve()
scope = {"__file__": str(here / "order-with-outcomes.py")}
exec((here / "order-with-outcomes.py").read_text("utf-8").split("theirs = [")[0], scope)
names, first, theirs = scope["names"], scope["first"], scope["turns"] + scope["packages"]
mine = sorted(set().union(*map(names, first)))
read = lambda side, name: (work / side / name).read_text("utf-8") if (work / side / name).is_file() else None


def section(name, old, new):
    if old == new:
        return ""
    lines = [f"diff --git a/{name} b/{name}\n"] + (["new file mode 100644\n"] if old is None else ["deleted file mode 100644\n"] if new is None else [])
    lines += difflib.unified_diff((old or "").splitlines(True), (new or "").splitlines(True), "/dev/null" if old is None else f"a/{name}", "/dev/null" if new is None else f"b/{name}")
    return "".join(line if line.endswith("\n") else line + "\n\\ No newline at end of file\n" for line in lines)


def apply(side, patch, *words):
    done = subprocess.run(["git", "apply", *words, str(patch)], cwd=work / side, capture_output=True, text=True, env={**os.environ, "GIT_CEILING_DIRECTORIES": str(work)})
    return done.returncode, done.stderr[-600:]


out = here / "with-outcomes"
out.mkdir(exist_ok=True)
after = out / "after-packages.patch"
after.write_text("".join(section(name, read("theirs", name), read("merged", name)) for name in mine), "utf-8")
shutil.rmtree(work / "proof", ignore_errors=True)
shutil.copytree(work / "theirs", work / "proof")
print("apply:", apply("proof", after))
print("differs from the merged state in", sum(read("proof", name) != read("merged", name) for name in mine), "of", len(mine), "files")
