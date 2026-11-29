#!/usr/bin/env python3
"""🐍️ Independent model of the adaptive owner wave (standard library only): reads the fixture, derives the next wave of every case from the declared policy with exact integer arithmetic (fixed time = elapsed - variable, the budget left holds so many owners at the measured time per owner, clamped between the base and the minimum of the maximum and the growth) and the changes a later wave still treats as changes; prints {"waves": [...], "absorbed": [...]}."""
import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
policy = fixture["policy"]


def scaled(value, basis_points):
    if basis_points is not None and 0 < basis_points < 10000:
        return max(1, value * basis_points // 10000)
    return max(1, value)


def next_wave(case):
    basis = case.get("basisPoints")
    base = scaled(policy["ownerWave"], basis)
    inferred = case.get("inferred")
    if inferred is None or inferred < 0:
        return base
    maximum = max(base, scaled(policy["ownerWaveMaximum"], basis))
    elapsed = max(1, case["elapsedMilliseconds"])
    variable = elapsed if case.get("variableMilliseconds") is None else min(elapsed, max(1, case["variableMilliseconds"]))
    room = policy["ownerWaveBudgetMilliseconds"] - (elapsed - variable)
    fitting = base if room <= 0 else case["size"] * room // variable
    growth = policy["ownerWaveGrowth"] if inferred * 4 <= case["size"] else policy["ownerWaveGrowthInferring"]
    return max(base, min(maximum, case["size"] * growth, fitting))


SCRIPT = "\U0001F4DC\uFE0Fscript.ts"


def absorbed(case):
    if case["waves"] <= 0:
        return list(case["paths"])
    return [path for path in case["paths"] if not (path.endswith(".feature") or path.endswith(SCRIPT))]


print(json.dumps({"waves": [next_wave(case) for case in fixture["cases"]], "absorbed": [absorbed(case) for case in fixture["absorbed"]]}, ensure_ascii=False))
