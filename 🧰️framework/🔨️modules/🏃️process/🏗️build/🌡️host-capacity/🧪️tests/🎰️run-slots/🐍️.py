"""🎰️ Independent model of the run slots and the reduced start of a run: the floor of a host, the slots its memory carries and the least a run starts with. Prints one JSON document."""
import json,os
here=os.path.dirname(os.path.abspath(__file__))
fixture=json.load(open(os.path.join(here,"🧫️fixtures.json"),encoding="utf8"))
policy=json.load(open(os.path.join(here,"..","..","..","..","..","..","🛍️products","🦑️repo","🔨️modules","📚️library","🏗️build","🔣️policy.json"),encoding="utf8"))["hostCapacity"]
memory=policy["memory"]
row=next(r for r in policy["operations"] if r["name"]=="run")
def floor(total):
    share=total*memory["floorBasisPoints"]//10000
    return min(total,max(memory["floorMinimumMegabytes"],min(memory["floorMaximumMegabytes"],share)))
def slots(total):
    limit=(total-floor(total))*memory["budgetBasisPoints"]//10000
    return max(1,limit//row["slotMegabytes"])
kind=max(policy["kinds"]["build"]["megabytes"],0)
need=row["fixedMegabytes"]+kind
print(json.dumps({"slots":[slots(t) for t in fixture["totals"]],"need":need,"minimum":row["minimumMegabytes"] if row["minimumMegabytes"]<need else None}))
