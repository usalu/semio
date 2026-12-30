#!/usr/bin/python3 -I
"""🌱️ Vanished definitions that the good commit had only just introduced: work a stale copy can erase unnoticed."""
import json, re, subprocess, sys

OUT = sys.argv[1]
image = re.compile(r"image|volume|hdiutil|sparse|mount|elastic|headroom", re.I)

def git(*arguments):
    return subprocess.run(["git", "-c", "core.quotepath=off", *arguments], stdout=subprocess.PIPE).stdout.decode("utf-8", "replace")

found = []
for row in json.load(open(f"{OUT}/today.json")):
    if row["area"] != "production" or not row["lost"]: continue
    names = [name for name in row["lost"] if not image.search(name)]
    if not names: continue
    before = git("log", "--format=%h", "-1", "53df9fd9c7c~1", "--", row["path"]).strip()
    if not before or "53df9fd9c7c"[:8] not in git("log", "--format=%H", "-1", "53df9fd9c7c", "--", row["path"]): continue
    older = set(re.findall(r"[A-Za-z_][A-Za-z0-9_]{5,}", git("show", f"{before}:{row['path']}")))
    fresh = [name for name in names if name not in older]
    if fresh: found.append((len(fresh), row["path"].replace("🧰️framework/🛍️products/🦑️repo/🔨️modules/", "M/"), fresh[:5]))
for count, path, names in sorted(found, reverse=True): print(count, path[-110:], ",".join(names))
