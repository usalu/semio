import json, re, sys
"""Independent oracle of the entry pruning decision: why an entry goes (no entry, or its first absent object with the role that names it), or nothing when it stays."""
def why(entry, present):
    none = {"cause": "malformed", "role": None, "digest": None}
    outs = entry.get("outputs")
    if not isinstance(outs, list) or any(not isinstance(o, dict) or not isinstance(o.get("sha256"), str) for o in outs): return none
    refs = [("output", o["sha256"]) for o in outs] + [(k, entry[k]) for k in ("stdout", "stderr") if isinstance(entry.get(k), str)]
    if any(not re.fullmatch(r"[0-9a-f]{64}", r) for _, r in refs): return none
    return next(({"cause": "missing", "role": role, "digest": r} for role, r in refs if r not in present), None)
data = json.load(sys.stdin)
print(json.dumps([why(c["entry"], set(c["present"]) | set(c.get("packed", []))) for c in data["cases"]]))
