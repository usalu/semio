"""🪢️ Independent model of the resolution of a hold-and-wait when a running grant asks to grow in place: a grant stalls when a request of its own work (its in-place growth, or a growth beside it) waited the deadlock time; when every grant that is not lent stalls, grants are preempted, batch before interactive, youngest first, until a waiting request of a grant that stays fits what is spare plus what the victims hold (their observed memory once settled); otherwise nobody is preempted."""
import json,os
fixture=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🧫️fixtures","🔣️.json"),encoding="utf8"))
def resolve(c):
    now,limit=fixture["nowMs"],fixture["deadlockMilliseconds"]
    roots=[g for g in c["grants"] if not g.get("lent")]
    stalled={w["grant"] for w in c["growths"] if now-w["arrivedMs"]>=limit and any(g["id"]==w["grant"] and not g.get("lent") for g in c["grants"])}
    if not roots or any(g["id"] not in stalled for g in roots): return {"kind":"none"}
    order=sorted(roots,key=lambda g:(0 if g["priority"]=="batch" else 1,-g["admittedMs"],g["id"]))
    victims,released=[],0
    for g in order:
        victims.append(g["id"]); released+=g["observed"]
        need=lambda w:w["megabytes"]+(next(x["reserved"] for x in c["grants"] if x["id"]==w["grant"]) if w["inPlace"] else 0)
        waiting=[w["megabytes"] for w in c["queued"]]+[need(w) for w in c["growths"] if w["grant"] not in victims]
        if any(m<=c["spareMegabytes"]+released for m in waiting): return {"kind":"preempt","victims":victims,"releasedMegabytes":released}
    return {"kind":"none"}
print(json.dumps({c["name"]:resolve(c) for c in fixture["cases"]}))
