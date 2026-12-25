#!/usr/bin/env python3
"""🧪️ Turns `/private/tmp/lv` from "live + surface-paint split" (stage A, check the small landing) into "live + big landing"
(stage B, check live plus merges) so that one compiled set of dependencies serves both. Run only after stage A is checked:
`python3 lv-both-checks-2026-12-24.py <plan output folder>`; it plans from l2n, then overlays part a and b onto lv."""
import json, os, pathlib, shutil, subprocess, sys

HERE, TREE = pathlib.Path(__file__).resolve().parent, pathlib.Path("/private/tmp/lv")
OUT = pathlib.Path(sys.argv[1])
subprocess.run([sys.executable, str(HERE / "landing-l2n-merged-2026-12-24.py"), "plan", str(OUT)], check=True)
entries = json.loads((HERE / "landing-l2n-merged-2026-12-24.manifest.json").read_text(encoding="utf-8"))["entries"]
for part in ("a", "b"):
    for entry in (e for e in entries if e["part"] == part):
        target = TREE / entry["path"]
        if entry["action"] == "delete":
            target.unlink(missing_ok=True)
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(OUT / part / entry["path"], target)
print(len(entries), "entries laid over", TREE)
