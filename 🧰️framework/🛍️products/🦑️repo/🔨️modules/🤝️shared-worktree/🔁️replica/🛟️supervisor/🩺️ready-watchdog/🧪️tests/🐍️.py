#!/usr/bin/env python3
"""🐍️ Independent oracle of the readiness watchdog of the replica supervisor. It shares no code with `../🟦️.ts` or `../🦀️.rs`: it reads the same language-agnostic fixture (`🧫️fixtures/🔣️.json`) and the policy of the schema and recomputes the verdict on the readiness record, the restart rate limit and the blocker texts.
usage: 🐍️.py            exit 0 when every vector agrees, 1 on any mismatch
Python 3.9 compatible."""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"🧫️fixtures","🔣️.json"),encoding="utf8"))
SCHEMA=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]
POLICY=SCHEMA["Policy"]["const"]
failures=[]
def check(ok,message):
    if not ok: failures.append(message)

def natural(value):
    return type(value) is int and value>=0

def verdict(record,agent,alive,now,spawn):
    updated=record.get(POLICY["record"]["field"]) if isinstance(record,dict) else None
    if not natural(updated): return "unknown"
    if now-spawn<POLICY["expireMs"]: return "young"
    if now-updated<POLICY["expireMs"]: return "fresh"
    pid=agent.get("pid") if isinstance(agent,dict) else None
    if not (type(pid) is int and pid>0) or not alive: return "agent-down"
    started=agent.get("startedMs")
    if natural(started) and now-started<POLICY["expireMs"]: return "agent-young"
    return "expired"

def restart(history,now):
    if sum(1 for at in history if now-at<POLICY["windowMs"])>=POLICY["maximumPerWindow"]: return "budget"
    return "cooldown" if any(now-at<POLICY["cooldownMs"] for at in history) else "allowed"

for case in FIXTURE["verdict"]:
    got=verdict(case["record"],case["agent"],case["agentAlive"],case["nowMs"],case["spawnMs"])
    check(got==case["expected"],"verdict %s: %s != %s"%(case["name"],got,case["expected"]))
for case in FIXTURE["restart"]:
    got=restart(case["history"],case["nowMs"])
    check(got==case["expected"],"restart %s: %s != %s"%(case["name"],got,case["expected"]))
for case in FIXTURE["report"]:
    row=SCHEMA["Report"]["const"]["states"][case["state"]]
    check(row["severity"]==case["expectedSeverity"] and row["summary"]==case["expectedSummary"],"report %s"%case["name"])
    for text in (row["suggestion"]["en"],row["suggestion"]["de"]): check("{evidence}" in text,"report %s names no evidence"%case["name"])
if failures:
    for line in failures: print("FAIL "+line)
    sys.exit(1)
print("ready watchdog oracle: all vectors agree")
