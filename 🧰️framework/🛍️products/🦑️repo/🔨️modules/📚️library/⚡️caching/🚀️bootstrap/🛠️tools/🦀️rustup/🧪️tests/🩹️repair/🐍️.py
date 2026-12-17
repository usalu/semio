"""🐍️ Independent oracle of the toolchain repair vectors: plays the marker and repair decisions of the fixture with the schema policy and no TypeScript code.
@see ./🔣️.json
@see ../../🧬️schema/🔣️.json
"""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"🔣️.json"),encoding="utf-8"))
P=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf-8"))["definitions"]["Protocol"]["const"]
bad=[]
for c in F["markers"]:
    if any(m in c["output"] for m in P["brokenToolchainMarkers"])!=c["expect"]: bad.append("marker: "+c["name"])
for c in F["repairs"]:
    got=c["directory"] and (c["force"] or not c["manifest"])
    if got!=c["expect"]: bad.append("repair: "+c["name"])
if P["toolchainManifest"]!=F["protocol"]["toolchainManifest"] or P["updateHashDirectory"]!=F["protocol"]["updateHashDirectory"] or len(P["brokenToolchainMarkers"])!=F["protocol"]["markerCount"]: bad.append("protocol differs")
if bad: print("\n".join(bad)); sys.exit(1)
