"""🐍 Independent oracle of the headroom a stage writer must find (standard library only). usage: python -I this.py fixture.json schema.json"""
import json, math, sys
from fractions import Fraction

fixture = json.load(open(sys.argv[1], encoding="utf8"))
policy = json.load(open(sys.argv[2], encoding="utf8"))["definitions"]["Policy"]["const"]
MiB = 1024 ** 2


def need(case):
    allocation, size = fixture["allocationMiB"] * MiB, case["inputMiB"] * MiB
    if len(case["samples"]) < policy["stageMinimumRows"] or size <= 0:
        return allocation
    ratio = max(Fraction(growth, source) for growth, source in case["samples"])
    learned = math.ceil(ratio * size * (10000 + policy["stageMarginBasisPoints"]) / 10000)
    return min(allocation, max(policy["stageFloorBytes"], learned))


print(json.dumps([need(case) for case in fixture["cases"]]))
