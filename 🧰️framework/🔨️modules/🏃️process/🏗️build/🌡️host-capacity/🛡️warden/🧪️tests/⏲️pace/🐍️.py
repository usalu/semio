import json, math, sys

def pace(policy, base, cost, tight):
    duty = policy["dutyTightBasisPoints"] if tight else policy["dutyCalmBasisPoints"]
    needed = math.ceil(max(0, cost) * (10000 - duty) / duty)
    return min(max(base, needed), max(base, policy["paceMaximumMilliseconds"]))

doc = json.load(sys.stdin)
print(json.dumps([pace(doc["policy"], c["baseMilliseconds"], c["costMilliseconds"], c["tight"]) for c in doc["cases"]]))
