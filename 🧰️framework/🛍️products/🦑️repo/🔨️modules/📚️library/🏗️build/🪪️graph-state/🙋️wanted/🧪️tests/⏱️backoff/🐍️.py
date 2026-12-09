#!/usr/bin/env python3
"""🐍️ Independent model of the refresh backoff and of the read sizing (standard library only): the wait after the n-th failure in a row is initial * (factor/10000)^(n-1) as an exact fraction, floored and capped; a read is sized at peak plus margin, rounded up to the step, within a minimum and a maximum. The numbers come from the declared schema, never from the code under test. Prints delays, sizes, classes and the sequence."""
import json, sys
from fractions import Fraction

doc = json.load(open(sys.argv[1], encoding="utf-8"))
schema = json.load(open(sys.argv[2], encoding="utf-8"))
server = schema["definitions"]["Server"]["const"]
backoff, sizing = server["refreshBackoff"], server["readSizing"]


def delay(reason, failures):
    row = backoff[reason]
    wait = Fraction(row["initialMilliseconds"]) * Fraction(row["factorBasisPoints"], 10000) ** (failures - 1)
    return min(row["maximumMilliseconds"], int(wait))


def size(peak):
    if peak <= 0:
        return None
    raised = -((-peak * sizing["marginBasisPoints"]) // 10000)
    stepped = -((-raised) // sizing["roundMegabytes"]) * sizing["roundMegabytes"]
    return max(sizing["minimumMegabytes"], min(sizing["maximumMegabytes"], stepped))


def classify(row):
    if row["warden"]:
        return "memory-kill"
    if row["stopped"] is not None:
        return {"memory-overrun": "overrun"}.get(row["stopped"], row["stopped"])
    return "killed" if row["status"] == 137 else "failed"


def sequence(rows):
    state, out = None, []
    for row in rows:
        failures = state["failures"] + 1 if state and state["reason"] == row["cause"] else 1
        state = {"reason": row["cause"], "failures": failures, "untilMs": row["atMs"] + delay(row["cause"], failures)}
        out.append(state)
    return out


print(json.dumps({
    "delays": [delay(r["reason"], r["failures"]) for r in doc["delays"]],
    "sizes": [size(r["peak"]) for r in doc["sizes"]],
    "classes": [classify(r) for r in doc["classes"]],
    "sequence": sequence(doc["sequence"]),
}))
