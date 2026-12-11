"""usage: add-oracle-af.py id ecosystem package version capability family implementation 'rationale' [license repo home]  -- atomically adds a staffage oracle (re-reads the registry, skips present ids)."""
import json, os, sys, tempfile
REG = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔮️oracles/🔣️.json"
HOME = {"mathjs": ("https://mathjs.org", "https://github.com/josdejong/mathjs", "Apache-2.0"), "numpy": ("https://numpy.org", "https://github.com/numpy/numpy", "BSD-3-Clause"), "jsdom": ("https://github.com/jsdom/jsdom", "https://github.com/jsdom/jsdom", "MIT"), "ajv": ("https://ajv.js.org", "https://github.com/ajv-validator/ajv", "MIT"), "shapely": ("https://shapely.readthedocs.io", "https://github.com/shapely/shapely", "BSD-3-Clause"), "lxml": ("https://lxml.de", "https://github.com/lxml/lxml", "BSD-3-Clause")}
i, eco, pkg, ver, cap, fam, impl, why = sys.argv[1:9]
home, repo, lic = HOME[pkg]
extra = json.loads(sys.argv[9]) if len(sys.argv) > 9 else []
entry = {"id": i, "kind": "third-party-library", "ecosystem": eco, "package": pkg, "version": ver, "source": {"repository": repo, "license": lic}, "engine": {"family": fam, "implementation": impl, "version": ver}, "capabilities": [cap], "comparisonProfiles": ["ordered-json-v1"], "license": lic, "testOnly": True, "productionReachable": False, "networkDuringExecution": False, "platforms": ["darwin-arm64", "darwin-x64", "linux-x64", "linux-arm64", "win32-x64"], "homepage": home, "rationale": why}
if extra: entry["packages"] = extra
reg = json.load(open(REG, encoding="utf-8"))
if any(o["id"] == i for o in reg["oracles"]): print("exists", i); sys.exit(0)
reg["oracles"].append(entry)
fd, tmp = tempfile.mkstemp(dir=os.path.dirname(REG))
with os.fdopen(fd, "w", encoding="utf-8") as f: json.dump(reg, f, indent=2, ensure_ascii=False); f.write("\n")
os.replace(tmp, REG); print("added", i)
