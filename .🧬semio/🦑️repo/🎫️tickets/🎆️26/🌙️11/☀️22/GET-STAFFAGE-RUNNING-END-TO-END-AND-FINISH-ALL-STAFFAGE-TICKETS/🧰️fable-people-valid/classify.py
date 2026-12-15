"""🗂️ Whose issue is it: `python3 classify.py <folder of validate.sh>` reads the issues of every person and marks each `OLD` (the catalog file had it before lane fable-people-poses converted the drawing: the shapes it names are the same in `🧰️fable-people-poses/before/<id>.json`, or that lane never touched the person) or `NEW` (a shape it names was drawn anew by that lane, so the finding came with the conversion); issues of the volume rules are `OLD` unless they compare with the drawing (`volumes-views-disagree`, `volumes-silhouette`, `volumes-drawing-cut`) and the drawing of that scale changed. Prints one line per person with the counts and, with `--list`, the issues."""
import glob
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CATALOG = os.path.join(HERE.split("/.🧬semio/")[0], "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans")
BEFORE = os.path.join(os.path.dirname(HERE), "🧰️fable-people-poses", "before")
totals = {"OLD": 0, "NEW": 0}
for path in sorted(glob.glob(os.path.join(sys.argv[1], "*.txt"))):
    name = os.path.basename(path)[:-4]
    lines = open(path, encoding="utf8").read().splitlines()
    issues = [l for l in lines if re.match(r"(SCHEMA|ASSET|PRINT|VOLUMES) ", l)]
    if not issues:
        continue
    live = json.load(open(os.path.join(CATALOG, name, "🔣️.json"), encoding="utf8"))["asset"]["representations"]
    old = os.path.join(BEFORE, name + ".json")
    before = json.load(open(old, encoding="utf8"))["asset"]["representations"] if os.path.exists(old) else live
    def shapes(reps, scale, ident):
        return [json.dumps(s, sort_keys=True) for view in ("elevation", "front", "plan") for s in reps[scale]["geometry"][view] if s["id"] == ident]
    marks = []
    for issue in issues:
        scale = (re.search(r"representations\.(\d+)", issue) or re.search(r" 1:(\d+) ", issue) or [None, None])[1]
        named = re.search(r"The (?:feature|gap|stroke|hatch) of (\S+) is", issue)
        if issue.startswith("PRINT") and named and scale:
            same = all(shapes(live, scale, i) == shapes(before, scale, i) and shapes(before, scale, i) for i in named[1].split("+"))
        elif issue.startswith("PRINT") and scale:
            same = live[scale] == before[scale]
        elif re.search(r"volumes-(views-disagree|silhouette|drawing-cut)", issue) and scale:
            same = live[scale]["geometry"] == before[scale]["geometry"]
        else:
            same = True
        marks.append("OLD" if same else "NEW")
        totals[marks[-1]] += 1
    print(f"{name}: {marks.count('OLD')} old, {marks.count('NEW')} new{'' if os.path.exists(old) else ' (never converted)'}")
    if "--list" in sys.argv:
        for mark, issue in zip(marks, issues):
            print(f"   {mark} {issue[:200]}")
print(totals)
