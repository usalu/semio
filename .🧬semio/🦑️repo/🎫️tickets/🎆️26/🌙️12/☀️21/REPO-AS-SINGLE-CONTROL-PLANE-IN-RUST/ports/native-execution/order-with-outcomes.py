#!/usr/bin/env python3
"""🔀️ Applies my open patches and the waiting turns with the outcome packages to copies of only the files both sides touch, in several orders: python3 -I order-with-outcomes.py <repository> <new scratch folder>"""
import os, re, shutil, subprocess, sys
from pathlib import Path

here = Path(__file__).resolve().parent
ports, root, work = here.parent, Path(sys.argv[1]).resolve(), Path(sys.argv[-1]).resolve()
first = [ports / "graph-without-nx/cacheable-outputs/cacheable-outputs.patch", *(here / f"{name}.patch" for name in ("7d-crate-definitions", "12-platforms", "13-native-plans", "14-install-output", "16-retired-grow-test", "17-capture-test"))]
last = [here / f"{name}.patch" for name in ("15-teaching-lock", "9b-remove-nx", "9c-nx-request", "10-default-semio")]
out = ports / "outcome-packages"
turns = [*(out / f"turns/{name}.patch" for name in ("turn8", "repair-8")), out / "P0-foundation.patch", *(out / f"turns/{name}.patch" for name in ("turn9", "repair-9", "turn10", "repair-10", "turn11", "repair-11", "split-terminal-flow", "turn12", "repair-12", "turn13")), ports / "cache-gc/turn14.patch", *(out / f"turns/{name}.patch" for name in ("repair-14", "turn15", "turn18", "turn19", "repair-19", "repair-20"))]
packages = [out / f"{name}.patch" for name in ("P9", "P10", "P11", "P12", "P13", "P14", "P14b", "P15", "law")]
names = lambda patch: {name for name in re.findall(r"^(?:\+\+\+|---) [ab]/(\S.*?)(?:\t.*)?$", patch.read_text("utf-8"), re.M)}
theirs = [patch for patch in turns + packages if patch.is_file()]
missing = [patch.name for patch in turns + packages if not patch.is_file()]
shared = set().union(*map(names, first + last)) & set().union(*map(names, theirs))
print(len(shared), "shared files; patches not found:", ", ".join(missing) or "none")


def replay(title, patches):
    stage = work / title
    for name in sorted(shared):
        if (root / name).is_file():
            (stage / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(root / name, stage / name)
    stage.mkdir(parents=True, exist_ok=True)
    bad = 0
    for patch in patches:
        for name in sorted(names(patch) & shared):
            done = subprocess.run(["git", "apply", "--verbose", f"--include={name}", str(patch)], cwd=stage, capture_output=True, text=True, env={**os.environ, "GIT_CEILING_DIRECTORIES": str(work.parent)})
            if done.returncode:
                bad += 1
                print("  REFUSED", patch.name, "…" + name[-70:], *re.findall(r"patch failed: .*:(\d+)", done.stderr)[:4])
    print(title, "·", len(patches), "patches ·", bad, "refusals")
    return {name: (stage / name).read_bytes() for name in shared if (stage / name).is_file()}


before = replay("mine-first", first + theirs + last)
after = replay("theirs-first", theirs + first + last)
replay("without-mine", theirs)
print("results of the two orders differ in", sum(before.get(name) != after.get(name) for name in shared), "files")
