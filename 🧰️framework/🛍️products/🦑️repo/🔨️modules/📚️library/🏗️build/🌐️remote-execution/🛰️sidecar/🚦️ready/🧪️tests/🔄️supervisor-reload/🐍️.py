#!/usr/bin/env python3
"""🐍️ Independent oracle of `readySupervisorReloadV1`: it reads only the policy of the readiness schema and the scenarios of `🔣️.json` and prints the action of every step. Python 3.9 compatible."""
import json,os
HERE=os.path.dirname(os.path.abspath(__file__))
policy=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]["supervisorReload"]
cases=json.load(open(os.path.join(HERE,"🔣️.json"),encoding="utf8"))
def run(scenario):
    out=[];digest=None;since=first=0
    for step in scenario["steps"]:
        now=step["nowMs"]
        if step["current"]==cases["started"]:
            digest=None;out.append("same");continue
        if digest is None:
            digest=step["current"];since=first=now
        elif digest!=step["current"]:
            digest=step["current"];since=now
        if now-cases["startedMs"]<policy["minimumIntervalMilliseconds"]:out.append("waiting")
        elif now-since>=policy["quietMilliseconds"] or now-first>=policy["maximumDeferralMilliseconds"]:out.append("reload")
        else:out.append("settling")
    return out
print(json.dumps([run(s) for s in cases["scenarios"]]))
