"""Atomically adds oracle entries to the staffage registry: python3 add-oracle-ae.py '<json list of [id, ecosystem, package, version, repoUrl, license, homepage, implementation, capability, rationale, extraPackages]>'. Re-reads the registry, replaces an entry of the same id, writes in one step."""
import json, os, sys, tempfile
P = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔮️oracles/🔣️.json"
for id, eco, package, version, repo, lic, home, impl, cap, why, extra in json.loads(sys.argv[1]):
    d = json.load(open(P, encoding="utf-8"))
    d["oracles"] = [o for o in d["oracles"] if o["id"] != id]
    o = {"id": id, "kind": "third-party-library", "ecosystem": eco, "package": package, "version": version}
    if extra:
        o["packages"] = extra
    o.update({"source": {"repository": repo, "license": lic}, "engine": {"family": package, "implementation": impl, "version": version}, "capabilities": [cap], "comparisonProfiles": ["ordered-json-v1"], "license": lic, "testOnly": True, "productionReachable": False, "networkDuringExecution": False, "platforms": ["darwin-arm64", "darwin-x64", "linux-x64", "linux-arm64", "win32-x64"], "homepage": home, "rationale": why})
    d["oracles"].append(o)
    fd, tmp = tempfile.mkstemp(dir=os.path.dirname(P))
    with os.fdopen(fd, "w", encoding="utf-8") as f:
        json.dump(d, f, indent=2, ensure_ascii=False); f.write("\n")
    os.replace(tmp, P)
    print("registered", id)
