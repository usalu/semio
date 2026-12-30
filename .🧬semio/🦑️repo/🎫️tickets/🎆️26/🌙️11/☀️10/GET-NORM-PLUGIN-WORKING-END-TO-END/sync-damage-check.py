#!/usr/bin/env python3
"""🩹️ Lists norm files the replica replaced since a point in time and mutation lists with repeated entries: sync-damage-check.py [minutes, default 60]; exit 1 when it finds any."""
import collections, glob, hashlib, json, os, re, sys, time

os.chdir(os.path.join(os.path.dirname(os.path.realpath(__file__)), *[".."] * 7))
since = time.time() - 60 * float(sys.argv[1] if len(sys.argv) > 1 else 60)
found = 0
for folder in sorted(glob.glob(".cache/f/lost/*")):
    if os.path.getmtime(folder) < since:
        continue
    row = json.load(open(folder + "/.lost.json"))
    if "📕️norm" not in row["path"] and "GET-NORM" not in row["path"]:
        continue
    live = hashlib.sha256(open(row["path"], "rb").read()).hexdigest() if os.path.isfile(row["path"]) else "gone"
    if live != row["sha256"]:
        found += 1
        print("REPLACED", row["origin"], folder, row["path"])
for path in sorted(glob.glob("✏️s/🔌️plugins/📕️norm/🗿️artifacts/*/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/*")):
    if not os.path.isfile(path) or not path.endswith((".rs", ".ts", ".json")):
        continue
    text = open(path).read()
    if path.endswith(".json"):
        lists = [[json.dumps(entry, sort_keys=True) for entry in json.loads(text).get("oneOf", [])]]
    else:
        lists = [block.split() for block in re.findall(r"\[\n((?:\s+\"[a-z0-9-]+\",\n)+)\s*\]", text)]
        lists.append(re.findall(r"^(?:export \* from|pub mod|import .* from) .*$", text, re.M))
    for entries in lists:
        twice = [entry for entry, count in collections.Counter(entries).items() if count > 1]
        if twice:
            found += 1
            print("REPEATED", path, twice[:4])
print("findings", found)
sys.exit(found > 0)
