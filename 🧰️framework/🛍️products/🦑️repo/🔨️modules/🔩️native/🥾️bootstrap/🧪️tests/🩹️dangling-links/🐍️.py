"""🩹️ Independent model of the bootstrap's dangling dependency-link removal: prints, per case, which links it removes.
@see ./🔣️.json
"""
import json,re,sys
V=json.load(open(sys.argv[1],encoding="utf-8"))
out=[]
for case in V["cases"]:
    links=case["links"]
    roots={"node_modules","🧰️framework/🛍️products/🦑️repo/node_modules"}
    triggered=any(l["path"] in roots and not l["exists"] for l in links)
    out.append([triggered and not l["exists"] and not l["path"].startswith(".cache/") and re.fullmatch(r"\.cache/b/d/m/j/.+/node_modules",l["target"]) is not None for l in links])
print(json.dumps(out))
