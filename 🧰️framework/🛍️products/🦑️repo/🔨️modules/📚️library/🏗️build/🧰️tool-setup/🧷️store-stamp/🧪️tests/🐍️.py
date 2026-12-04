import json, sys

cases = json.load(sys.stdin)["cases"]


def decide(case):
    if not case["keyAvailable"] or case["bypassed"]:
        return {"funded": True, "said": False, "sealed": False}
    evidence = not case["evidenceFails"] and case["envelope"] and not case["pending"] and case["funding"]
    if evidence and case["sealedMatches"]:
        return {"funded": False, "said": True, "sealed": False}
    return {"funded": True, "said": False, "sealed": not case["sourceMovedDuring"]}


json.dump([decide(case) for case in cases], sys.stdout)
