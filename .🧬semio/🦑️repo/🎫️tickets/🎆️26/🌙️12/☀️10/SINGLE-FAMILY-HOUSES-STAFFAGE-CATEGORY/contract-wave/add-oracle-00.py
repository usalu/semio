"""Adds one oracle entry (generic package metadata as arguments), re-reading the registry and replacing it atomically: python3 add-oracle-00.py '<json object with id, ecosystem, package, version, repository, license, homepage, implementation, capabilities, rationale[, packages]>'"""
import json, os, sys, tempfile
P = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔮️oracles/🔣️.json"
a = json.loads(sys.argv[1])
d = json.load(open(P, encoding="utf-8"))
d["oracles"] = [o for o in d["oracles"] if o["id"] != a["id"]]
o = {"id": a["id"], "kind": "third-party-library", "ecosystem": a["ecosystem"], "package": a["package"], "version": a["version"]}
if a.get("packages"): o["packages"] = a["packages"]
o.update({"source": {"repository": a["repository"], "license": a["license"]}, "engine": {"family": a["package"], "implementation": a["implementation"], "version": a["version"]}, "capabilities": a["capabilities"], "comparisonProfiles": ["ordered-json-v1"], "license": a["license"], "testOnly": True, "productionReachable": False, "networkDuringExecution": False, "platforms": ["darwin-arm64", "darwin-x64", "linux-x64", "linux-arm64", "win32-x64"], "homepage": a["homepage"], "rationale": a["rationale"]})
d["oracles"].append(o)
fd, tmp = tempfile.mkstemp(dir=os.path.dirname(P))
with os.fdopen(fd, "w", encoding="utf-8") as f:
    json.dump(d, f, indent=2, ensure_ascii=False); f.write("\n")
os.replace(tmp, P); print("registered", a["id"])
