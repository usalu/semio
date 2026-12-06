"""🧯️ Independent Python oracle for host admission. Warden guard, warden danger and swap-out above the policy rate block a start. Under permitted host conditions, unknown memory allows a start. A unit that fits the parent grant while nothing runs starts whatever the host spare is, unless the warden is shedding (danger, or guard with suspended subjects): then only the stall rescue (forced) starts it, and swap holds it as before. A unit that cannot fit its forecast waits until it fits or the idle wait bound expires. A managed final that needs physical room waits on unknown memory and never waits out, unless the stall rescue forced it: then the idle wait bound applies to it as well, and a forced unit (it holds the admission door) additionally waits until the free memory reaches its estimate."""
import json, sys


def decide(policy, case):
    available = case["availableBytes"]
    shed = case["wardenLevel"] == "danger" or (case["wardenLevel"] == "guard" and case.get("wardenShedding", False))
    granted = not case.get("strictPhysicalRoom", False) and case.get("granted", False) and case["runningUnits"] == 0 and (not shed or case.get("forced", False))
    own_overrun = case.get("alone", False) and case["runningUnits"] == 0 and case["wardenLevel"] == "guard" and case.get("wardenTrigger") == "grant"
    if not granted and not own_overrun and case["wardenLevel"] in ("guard", "danger"):
        return {"admit": False, "reason": "warden"}
    if case.get("swapOutBytesPerSecond", 0) > policy["swapOutBytesPerSecond"]:
        return {"admit": False, "reason": "swap"}
    if granted:
        return {"admit": True, "reason": "granted"}
    if case.get("alone", False) and case["runningUnits"] == 0 and (case["wardenLevel"] == "calm" or own_overrun):
        return {"admit": True, "reason": "alone"}
    physical = case.get("requirePhysicalRoom", False) or case.get("strictPhysicalRoom", False)
    if available is None:
        return {"admit": False, "reason": "available"} if physical else {"admit": True, "reason": "unknown"}
    margin = case["totalBytes"] * policy["available"]["marginBasisPoints"] // 10000
    room = available - margin - case["runningUnrealizedBytes"]
    if case["predictedBytes"] <= room:
        return {"admit": True, "reason": "fits"}
    bound = policy["available"]["waitMilliseconds"] * (2 if case["cancelled"] else 1)
    if not case.get("strictPhysicalRoom", False) and (not physical or case.get("forced", False)) and case["wardenLevel"] == "calm" and case["runningUnits"] == 0 and (not case.get("forced", False) or available >= case["predictedBytes"]) and case["waitedMilliseconds"] >= bound:
        return {"admit": True, "reason": "waited-out"}
    return {"admit": False, "reason": "available"}


def main():
    with open(sys.argv[1], encoding="utf-8") as handle:
        policy = json.load(handle)["definitions"]["Policy"]["const"]
    with open(sys.argv[2], encoding="utf-8") as handle:
        corpus = json.load(handle)
    print(json.dumps([decide(policy, case["input"]) for case in corpus["cases"]]))


main()
