"""⚖️ Independent Python oracle of the wait-or-compile decision of a unit that a peer already compiles (standard library only): reads the corpus and the overhead from the policy file and prints one JSON row per case."""
import json, math, sys

def decide(case, overhead):
    limits = case["limits"]
    expected = case.get("expectedMs")
    basis = limits["defaultExpectedMilliseconds"] if expected is None else expected
    bound = min(limits["maximumMilliseconds"], max(limits["minimumMilliseconds"], math.ceil(limits["factor"] * basis)))
    own, holder = case.get("ownCostMs"), case.get("holderExpectedMs")
    if own is not None and holder is not None and holder - own > overhead:
        return {"action": "compile", "reason": "holder-slower-than-own", "boundMs": bound}
    if case["waitedMs"] >= bound:
        return {"action": "compile", "reason": "bound", "boundMs": bound}
    return {"action": "wait", "reason": "waiting", "boundMs": bound}

corpus = json.load(open(sys.argv[1], encoding="utf-8"))
overhead = json.load(open(sys.argv[2], encoding="utf-8"))["definitions"]["Policy"]["const"]["fleet"]["overheadMilliseconds"]
print(json.dumps([decide(case["input"], overhead) for case in corpus["cases"]]))
