#!/usr/bin/env python3
"""🐍️ Independent oracle of the snapshot-on-lag rules. It shares no code with `../🟦️.ts` or `../🦀️.rs`: it reads the same language-agnostic fixture (`🧫️fixtures/🔣️.json`) and the policy of the schema and recomputes the verdict on a joiner, its pace, the election rank and the decision of a host.
usage: 🐍️.py            exit 0 when every vector agrees, 1 on any mismatch
Python 3.9 compatible."""
import json,math,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"🧫️fixtures","🔣️.json"),encoding="utf8"))
POLICY=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
failures=[]
def check(ok,message):
    if not ok: failures.append(message)

def minutes(behind,rate):
    return None if rate is None else behind/max(rate,POLICY["minimumRatePerMinute"])

def verdict(behind,rate,saves):
    m=minutes(behind,rate)
    if not (behind>POLICY["lagEvents"] or (m is not None and m>POLICY["catchUpMinutes"])): return "ok"
    return "switch" if saves is not None and saves>=POLICY["switchSavesEvents"] else "publish"

def pace(samples,now):
    if not samples: return None
    present=samples[-1]
    for sample in samples:
        if present["atMs"]-sample["atMs"]>=POLICY["sampleMinimumMilliseconds"] and now-sample["atMs"]<=POLICY["sampleWindowMilliseconds"]:
            return max(0.0,(sample["behind"]-present["behind"])/((present["atMs"]-sample["atMs"])/60000.0))
    return None

def rank(number,origin,fails):
    if origin.endswith(POLICY["serverSuffix"]) and fails==0: return 0.0
    h=2166136261
    for byte in ("%d\n%s"%(number,origin)).encode("utf8"):
        h=((h^byte)*16777619)%4294967296
    return h/4294967296.0

def backoff(count):
    return 0 if count<=0 else min(POLICY["backoffMaximumMilliseconds"],POLICY["backoffBaseMilliseconds"]*2**(count-1))

def decide(i):
    now=i["nowMs"]
    if not i["needed"]: return ("none",0,None)
    view=i["view"];latest=view["latest"]
    if view["lastPublishedMs"] is not None and view["lastPublishedMs"]+POLICY["cooldownMilliseconds"]-now>0: return ("cooldown",view["lastPublishedMs"]+POLICY["cooldownMilliseconds"]-now,None)
    window=view["windowPublished"]
    if window["count"]>=POLICY["maximumPerWindow"] and window["oldestMs"] is not None and window["oldestMs"]+POLICY["budgetWindowMilliseconds"]-now>0: return ("cooldown",window["oldestMs"]+POLICY["budgetWindowMilliseconds"]-now,None)
    if not i["eligible"]: return ("ineligible",0,None)
    if latest is not None and latest["outcome"] is None:
        rest=latest["lastBeatMs"]+POLICY["leaseMilliseconds"]-now
        if rest>0: return ("held",rest,latest["number"])
    if view["failures"]["lastMs"] is not None:
        rest=view["failures"]["lastMs"]+backoff(view["failures"]["count"])-now
        if rest>0: return ("backoff",rest,None)
    since=now if i["readySinceMs"] is None else i["readySinceMs"]
    rest=math.ceil(i["rank"]*POLICY["electionWindowMilliseconds"])-(now-since)
    if rest>0: return ("staggering",rest,None)
    return ("claim",0,(latest["number"] if latest is not None else 0)+1)

for case in FIXTURE["verdict"]:
    got=verdict(case["behindEvents"],case["ratePerMinute"],case["newestSavesEvents"]);m=minutes(case["behindEvents"],case["ratePerMinute"])
    check(got==case["expected"],"verdict %s: %s != %s"%(case["name"],got,case["expected"]))
    check((m is None and case["expectedMinutes"] is None) or (m is not None and case["expectedMinutes"] is not None and abs(m-case["expectedMinutes"])<1e-9),"minutes %s"%case["name"])
for case in FIXTURE["rate"]:
    got=pace(case["samples"],case["nowMs"])
    check((got is None and case["expected"] is None) or (got is not None and case["expected"] is not None and abs(got-case["expected"])<1e-9),"rate %s: %s != %s"%(case["name"],got,case["expected"]))
def jump(case):
    if not case["automatic"] or (case["triedMs"] is not None and case["nowMs"]-case["triedMs"]<POLICY["jumpRetryMilliseconds"]) or case["behindEvents"]<case["catchUpEvents"]: return "skip"
    return "jump" if case["savesEvents"] is not None and case["savesEvents"]>=case["catchUpEvents"] else "look"
for case in FIXTURE["jump"]:
    check(jump(case)==case["expected"],"jump %s: %s != %s"%(case["name"],jump(case),case["expected"]))
for case in FIXTURE["rank"]:
    got=rank(case["number"],case["origin"],case["failures"])
    check(abs(got-case["expected"])<1e-12,"rank %s: %s != %s"%(case["name"],got,case["expected"]))
for case in FIXTURE["decision"]:
    got=decide(case["input"])
    check(got==(case["expected"],case["expectedWaitMs"],case["expectedNumber"]),"decision %s: %s != %s"%(case["name"],got,(case["expected"],case["expectedWaitMs"],case["expectedNumber"])))
if failures:
    for line in failures: print("FAIL "+line)
    sys.exit(1)
print("lag snapshot oracle: all vectors agree")
