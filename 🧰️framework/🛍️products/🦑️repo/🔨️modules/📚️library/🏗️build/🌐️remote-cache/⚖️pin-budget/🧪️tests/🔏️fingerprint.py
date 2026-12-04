"""🔏️ Independent model of the pin fingerprint and of the pass rule: FNV-1a over the low and the high 32-bit word of every number, in order; a pass is due when there is no previous write, the fingerprint changed, the renewal passed or the clock went back. Reads {"folds":[{"values":[..]}],"due":[{...}]} from stdin and writes the same shape."""
import json
import sys

SEED, PRIME, MASK = 2166136261, 16777619, 0xFFFFFFFF


def fold(values, state=SEED):
    h = state & MASK
    for v in values:
        h = ((h ^ (v & MASK)) * PRIME) & MASK
        h = ((h ^ ((v >> 32) & MASK)) * PRIME) & MASK
    return h


def due(case):
    p = case["previous"]
    return p is None or p["fingerprint"] != case["fingerprint"] or case["now"] - p["writtenAt"] >= case["renew"] or case["now"] < p["writtenAt"]


data = json.load(sys.stdin)
json.dump({"folds": [fold(c["values"]) for c in data["folds"]], "due": [due(c) for c in data["due"]]}, sys.stdout)
