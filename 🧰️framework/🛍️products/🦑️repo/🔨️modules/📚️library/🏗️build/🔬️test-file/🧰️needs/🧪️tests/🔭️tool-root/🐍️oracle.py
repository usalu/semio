import json, sys

def judge(case, tools):
    code = case["verify"]
    if code == 0:
        return {"met": True, "unmet": [], "setupCalls": 0, "unusable": None, "verifyCalls": len(tools)}
    if code != 1:
        return {"met": False, "unmet": list(tools), "setupCalls": 0, "unusable": "exit %d" % code, "verifyCalls": 1}
    healed = case["setup"] == 0 and case["heals"]
    return {"met": healed, "unmet": [] if healed else list(tools), "setupCalls": 1, "unusable": None, "verifyCalls": 2 * len(tools)}

doc = json.load(open(sys.argv[1], encoding="utf8"))
print(json.dumps({c["name"]: judge(c, doc["tools"]) for c in doc["cases"]}, sort_keys=True))
