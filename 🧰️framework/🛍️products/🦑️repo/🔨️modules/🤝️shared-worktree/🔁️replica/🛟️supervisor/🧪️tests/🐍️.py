#!/usr/bin/env python3
"""🐍️ Independent oracle of the supervision rules. It shares no code with `../🟦️.ts` or `../🦀️.rs`: it reads the same language-agnostic fixture (`🧫️fixtures/🔣️.json`) and recomputes the stall rule, the log stamp, the end rule of the shim and the restart timeline with the standard library.
usage: 🐍️.py            exit 0 when every vector agrees, 1 on any mismatch
Python 3.9 compatible."""
import datetime,hashlib,json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"🧫️fixtures","🔣️.json"),encoding="utf8"))
failures=[]
def check(ok,message):
    if not ok: failures.append(message)

def stamp(line,at):
    if line=="": return line
    text=datetime.datetime.fromtimestamp(at/1000,datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.")+"%03dZ"%(at%1000)
    return '{"at":"%s",%s'%(text,line[1:]) if line.startswith("{") and line.endswith("}") else text+" "+line

def jitter(origin,digest,span):
    return 0 if span<=0 else int.from_bytes(hashlib.sha256((origin+"\0"+digest).encode()).digest()[:4],"big")%span

def play(case):
    rule,started,origin=case["rule"],case["started"],case["origin"]
    defer=float("inf") if rule["deferLimit"] is None else rule["deferLimit"]
    adopt=None;verdict=None;checking=False;out=[]
    for step in case["steps"]:
        now,obs=step["now"],step["observed"]
        if obs is not None:
            if obs==started: adopt=verdict=None;checking=False
            elif adopt is None or adopt[0]!=obs:
                adopt=(obs,now,adopt[2] if adopt else now);verdict=None;checking=False
        got="idle"
        if adopt is not None:
            quiet=min(adopt[1]+rule["stable"],adopt[2]+defer)
            if now>=quiet:
                if verdict is not None and not verdict[0] and verdict[1] is not None and now>=verdict[1] and verdict[2]==adopt[0]: verdict=None
                if verdict is None and not checking: checking=True;got="check"
                elif verdict is not None and verdict[0] and verdict[2]==adopt[0]:
                    at=quiet+jitter(origin,adopt[0],rule["jitterSpan"])
                    uptime=max(rule["minimumUptime"],rule["returnAfter"] if adopt[0]==started else 0)
                    if now>=at and now-case["bootAt"]>=uptime and (not step["busy"] or now-at>=rule["busyCap"]): got="restart"
        check(got==step["expected"],"%s at %d: %s != %s"%(case["name"],now,got,step["expected"]))
        answer=step.get("answer")
        if got=="check" and adopt is not None and answer is not None:
            checking=False
            if answer=="ok": verdict=(True,None,adopt[0])
            elif answer=="refuse": verdict=(False,None,adopt[0])
            elif answer=="retryable": verdict=(False,step["retryAt"],adopt[0])
            else: verdict=None
for case in FIXTURE["stall"]:
    check((case["phase"]=="run" and case["stallMs"]>0 and case["nowMs"]-case["progressAtMs"]>=case["stallMs"])==case["expected"],"stall %s"%case)
for case in FIXTURE["stamp"]: check(stamp(case["line"],case["atMs"])==case["expected"],"stamp %s"%case["line"])
for case in FIXTURE["exits"]:
    stop=case["stopping"] or case["code"] in (0,75) or case["ranSeconds"]>=20
    check(("stop" if stop else "retry")==case["expected"],"exit %s"%case)
for case in FIXTURE["restart"]: play(case)
if failures:
    for line in failures: print("FAIL "+line)
    sys.exit(1)
print("supervisor oracle: all vectors agree")
