import json, sys
"""Independent oracle of the bound of live entries: those unused beyond the age go first, then the least recently used beyond the key bound."""
data = json.load(sys.stdin)
out = []
for case in data["cases"]:
    rows = sorted(case["live"], key=lambda r: (r[1], r[0]))
    aged = [r for r in rows if case["now"] - r[1] > case["maxAge"]]
    kept = rows[len(aged):]
    surplus = kept[:max(0, len(kept) - case["maxKeys"])]
    out.append({"aged": [r[0] for r in aged], "surplus": [r[0] for r in surplus]})
print(json.dumps(out))
