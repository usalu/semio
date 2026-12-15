"""🧮 The state of the candidates of lane fable-people-poses: `issues.py <proof folder> [--list]` prints per person the failing rows before and after, the verdict of the check CLI, and the issues `r3-validate.ts --volumes` reports for the candidate that it does not report for the file of before (by rule), then the totals; `--list` prints those issues in full."""
import collections
import glob
import os
import re
import sys

folder = sys.argv[1]
ISSUE = re.compile(r"^(SCHEMA|ASSET|PRINT|VOLUMES?) (\S+)")
totals = collections.Counter()
for path in sorted(glob.glob(os.path.join(folder, "*.bodies.txt"))):
    name = os.path.basename(path)[: -len(".bodies.txt")]
    read = lambda kind: open(os.path.join(folder, f"{name}.{kind}.txt"), encoding="utf8").read().splitlines() if os.path.exists(os.path.join(folder, f"{name}.{kind}.txt")) else None
    bodies, check, validate, base = read("bodies"), read("check"), read("validate"), read("base")
    before, after = sum(l.startswith("BEFORE") and l.endswith("FAIL") for l in bodies), sum(l.startswith("AFTER") and l.endswith("FAIL") for l in bodies)
    mark = "?" if check is None else "✓" if any(l.startswith("✓") for l in check) else "✗"
    old = set(base or [])
    new = [l for l in (validate or []) if ISSUE.match(l) and l not in old]
    kept = [l for l in (validate or []) if ISSUE.match(l) and l in old]
    rules = collections.Counter(ISSUE.match(l).group(2) for l in new)
    verdict = "?" if validate is None else "VALID" if any(l.startswith("VALID") for l in validate) else "INVALID"
    clean = after == 0 and mark == "✓" and verdict == "VALID"
    totals["people"] += 1; totals["clean"] += clean; totals["rows cured"] += before - after; totals["rows left"] += after
    totals["only old issues"] += (not clean and after == 0 and mark == "✓" and not new)
    print(f"{name}: rows {before} -> {after}, check {mark}, {verdict}, new {dict(rules) or '-'}, old {len(kept)}")
    if "--list" in sys.argv:
        for l in new: print("   NEW " + l[:400])
        for l in kept: print("   OLD " + l[:400])
        for l in (check or []):
            if l.startswith("  ") and not re.match(r"  1:\d+ ", l): print("   CHECK " + l[:400])
print(dict(totals))
