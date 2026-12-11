"""Atomically registers one staffage oracle: reg-00.py id package version ecosystem capability repository license homepage rationale [module]. Re-reads the registry, skips an existing id."""
import json, os, sys, tempfile
REG = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔮️oracles/🔣️.json"
i, pkg, ver, eco, cap, repo, lic, home, why = sys.argv[1:10]
reg = json.load(open(REG, encoding="utf-8"))
if any(o["id"] == i for o in reg["oracles"]):
    print("exists", i); sys.exit(0)
reg["oracles"].append({"id": i, "kind": "third-party-library", "ecosystem": eco, "package": pkg, "version": ver, "source": {"repository": repo, "license": lic}, "engine": {"family": pkg, "implementation": pkg, "version": ver}, "capabilities": [cap], "comparisonProfiles": ["ordered-json-v1"], "license": lic, "testOnly": True, "productionReachable": False, "networkDuringExecution": False, "platforms": ["darwin-arm64", "darwin-x64", "linux-x64", "linux-arm64", "win32-x64"], "homepage": home, "rationale": why})
fd, tmp = tempfile.mkstemp(dir=os.path.dirname(REG))
with os.fdopen(fd, "w", encoding="utf-8") as f:
    json.dump(reg, f, indent=2, ensure_ascii=False); f.write("\n")
os.replace(tmp, REG)
print("added", i)
