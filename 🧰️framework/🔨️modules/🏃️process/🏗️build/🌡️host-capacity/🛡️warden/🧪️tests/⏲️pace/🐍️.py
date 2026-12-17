import json, math, sys

def pace(policy, base, cost, tight, urgent):
    duty = policy["dutyTightBasisPoints"] if tight else policy["dutyCalmBasisPoints"]
    needed = math.ceil(max(0, cost) * (10000 - duty) / duty)
    max_delay = policy["paceMaximumMilliseconds"]
    if urgent:
        max_delay = min(max_delay, policy["urgentPaceMaximumMilliseconds"])
    return min(max(base, needed), max(base, max_delay))

doc = json.load(sys.stdin)
print(json.dumps([pace(doc["policy"], c["baseMilliseconds"], c["costMilliseconds"], c["tight"], c.get("urgent", False)) for c in doc["cases"]]))
