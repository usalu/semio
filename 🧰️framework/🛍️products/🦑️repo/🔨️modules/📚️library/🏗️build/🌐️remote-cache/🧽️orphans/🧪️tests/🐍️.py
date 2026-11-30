import json,sys

def due(policy,case):
    rows=sorted(((t,h) for h,t in case["created"]),key=lambda r:(r[0],r[1]))
    return [h for t,h in rows if case["now"]-t>=policy["graceMs"]][:policy["batch"]]

fixture=json.load(open(sys.argv[1]))
policy=fixture["policy"]
print(json.dumps({"due":[due(policy,c) for c in fixture["due"]],"tracked":[c["tracked"]<policy["maximumTracked"] for c in fixture["tracked"]]}))
