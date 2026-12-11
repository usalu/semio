"""Adds one oracle entry to the staffage registry (re-reads the file, appends, keeps two-space indent)."""
import json, sys
P = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔮️oracles/🔣️.json"
HOME = {"ajv": "https://ajv.js.org", "three": "https://threejs.org", "d3-scale": "https://d3js.org/d3-scale", "shapely": "https://shapely.readthedocs.io", "numpy": "https://numpy.org", "anastruct": "https://anastruct.readthedocs.io", "trimesh": "https://trimesh.org", "scipy": "https://scipy.org", "jsonschema": "https://python-jsonschema.readthedocs.io"}
REPO = {"ajv": "https://github.com/ajv-validator/ajv", "three": "https://github.com/mrdoob/three.js", "d3-scale": "https://github.com/d3/d3-scale", "shapely": "https://github.com/shapely/shapely", "numpy": "https://github.com/numpy/numpy", "anastruct": "https://github.com/ritchie46/anaStruct", "trimesh": "https://github.com/mikedh/trimesh", "scipy": "https://github.com/scipy/scipy"}
LIC = {"ajv": "MIT", "three": "MIT", "d3-scale": "ISC", "shapely": "BSD-3-Clause", "numpy": "BSD-3-Clause", "anastruct": "GPL-3.0", "trimesh": "MIT", "scipy": "BSD-3-Clause"}

def add(id, eco, package, version, implementation, capabilities, rationale, packages=None):
    d = json.load(open(P, encoding="utf-8"))
    if any(o["id"] == id for o in d["oracles"]):
        d["oracles"] = [o for o in d["oracles"] if o["id"] != id]
    o = {"id": id, "kind": "third-party-library", "ecosystem": eco, "package": package, "version": version}
    if packages: o["packages"] = packages
    o.update({"source": {"repository": REPO[package], "license": LIC[package]}, "engine": {"family": package, "implementation": implementation, "version": version}, "capabilities": capabilities, "comparisonProfiles": ["ordered-json-v1"], "license": LIC[package], "testOnly": True, "productionReachable": False, "networkDuringExecution": False, "platforms": ["darwin-arm64", "darwin-x64", "linux-x64", "linux-arm64", "win32-x64"], "homepage": HOME[package], "rationale": rationale})
    d["oracles"].append(o)
    open(P, "w", encoding="utf-8").write(json.dumps(d, ensure_ascii=False, indent=2) + "\n")

if __name__ == "__main__":
    add(*json.loads(sys.argv[1]))
