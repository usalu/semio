"""Independent model of the ramp slots and of the charge of a grant that was never measured; reads the shipped policy and the live sample, never the TypeScript or Rust implementation. Prints one JSON document."""
import json, math, os, sys
here = os.path.dirname(os.path.abspath(__file__))
policy = json.load(open(os.path.join(here, "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"), encoding="utf8"))["hostCapacity"]
sample = json.load(open(os.path.join(here, "🧫️live-sample.json"), encoding="utf8"))
memory = policy["memory"]

def floor_of(total):
    share = total * memory["floorBasisPoints"] // 10000
    return min(total, max(memory["floorMinimumMegabytes"], min(memory["floorMaximumMegabytes"], share)))

def slots(total):
    return max(memory["maximumRamping"], (total - floor_of(total)) // max(1, policy["gates"]["cargo"]["megabytes"]))

def unit_peak(grant):
    rules = memory.get("unitPeak")
    if rules is None or grant.get("unitPeakMegabytes") is None:
        return 0
    return min(grant["reservedMegabytes"], math.ceil(grant["unitPeakMegabytes"] * (10000 + rules["marginBasisPoints"]) / 10000))

def unmeasured_commit(grant, now):
    age = now - grant.get("resumedAtMs", grant["admittedAtMs"])
    ramp = grant.get("rampMilliseconds", memory["rampMilliseconds"])
    if grant.get("observedMegabytes") is not None or age < ramp or grant.get("retainReservation") or grant["operation"] == "graph-plan":
        return None
    rules = memory["unobserved"]
    kept = grant["reservedMegabytes"] if age < rules["afterMilliseconds"] else min(grant["reservedMegabytes"], max(rules["keepMegabytes"], math.ceil(grant["reservedMegabytes"] * rules["keepBasisPoints"] / 10000)))
    return max(kept, unit_peak(grant))

now = sample["host"]["atMs"]
print(json.dumps({
    "slots": [slots(total) for total in (4096, 8192, 16384, 32768, 65536)],
    "unmeasured": {grant["id"]: unmeasured_commit(grant, now) for grant in sample["grants"] if unmeasured_commit(grant, now) is not None},
    "afterMilliseconds": memory["unobserved"]["afterMilliseconds"],
}))
