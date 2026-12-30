#!/usr/bin/env python3
"""✂️ Cuts 9c and 10 anew from the states before and after them: python3 -I cut-late.py <scratch folder> <output folder>"""
import difflib, re, subprocess, shutil, sys, os
from pathlib import Path

here, work, out = Path(__file__).resolve().parent, Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
names = lambda patch: sorted({name for name in re.findall(r"^(?:\+\+\+|---) [ab]/(\S.*?)(?:\t.*)?$", patch.read_text("utf-8"), re.M)})
source = (here / "cut-with-outcomes.py").read_text("utf-8")
scope = {"difflib": difflib}
exec(source[source.index("def section("):source.index("def apply(")], scope)
read = lambda side, name: (work / side / name).read_text("utf-8") if (work / side / name).is_file() else None
out.mkdir(exist_ok=True)
for stem, before, after in (("9c-nx-request", "late-new-before-9c", "late-new-before-10"), ("10-default-semio", "late-new-before-10", "late-new")):
    listed = names(here / f"{stem}.patch")
    new = out / f"{stem}.patch"
    new.write_text("".join(scope["section"](name, read(before, name), read(after, name)) for name in listed), "utf-8")
    proof = work / f"proof-{stem}"
    shutil.rmtree(proof, ignore_errors=True)
    shutil.copytree(work / before, proof)
    done = subprocess.run(["git", "apply", str(new)], cwd=proof, capture_output=True, text=True, env={**os.environ, "GIT_CEILING_DIRECTORIES": str(work)})
    print(stem, len(listed), "files", new.read_text("utf-8").count("\n@@ "), "hunks, strict:", done.returncode, done.stderr[-300:], "differs in", sum((proof / name).exists() != (work / after / name).exists() or (proof / name).is_file() and (proof / name).read_bytes() != (work / after / name).read_bytes() for name in listed))
