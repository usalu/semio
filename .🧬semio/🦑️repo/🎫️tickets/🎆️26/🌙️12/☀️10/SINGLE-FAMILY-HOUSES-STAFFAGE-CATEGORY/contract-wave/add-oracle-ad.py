"""Atomic oracle registration of part ad: python3 add-oracle-ad.py '<json list: id, eco, package, version, implementation, capabilities, rationale[, packages]>'. Re-reads the registry, replaces an entry of the same id."""
import json, os, runpy, sys
E = runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), "add-oracle-E.py"))
for table, extra in (("HOME", {"d3-scale": "https://d3js.org/d3-scale", "mathjs": "https://mathjs.org", "CoolProp": "http://www.coolprop.org", "pyet": "https://pyet.readthedocs.io"}), ("REPO", {"mathjs": "https://github.com/josdejong/mathjs", "CoolProp": "https://github.com/CoolProp/CoolProp", "pyet": "https://github.com/pyet-org/pyet"}), ("LIC", {"mathjs": "Apache-2.0", "CoolProp": "MIT", "pyet": "GPL-3.0", "d3-scale": "ISC"})):
    for k, v in extra.items():
        E[table].setdefault(k, v)
E["add"](*json.loads(sys.argv[1]))
