import json, re, sys
"""Independent oracle of the session pins of a unit cache root: the keys of fresh, bounded `.jsonl` pin files."""
data = json.load(sys.stdin)
policy = data["policy"]
key = re.compile(r"^[0-9a-f]{%d}$" % policy["pinKeyCharacters"])
out = []
for case in data["cases"]:
    keys = set()
    for f in case["files"]:
        size = len(f["body"].encode()) + f.get("padBytes", 0)
        if not f["name"].endswith(".jsonl") or size > policy["pinMaximumFileBytes"] or case["now"] - (case["now"] - f["ageMs"]) > policy["pinTtlMilliseconds"]:
            continue
        keys.update(line for line in f["body"].split("\n") if key.match(line))
    out.append(sorted(keys))
print(json.dumps(out))
