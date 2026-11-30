"""🐍️ Independent oracle of `repo claim` and of the land claim check: replays the fixture scenarios and land cases with its own small model of declared file claims (first claimer wins, a folder claim ends with a slash, a claim lives two hours from its last refresh) and derives the agent name rule with a regular expression; prints the mismatches against the expected values of the fixture."""
import json,os,re,sys
TTL=7200000
here=os.path.dirname(os.path.abspath(__file__))
fx=json.load(open(os.path.join(here,"🧫️fixtures","🔣️.json"),encoding="utf8"))
bad=[]
def norm(text):
    if text.startswith("/") or "\\" in text or re.match(r"^[A-Za-z]:",text):return None
    parts=[p for p in text.split("/") if p not in("","." )]
    if not parts or ".." in parts:return None
    return "/".join(parts)+("/" if text.endswith("/") else "")
def resolve(text):
    out=[]
    for p in text.split("/"):
        if p in("","."):continue
        if p=="..":
            if not out:return None
            out.pop();continue
        out.append(p)
    return "/".join(out)+("/" if text.endswith("/") and out else "") if out else None
def overlap(a,b):return a==b or(a.endswith("/") and b.startswith(a)) or(b.endswith("/") and a.startswith(b))
def live(claims,at):return[c for c in claims if at-c["at"]<TTL]
def add(claims,agent,path,at):
    claims[:]=live(claims,at)
    if any(c["agent"]!=agent and overlap(c["path"],path) for c in claims):return False
    for c in claims:
        if c["agent"]==agent and c["path"]==path:c["at"]=at;return True
    claims.append({"agent":agent,"path":path,"at":at});return True
for scenario in fx["scenarios"]:
    claims=[]
    for index,step in enumerate(scenario["steps"]):
        argv=step["argv"];at=step["at"];agent=step["agent"];code=0
        sub=argv[0];rest=argv[1:];flags=[a for a in rest if a.startswith("--")];paths=[a for a in rest if not a.startswith("--")]
        if sub not in("add","release","list","who") or any(f not in("--fixed","--json") and not f.startswith("--note=") for f in flags):code=2
        elif sub!="list" and not paths:code=2
        else:
            claims[:]=live(claims,at)
            if sub!="list":
                norms=[]
                for p in paths:
                    r=resolve(p)
                    if r is None:code=2;break
                    norms.append(norm(r) if not p.endswith("/") else r)
            if code==0 and sub=="add":
                for p in norms:
                    if not add(claims,agent,p,at):code=1
            elif code==0 and sub=="release":
                for p in norms:claims[:]=[c for c in claims if not(c["agent"]==agent and c["path"]==p)]
        seen=sorted((c["path"],c["agent"]) for c in live(claims,at))
        want=sorted((c["path"],c["agent"]) for c in step["claims"])
        if code!=step["exit"] or seen!=want:bad.append((scenario["id"],index,code,step["exit"],seen,want))
for case in fx["land"]:
    claims=[]
    for event in sorted(case["claims"],key=lambda e:e["atMs"]):
        claims[:]=live(claims,event["atMs"])
        if any(c["agent"]!=event["agent"] and overlap(c["path"],event["path"]) for c in claims):continue
        for c in claims:
            if c["agent"]==event["agent"] and c["path"]==event["path"]:c["at"]=event["atMs"];break
        else:claims.append({"agent":event["agent"],"path":event["path"],"at":event["atMs"],"since":event["atMs"]})
    held=[]
    for path in case["paths"]:
        rivals=[c for c in live(claims,case["now"]) if c["agent"]!=case["lane"] and overlap(c["path"],path)]
        if rivals:
            first=sorted(rivals,key=lambda c:(c["since"],c["path"],c["agent"]))[0]
            held.append({"path":path,"holder":first["agent"],"heldPath":first["path"]})
    if held!=case["held"]:bad.append((case["id"],held,case["held"]))
for row in fx["agents"]:
    name=re.sub(r"[^A-Za-z0-9._-]","_",row["input"]);name=re.sub(r"^[^A-Za-z0-9]+","",name)[:40]
    if not re.match(r"^[A-Za-z0-9][A-Za-z0-9._-]{0,39}$",name):name="agent"
    if name!=row["agent"]:bad.append(("agent",row["input"],name,row["agent"]))
for row in bad:print("MISMATCH",row)
print(len(fx["scenarios"]),"scenarios",len(fx["land"]),"land cases",len(fx["agents"]),"agent names;",len(bad),"mismatches")
sys.exit(1 if bad else 0)
