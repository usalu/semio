import json,sys,re
request=json.load(sys.stdin)
stall=request["stall"];grace=request["grace"];fraction=request["fraction"]
PHASE=re.compile(r"^[a-z]{1,40}$")
def idle(claim,now):
    p=claim.get("progress")
    return None if p is None else max(0,now-max(p["advancedMs"],p["beatMs"]))
def finished(claim):
    p=claim.get("progress")
    return p is not None and p["finishTotal"]>0 and p["finishDone"]/p["finishTotal"]>=fraction
def reason(claim,now,current):
    if claim["state"]!="held" or claim.get("ask") is not None:return None
    holder=claim.get("holder");digest=holder["digest"] if holder else ""
    if current and digest and digest!=current and not finished(claim):return "stale-code"
    i=idle(claim,now)
    return "stalled" if i is not None and i>=stall else None
def deposed(claim,now):
    ask=claim.get("ask")
    return ask is not None and now-ask["atMs"]>=grace
def advance(previous,event,now):
    valid=lambda v:isinstance(v,int) and not isinstance(v,bool) and v>=0
    phase=event["phase"] if isinstance(event.get("phase"),str) and PHASE.match(event["phase"]) else (previous["phase"] if previous else "start")
    done=event["done"] if valid(event.get("done")) else (previous["done"] if previous else 0)
    total=event["total"] if valid(event.get("total")) else (previous["total"] if previous else 0)
    beats=max(event["beats"],previous["beats"] if previous else 0) if valid(event.get("beats")) else (previous["beats"] if previous else 0)
    moved=previous is None or phase!=previous["phase"] or done>previous["done"]
    beaten=previous is None or beats>previous["beats"]
    finishing=event.get("phase")=="owners" and valid(event.get("done"))
    return {"phase":phase,"done":done,"total":total,"advancedMs":now if moved else previous["advancedMs"],"beats":beats,"beatMs":now if beaten else previous["beatMs"],
            "finishDone":max(done,previous["finishDone"] if previous else 0) if finishing else (previous["finishDone"] if previous else 0),
            "finishTotal":total if finishing else (previous["finishTotal"] if previous else 0)}
out={"decisions":[{"reason":reason(c["claim"],c["now"],c.get("current")),"idleMs":idle(c["claim"],c["now"]),"deposed":deposed(c["claim"],c["now"])} for c in request["cases"]],
     "advances":[advance(a.get("previous"),a["event"],a["now"]) for a in request["advances"]]}
print(json.dumps(out))
