"""🧾 The issues of validation runs in short: `python3 issues.py <folder of validate.sh> [<id>…]` prints per person without `VALID` one line per issue (kind, rule, where and the measured part), `--count` only the number per person."""
import glob
import os
import re
import sys

folder = sys.argv[1]
only = [a for a in sys.argv[2:] if not a.startswith("--")]
for path in sorted(glob.glob(os.path.join(folder, "*.txt"))):
    name = os.path.basename(path)[:-4]
    if only and name not in only:
        continue
    lines = open(path, encoding="utf8").read().splitlines()
    issues = [l for l in lines if re.match(r"(SCHEMA|ASSET|PRINT|VOLUMES) ", l)]
    if any(l.startswith("VALID") for l in lines):
        continue
    print(f"{name}: {len(issues)} issue(s){'' if issues else ' ' + ' | '.join(lines[-3:])[:300]}")
    if "--count" in sys.argv:
        continue
    for l in issues:
        l = re.sub(r", the end of the declared range of 1:\d+, below the office-laser minimum", " <", l)
        l = re.sub(r": redraw the band so it prints.*", "", l)
        l = re.sub(r"reach(es)? neither a support.*?worst: ", "OPEN ", l)
        l = re.sub(r"touch(es)? neither the rest.*?worst: ", "FLOAT ", l)
        l = re.sub(r" Members meet at.*| Join every part.*| What a joint holds.*| Members that meet.*| Join them or.*", "", l)
        l = re.sub(r"representations\.(\d+)\.validRange: The ", r"\1: ", l)
        print("   " + l[:int(os.environ.get("WIDTH", "300"))])
