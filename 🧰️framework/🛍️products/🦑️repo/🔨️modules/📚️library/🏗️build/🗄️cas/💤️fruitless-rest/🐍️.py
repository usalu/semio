"""💤️ Independent model of the rest after fruitless passes: reads the policy and the vectors given as arguments, plays each case tick by tick and prints the ticks at which a pass runs as JSON.
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import json,math,sys
P=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Policy"]["const"]
V=json.load(open(sys.argv[2],encoding="utf-8"))

def limit(step,free,reserve):
    wait=P["waitMilliseconds"][min(step,len(P["waitMilliseconds"])-1)]
    for row in P["shortest"]:
        if free*10000<reserve*row["belowReserveBasisPoints"]:return min(wait,row["maximumMilliseconds"])
    return wait

def play(case):
    ran,rest=[],None
    for tick in range(case["ticks"]):
        now=tick*V["tickMilliseconds"];free=[row["free"] for row in case["volume"] if row["tick"]<=tick][-1];freed=sum(row["bytes"] for row in case.get("freed",[]) if row["tick"]==tick)
        if free>=V["reserve"]:rest=None;continue
        if rest is not None:
            step,since,had=rest;fell=had-free>=min(P["fallBytes"],math.ceil(had*P["fallBasisPoints"]/10000))
            if not fell and now-since<limit(step,free,V["reserve"]):
                if freed>=P["fruitfulBytes"]:rest=None
                continue
        ran.append(tick);rest=None if freed>=P["fruitfulBytes"] else (0 if rest is None else rest[0]+1,now,free)
    return ran

print(json.dumps([play(case) for case in V["cases"]]))
