"""🧮 Independent model of the compile units admission decision.

Reads the policy constants from the schema JSON and answers, for every case on stdin
(a JSON list of {"host": {...}, "intent": {...}}), the planned units and the memory budget under a grant;
for {"history": {...}} the measured footprint of one compile unit (nearest-rank quantile, cross-checked
with numpy's inverted CDF percentile, a third-party library, whenever numpy is importable). It shares no code with the
TypeScript implementation: the share, the limits and their order are written down here once more.
"""
import json
import math
import os
import sys


def load_policy(path):
    with open(path, encoding="utf8") as handle:
        return json.load(handle)["definitions"]["Policy"]["const"]


def load_classes(path):
    root = os.path.join(os.path.dirname(os.path.abspath(path)), "..", "..", "..", "🌡️host-capacity", "🦀️cargo-grant", "🧬️schema", "🔣️.json")
    with open(root, encoding="utf8") as handle:
        return json.load(handle)["definitions"]["Policy"]["const"]


def units_fitting(classes, megabytes):
    peaks, typical = [row["megabytes"] for row in classes["unitPeakClasses"]], classes["typicalUnitMegabytes"]
    best = 1
    for count in range(1, 4096):
        if sum(peaks[:count]) + max(0, count - len(peaks)) * typical <= megabytes:
            best = count
    return best


def plan(policy, host, intent):
    units = max(1, host["cores"] * policy["shareBasisPoints"] // 10000)
    reason = "share"
    limits = []
    if intent["needed"] is not None:
        limits.append((intent["needed"], "needed"))
    if host["grantedJobs"] is not None:
        carried = 0 if host["grantedMegabytes"] is None else host["grantedMegabytes"] // host["unitMegabytes"]
        limits.append((max(host["grantedJobs"], carried), "granted"))
    if host.get("reservedJobMegabytes") is not None:
        limits.append((units_fitting(CLASSES, host["reservedJobMegabytes"]), "reservation"))
    if host["availableMegabytes"] is not None:
        spare = max(0, host["availableMegabytes"] - policy["reserveMegabytes"])
        limits.append((spare // host["unitMegabytes"], "memory"))
    for value, why in limits:
        if value < units:
            units, reason = max(1, value), why
    if host["pressure"] == "critical":
        if 1 < units:
            units, reason = 1, "pressure-critical"
    elif host["pressure"] == "warn":
        halved = math.ceil(units / policy["localPressureWarnDivisor"])
        if halved < units:
            units, reason = max(1, halved), "pressure-warn"
    minimum = max(1, -(-units * policy["minimumShareBasisPoints"] // 10000))
    budget = None if host["grantedMegabytes"] is None else max(1, host["grantedMegabytes"], units * host["unitMegabytes"])
    return {"preferred": units, "minimum": minimum, "reason": reason, "budgetMegabytes": budget}


def unit_megabytes(policy, history):
    peaks = sorted(rows[-1]["peakRssBytes"] for rows in history.values() if rows)
    if len(peaks) < policy["minimumUnitSamples"]:
        return policy["megabytesPerUnit"]
    rank = max(0, -(-len(peaks) * policy["unitQuantileBasisPoints"] // 10000) - 1)
    try:
        import numpy
    except ImportError:
        numpy = None
    if numpy is not None:
        assert int(numpy.percentile(numpy.array(peaks), policy["unitQuantileBasisPoints"] / 100, method="inverted_cdf")) == peaks[rank], (peaks, rank)
    return max(policy["minimumUnitMegabytes"], -(-peaks[rank] // 1048576))


def fixed(policy, name, cores):
    row = policy["fixedClasses"][name]
    share = max(1, cores * policy["shareBasisPoints"] // 10000)
    maximum = min(row["maximumUnits"], share)
    return {"kind": "available", "maximumParallelism": maximum, "minimumParallelism": min(row["minimumUnits"], maximum)}


def simulate(cores, requests):
    """🚦 Counted admission of FIFO requests onto `cores` free cores: each request is (minimum, preferred).

    A request starts once `minimum` cores are free and takes up to `preferred`; a request behind a blocked head waits (first come, first served).
    Returns the grants in start order for requests that start without any release.
    """
    free = cores
    granted = []
    for minimum, preferred in requests:
        if free < minimum:
            break
        take = min(preferred, free)
        free -= take
        granted.append(take)
    return granted


if __name__ == "__main__":
    policy = load_policy(sys.argv[1])
    CLASSES = load_classes(sys.argv[1])
    cases = json.load(sys.stdin)
    out = []
    for case in cases:
        if "history" in case:
            out.append(unit_megabytes(policy, case["history"]))
        elif "fixed" in case:
            out.append(fixed(policy, case["fixed"], case["cores"]))
        elif "requests" in case:
            out.append(simulate(case["cores"], case["requests"]))
        else:
            out.append(plan(policy, case["host"], case["intent"]))
    json.dump(out, sys.stdout)
