#!/usr/bin/env python3
"""🐍️ Independent oracle of the replica stall watchdog. It shares no code with `../🟦️.ts` or `../🦀️.rs`: it reads the same language-agnostic fixture (`🧫️fixtures/🔣️.json`) and the policy of the schema and recomputes the stall verdict, the restart rate limit and the stall bound of the environment.
usage: 🐍️.py            exit 0 when every vector agrees, 1 on any mismatch
Python 3.9 compatible."""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"🧫️fixtures","🔣️.json"),encoding="utf8"))
POLICY=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
FIELDS=("done","total","progressMs","sinceMs","wallMs","startedMs")
failures=[]
def check(ok,message):
    if not ok: failures.append(message)

def natural(value):
    return type(value) is int and value>=0

def verdict(record,now,spawn,stall):
    if not isinstance(record,dict) or not isinstance(record.get("stage"),str) or not all(natural(record.get(key)) for key in FIELDS): return "invalid"
    if record["startedMs"]<spawn: return "foreign"
    if now-record["wallMs"]>POLICY["freshMs"]: return "stale"
    if record["stage"] in POLICY["pausedStages"]: return "paused"
    if stall<=0: return "ok"
    if record["done"]<record["total"]: return "stalled" if record["wallMs"]-record["progressMs"]>=stall else "ok"
    if record["stage"] in POLICY["idleStages"]: return "idle"
    return "stalled" if record["wallMs"]-record["sinceMs"]>=stall else "ok"

def restart(history,now):
    if sum(1 for at in history if now-at<POLICY["windowMs"])>=POLICY["maximumPerWindow"]: return "budget"
    return "cooldown" if any(now-at<POLICY["cooldownMs"] for at in history) else "allowed"

def stall_limit(env):
    raw=env.get("SEMIO_FLEET_BOOT_ACTIVITY_STALL_MS","")
    try: value=float(raw)
    except ValueError: return POLICY["stallMs"]
    return int(value) if raw!="" and value>=0 and value==value and value!=float("inf") else POLICY["stallMs"]

for case in FIXTURE["verdict"]:
    got=verdict(case["record"],case["nowMs"],case["spawnMs"],case.get("stallMs",POLICY["stallMs"]))
    check(got==case["expected"],"verdict %s: %s != %s"%(case["name"],got,case["expected"]))
for case in FIXTURE["restart"]:
    got=restart(case["history"],case["nowMs"])
    check(got==case["expected"],"restart %s: %s != %s"%(case["name"],got,case["expected"]))
for case in FIXTURE["limits"]:
    got=stall_limit(case["env"])
    check(got==case["expectedStallMs"],"limits %s: %s != %s"%(case["name"],got,case["expectedStallMs"]))
if failures:
    for line in failures: print("FAIL "+line)
    sys.exit(1)
print("activity watchdog oracle: all vectors agree")
