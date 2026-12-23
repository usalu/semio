import json, re, sys
"""Independent oracle of the entry pruning decision: an entry is lost when it is no entry (no outputs list of digests) or any referenced digest is absent."""
def lost(entry, present):
    outs = entry.get("outputs")
    if not isinstance(outs, list) or any(not isinstance(o, dict) or not isinstance(o.get("sha256"), str) for o in outs): return True
    refs = [o["sha256"] for o in outs] + [entry[k] for k in ("stdout", "stderr") if isinstance(entry.get(k), str)]
    return any(not re.fullmatch(r"[0-9a-f]{64}", r) or r not in present for r in refs)
data = json.load(sys.stdin)
print(json.dumps([lost(c["entry"], set(c["present"]) | set(c.get("packed", []))) for c in data["cases"]]))
