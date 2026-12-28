"""🐍️ Independent oracle: recomputes the charge, the committed and the not yet resident memory of every case."""
import json
import math
import pathlib

corpus = json.loads(pathlib.Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
memory = corpus["memory"]


def part(value, basis):
    return math.ceil(value * basis / 10000)


def charged(grant, age, low):
    booked, held = grant["reservedMegabytes"], grant["observedMegabytes"]
    if grant.get("footprintUnknown"):
        return booked
    found = [booked]
    if held and age >= memory["settledAfterMilliseconds"]:
        found.append(max(part(held, memory["retainedKeepBasisPoints"]), held + memory["retainedKeepMegabytes"]))
    elastic = memory["elastic"]
    since = age - elastic["warmupMilliseconds"]
    if "peakMegabytes" in grant and grant["observations"] >= elastic["minimumObservations"] and since >= 0:
        margin = max(elastic["marginMinimumMegabytes"], elastic["riseFactor"] * grant["riseMegabytes"])
        span = elastic["convergeMilliseconds"]
        found.append(booked - (booked - min(booked, held + margin)) * min(since, span) // span)
    idle = memory["idle"]
    if held is not None and low is not None and low >= idle["adoptedAfterMilliseconds"] and held * 10000 < booked * idle["releaseBasisPoints"]:
        found.append(max(idle["serviceKeepMegabytes"], part(held, idle["keepBasisPoints"])))
    blind = memory["unobserved"]
    if held is None and age >= blind["afterMilliseconds"]:
        found.append(max(blind["keepMegabytes"], part(booked, blind["keepBasisPoints"])))
    return min(found)


for case in corpus["cases"]:
    grant, age = case["grant"], case["ageMilliseconds"]
    booked, held = grant["reservedMegabytes"], grant["observedMegabytes"] or 0
    charge = charged(grant, age, case["lowAgeMilliseconds"])
    unrealized = booked if grant.get("footprintUnknown") else max(0, charge - held)
    if age < memory["rampMilliseconds"] and not grant.get("footprintUnknown"):
        ahead = min(age + memory["rampLookaheadMilliseconds"], memory["rampMilliseconds"])
        unrealized = min(unrealized, max(0, math.ceil(charge * ahead / memory["rampMilliseconds"]) - held))
    print(json.dumps([charge, max(charge, held), unrealized]))
