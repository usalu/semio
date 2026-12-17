import json, sys

def settles(case):
    return "plan" in case["retire"]

print(json.dumps([settles(case) for case in json.load(sys.stdin)["cases"]]))
