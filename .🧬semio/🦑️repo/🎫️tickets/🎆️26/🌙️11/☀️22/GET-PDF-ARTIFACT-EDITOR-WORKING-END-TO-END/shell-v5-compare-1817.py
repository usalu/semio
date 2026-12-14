"""⚖️ Compare separately admitted virtual-check diagnostics by multiplicity."""
import collections, json, sys
from pathlib import Path
def load(name):
    text = Path(name).read_text()
    return json.JSONDecoder().raw_decode(text[text.index('{\n  "phase"'):])[0]
candidate, baseline = map(load, sys.argv[1:3])
for key in ("patchHash", "configHash", "preimages"):
    if candidate[key] != baseline[key]: raise SystemExit(f"Inconclusive: {key} differs")
if candidate["phase"] != "candidate" or baseline["phase"] != "baseline": raise SystemExit("Incorrect phases")
def key(d): return json.dumps([d["file"], d["code"], d["category"], d["message"]], ensure_ascii=False)
old = collections.Counter(map(key, baseline["diagnostics"]))
new = collections.Counter(map(key, candidate["diagnostics"]))
print(json.dumps({"candidate": len(candidate["diagnostics"]), "baseline": len(baseline["diagnostics"]), "candidateOnly": [{"diagnostic": json.loads(k), "count": n} for k, n in (new-old).items()], "baselineOnly": [{"diagnostic": json.loads(k), "count": n} for k, n in (old-new).items()]}, ensure_ascii=False, indent=2))
