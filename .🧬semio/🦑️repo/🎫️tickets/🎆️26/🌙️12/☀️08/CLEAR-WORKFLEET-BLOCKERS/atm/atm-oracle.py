"""🔮️ Independent oracle of ATM: recomputes every verdict of atm-vectors.json from the rules in design-atm.md without sharing code with the Rust or TypeScript twins. Run: python3 -I atm-oracle.py [vectors.json]."""
import json,sys
V=json.load(open(sys.argv[1] if len(sys.argv)>1 else "atm-vectors.json"))
P=V["policy"]
def guard(c):
    local,applied,base,inc=c["local"],c["applied"],c["base"],c["incoming"]
    if local==inc: return "same"
    untouched=local==applied and not(local is None and applied is None)
    fresh=local is None and applied is None
    if fresh: return "apply"
    if local is None: return "set-back" if c["staleTree"] else "local-deleted"
    if untouched: return "stale-base" if c["relation"]=="ahead" else "apply"
    if local==base or c["published"]: return "apply"
    return "set-back" if c["staleTree"] else "diverged"
def gate(c):
    live=c["size"]-c["superseded"]-c["foreign"]
    assert c["missing"]+c["ready"]+c["conflicts"]+c["superseded"]+c["foreign"]==c["size"],c["name"]
    if live<=0 or c["hlcAgeSeconds"]>P["horizonSeconds"]: return "release"
    if c["conflicts"]: return "conflict"
    if c["missing"]:
        return "abandon" if c["ageSeconds"]>=P["abandonSeconds"] else "escalate" if c["ageSeconds"]>=P["waitSeconds"] else "wait"
    return "veto" if c["vetoed"] else "apply"
def plan(c):
    members,odd=[],[]
    for f in c["files"]:
        (odd if f["path"].startswith((".git/",".cache/")) or f["bytes"]>P["maxBytes"] else members).append(f)
    members.sort(key=lambda f:f["path"]);chunks=[[]];used=0
    for f in members:
        if chunks[-1] and (len(chunks[-1])==P["maxMembers"] or used+f["bytes"]>P["maxBytes"]): chunks.append([]);used=0
        chunks[-1].append(f);used+=f["bytes"]
    sets=[[f["path"] for f in k] for k in chunks if len(k)>=P["minMembers"]]
    unmarked=sorted([f["path"] for f in odd]+[f["path"] for k in chunks if len(k)<P["minMembers"] for f in k])
    return sets,unmarked
bad=0
for group,fn in(("baseGuards",guard),("setVerdicts",gate)):
    for c in V[group]:
        got=fn(c)
        if got!=c["verdict"]: bad+=1;print("MISMATCH",group,c["name"],got,c["verdict"])
for c in V["setPlans"]:
    got=plan(c)
    if list(got)!=[c["sets"],c["unmarked"]]: bad+=1;print("MISMATCH plan",c["name"],got)
print(len(V["baseGuards"])+len(V["setVerdicts"])+len(V["setPlans"]),"vectors,",bad,"mismatches")
sys.exit(1 if bad else 0)
