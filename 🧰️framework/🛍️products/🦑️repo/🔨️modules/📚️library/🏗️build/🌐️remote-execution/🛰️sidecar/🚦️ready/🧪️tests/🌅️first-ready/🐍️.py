import json,sys
DAY=86400000
def stale_of(a,v):
    return [n for n in a["stages"] if n in v["stale"]]
def first(a,v):
    if v["marker"] or not v["repo"]:return None
    if v["failure"] is not None and v["failure"]["code"] not in a["keeping"]:return None
    stale=stale_of(a,v)
    if not stale:return None
    exempt=a["blocked"].get(v["standing"]["stage"],[]) if v.get("standing") and v["standing"]["ageDays"]*DAY<=a["maximum"] else []
    for n in stale:
        if n in exempt:continue
        if n in v["never"]:return None
        if v["ageDays"][n]*DAY>a["maximum"]:return None
    return stale
def index(a,v):
    stale=stale_of(a,v)
    if not stale or not v["repo"]:return 0
    if v["marker"]:return a["stages"].index(stale[0])
    for n in stale:
        if n in v["never"] or v["ageDays"][n]*DAY>a["maximum"]:return a["stages"].index(n)
    return a["stages"].index(stale[0])
a=json.loads(sys.argv[1])
print(json.dumps([{"first":first(a,v),"index":index(a,v)} for v in a["vectors"]]))
