"""🐍️ Independent reading of the capacity rules a cache collection is admitted by: which learned phase classes count, and what is left to reserve."""
import json
import math
import sys

data = json.load(sys.stdin)
rules, outlier = data["rules"], data["outlierBasisPoints"]
phases = ["phase:assembly", "phase:plan", "phase:rebuild"]


def excluded(operation, planned):
    if planned or operation in ("cargo", "command"):
        return phases
    return phases[:2] if operation == "maintenance" else []


def half_up(value):
    return math.floor(value + 0.5)


def live(samples):
    rows = [(s, half_up(1_000_000 * 2 ** (-s["ageMilliseconds"] / rules["halfLifeMilliseconds"]))) for s in samples]
    ranked = sorted((r for r in rows if r[1] > 0), key=lambda r: (-r[0]["ratioBasisPoints"], r[0]["ageMilliseconds"]))
    if len(ranked) >= 2 and ranked[0][0]["ratioBasisPoints"] * 10000 > ranked[1][0]["ratioBasisPoints"] * outlier:
        rows.remove(ranked[0])
    return rows


def quantile(rows, field):
    ordered = sorted(rows, key=lambda r: (r[0][field], -r[0]["ageMilliseconds"]))
    target, seen = math.ceil(sum(w for _, w in rows) * rules["quantileBasisPoints"] / 10000), 0
    for sample, weight in ordered:
        seen += weight
        if seen >= target:
            return sample[field]
    return ordered[-1][0][field]


def margin(value):
    return half_up(value * (10000 + rules["marginBasisPoints"]) / 10000)


def reservation(case, classes):
    default, operation = case["defaultMegabytes"], case["operation"]
    skip = excluded(operation, False)
    floor = 0
    for name in ("phase:assembly", "phase:plan"):
        rows = [] if name in skip else live(classes.get(name, []))
        if rows:
            trust = min(1, sum(w for _, w in rows) / 1_000_000 / rules["minimumSamples"])
            learned = margin(quantile(rows, "ratioBasisPoints") * rules["phaseReferenceMegabytes"] / 10000)
            size = max(rules["minimumMegabytes"], min(rules["maximumPhaseMegabytes"], half_up(trust * learned + (1 - trust) * default)))
            floor = max(floor, size)
    ratio = 10000
    for name in ("cache", "cache:gc"):
        rows = live(classes.get(name, []))
        if not rows:
            ratio = min(10000, ratio)
            continue
        peak = margin(quantile(rows, "ratioBasisPoints"))
        trust = min(1, sum(w for _, w in rows) / 1_000_000 / rules["minimumSamples"])
        if peak < min(10000, ratio):
            trust = max(trust, min(1, len(rows) / rules["minimumSamples"]) * rules["staleTrustBasisPoints"] / 10000)
        ratio = half_up(trust * peak + (1 - trust) * min(10000, ratio))
    ratio = max(rules["minimumRatioBasisPoints"], min(rules["maximumRatioBasisPoints"], ratio))
    return max(half_up(default * ratio / 10000), rules["minimumMegabytes"], floor)


print(json.dumps({
    "exclusions": [excluded(c["operation"], c["planned"]) for c in data["exclusions"]],
    "admissions": [reservation(c, {k: v for k, v in data["classes"].items() if k in c.get("classes", data["classes"])}) for c in data["admissions"]],
}))
