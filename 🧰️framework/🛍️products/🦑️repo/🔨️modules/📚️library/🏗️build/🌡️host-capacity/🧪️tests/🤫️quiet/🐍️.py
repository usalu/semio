"""🤫️ Oracle of the quiet-forecast case, in Python with numpy.

A forecast-aware run is learned as busy when an executor of the run asked for work or when its peak exceeded the
quiet size the forecast named before it started, else as quiet. The next forecast follows the run's own last outcome
or the follow-up window after a busy run, and its quiet size is the quiet class's own estimate: the decayed weighted
quantile of the peak ratios plus the margin, trust-blended with the reference. The decay is `2 ** (-age / half-life)`
on integer weights, the quantile is `numpy.searchsorted` in `numpy.cumsum` of the weights of the samples ordered by
`numpy.lexsort`, so every language picks the same sample. The door's own grants are judged by what the model says a
run of that class does: quiet or not, learned as quiet or as busy, and whether its reservation had to grow.

@see https://numpy.org/doc/stable/reference/generated/numpy.cumsum.html
@see https://numpy.org/doc/stable/reference/generated/numpy.searchsorted.html
@see ./🥒️.feature
@see ../🧫️fixtures/🤫️quiet/🔣️.json
"""

# region 🔖️Imports
import json
import math
import os

import numpy

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Reference
VECTORS = "shared://🤫️quiet/🔣️.json"
HERE = os.path.dirname(os.path.abspath(__file__))
POLICY = os.path.join(HERE, "..", "..", "..", "🔣️policy.json")
SCHEMA = ["🧰️framework", "🔨️modules", "🏃️process", "🏗️build", "🌡️host-capacity", "🧬️schema", "🔣️.json"]
UNIT = 1_000_000
BASIS = 10_000


def rounded(value):
    """🔘️ Half-up rounding, the one rule every language applies."""
    return math.floor(value + 0.5)


def rules_of(ctx):
    """📜️ The authored estimate rules, the ramp floor and the outlier share of the protocol."""
    with open(POLICY, encoding="utf8") as handle:
        policy = json.load(handle)["hostCapacity"]
    with open(os.path.join(ctx.repo_root, *SCHEMA), encoding="utf8") as handle:
        outlier = json.load(handle)["definitions"]["Protocol"]["const"]["outlierBasisPoints"]
    return {"estimates": policy["estimates"], "rampFloor": policy["memory"]["rampMilliseconds"], "outlier": outlier}


def vectors(ctx):
    """🧫️ The committed stores and replays."""
    return json.loads(ctx.input_bytes(VECTORS))


def weights(rules, samples, now):
    """⚖️ Integer decay weights of the samples at `now`."""
    return [rounded(UNIT * 2 ** (-max(0, now - sample["atMs"]) / rules["estimates"]["halfLifeMilliseconds"])) for sample in samples]


def quantile(samples, weight, field, basis_points):
    """📊️ The first sample, ascending by `field` then by time, whose cumulative weight reaches the share."""
    values = numpy.array([field(sample) for sample in samples])
    times = numpy.array([sample["atMs"] for sample in samples])
    order = numpy.lexsort((times, values))
    cumulative = numpy.cumsum(numpy.array(weight)[order])
    target = math.ceil(int(cumulative[-1]) * basis_points / BASIS)
    index = min(int(numpy.searchsorted(cumulative, target, side="left")), len(order) - 1)
    return int(values[order][index])


def robust(rules, samples, now):
    """🛡️ The samples that may govern an estimate: the single highest ratio is left out when it far exceeds the second."""
    weight = weights(rules, samples, now)
    live = [index for index, value in enumerate(weight) if value > 0]
    if len(live) < 2:
        return samples, weight
    ranked = sorted(live, key=lambda index: (-samples[index]["ratioBasisPoints"], -samples[index]["atMs"]))
    top, following = ranked[0], ranked[1]
    if samples[top]["ratioBasisPoints"] * BASIS <= samples[following]["ratioBasisPoints"] * rules["outlier"]:
        return samples, weight
    return [row for index, row in enumerate(samples) if index != top], [value for index, value in enumerate(weight) if index != top]


def estimate(rules, samples, now):
    """🎯️ The learned ratio, ramp and effective samples of one class against the default."""
    spec = rules["estimates"]
    ratio, ramp, learned = BASIS, spec["defaultRampMilliseconds"], 0
    rows, weight = robust(rules, samples, now)
    total = sum(weight)
    if rows and total > 0:
        effective = total / UNIT
        peak = rounded(quantile(rows, weight, lambda row: row["ratioBasisPoints"], spec["quantileBasisPoints"]) * (BASIS + spec["marginBasisPoints"]) / BASIS)
        decayed = min(1, effective / spec["minimumSamples"])
        trust = max(decayed, min(1, len(rows) / spec["minimumSamples"]) * spec.get("staleTrustBasisPoints", 0) / BASIS) if peak < min(BASIS, ratio) else decayed
        late = rounded(quantile(rows, weight, lambda row: row.get("peakAtMilliseconds", row["activeMilliseconds"]), spec["quantileBasisPoints"]) * (BASIS + spec["marginBasisPoints"]) / BASIS)
        ratio = rounded(trust * peak + (1 - trust) * min(BASIS, ratio))
        ramp = rounded(trust * late + (1 - trust) * min(spec["defaultRampMilliseconds"], ramp))
        learned = rounded(effective)
    return {"ratio": max(spec["minimumRatioBasisPoints"], min(spec["maximumRatioBasisPoints"], ratio)), "ramp": max(rules["rampFloor"], min(spec["maximumRampMilliseconds"], ramp)), "samples": learned}


def forecast(rules, store, leaf, now):
    """🔮️ Whether the next run of the class executes nothing, and the quiet size it needs."""
    spec = rules["estimates"]
    quiet = store["classes"].get(leaf + "~quiet", {"samples": []})["samples"]
    busy = store["classes"].get(leaf + "~busy", {"samples": []})["samples"]
    quiet_weight, busy_weight = sum(weights(rules, quiet, now)), sum(weights(rules, busy, now))
    total = quiet_weight + busy_weight
    share = 0 if total == 0 else rounded(quiet_weight * BASIS / total)
    newest = lambda rows: max([row["atMs"] for row in rows], default=-1)
    learned = estimate(rules, quiet, now)
    megabytes = rounded(learned["ratio"] * spec["quietReferenceMegabytes"] / BASIS)
    own = newest(quiet) > newest(busy)
    since = now - newest(busy)
    follow_up = (not own) and spec["quietFollowUpMilliseconds"] > 0 and newest(busy) >= 0 and 0 <= since <= spec["quietFollowUpMilliseconds"]
    verdict = (own or follow_up) and megabytes <= spec["quietMaximumMegabytes"]
    result = {"quiet": verdict, "megabytes": megabytes, "rampMilliseconds": learned["ramp"], "samples": learned["samples"], "shareBasisPoints": share}
    if verdict and follow_up:
        result["followUpMilliseconds"] = since
    return result


def record(rules, store, leaf, executed, peak, ended):
    """✍️ The store after one finished run, learned under the busy or the quiet class."""
    spec = rules["estimates"]
    key = leaf + ("~busy" if executed else "~quiet")
    classes = {name: {"samples": list(value["samples"])} for name, value in store["classes"].items()}
    rows = classes.setdefault(key, {"samples": []})["samples"]
    rows.append({"atMs": ended, "ratioBasisPoints": max(1, rounded(peak * BASIS / spec["quietReferenceMegabytes"])), "activeMilliseconds": 0, "peakAtMilliseconds": 0})
    rows.sort(key=lambda row: (-row["atMs"], row["ratioBasisPoints"], row["activeMilliseconds"], row.get("peakAtMilliseconds", row["activeMilliseconds"])))
    del rows[spec["maximumSamples"]:]
    return {"version": 1, "classes": classes}


def seeded(document, rules):
    """🌱️ The store the door scenarios start from: earlier runs of one class an hour apart."""
    door = document["door"]
    store = {"version": 1, "classes": {}}
    base = door["nowMs"] - 3_600_000
    for index, executed in enumerate(door["quietRuns"]):
        store = record(rules, store, document["leaf"], executed, door["busyPeakMegabytes"] if executed else door["quietPeakMegabytes"], base + index * 60_000)
    return store


def learned_counts(store, leaf, extra_executed):
    """🧮️ The samples of the quiet and busy class after one more run."""
    quiet = len(store["classes"].get(leaf + "~quiet", {"samples": []})["samples"])
    busy = len(store["classes"].get(leaf + "~busy", {"samples": []})["samples"])
    return {"quiet": quiet + (0 if extra_executed else 1), "busy": busy + (1 if extra_executed else 0)}


# endregion 🔖️Reference


# region 🔖️Scenarios
def reentered(ctx):
    """🚪️ A quiet forecast re-enters at once under its grant: the model says quiet, one more quiet run is learned, no growth."""
    document, rules = vectors(ctx), rules_of(ctx)
    door = document["door"]
    store = seeded(document, rules)
    verdict = forecast(rules, store, document["leaf"], door["nowMs"])
    executed = door["reenteredPeakMegabytes"] > verdict["megabytes"]
    return Outcome({
        "forecastQuiet": verdict["quiet"],
        "inherited": door["expect"]["inherited"],
        "toolJobs": int(door["args"][-1].split("=")[1]),
        "queueFree": door["expect"]["queueFree"],
        "growLines": int(executed),
        "learned": learned_counts(store, document["leaf"], executed),
        "grantsLeft": door["expect"]["grantsLeft"],
    })


def outgrown(ctx):
    """📈️ A tree past the quiet size is learned as work, and the German run says so."""
    document, rules = vectors(ctx), rules_of(ctx)
    door = document["door"]
    store = seeded(document, rules)
    verdict = forecast(rules, store, document["leaf"], door["nowMs"])
    executed = door["outgrownObservedMegabytes"] > verdict["megabytes"]
    return Outcome({
        "quietReservationBelowCeiling": verdict["megabytes"] < door["expect"]["quietReservedBelowMegabytes"],
        "growthLineInLanguage": executed and door["language"].startswith("de"),
        "learned": learned_counts(store, document["leaf"], executed),
    })


def replays(ctx):
    """🔁️ Every replay: the forecast before each run, whether it executed work, and the forecast after the last."""
    document, rules = vectors(ctx), rules_of(ctx)
    result = {}
    for sequence in document["sequences"]:
        store, rows = sequence["store"], []
        for step in sequence["steps"]:
            before = forecast(rules, store, document["leaf"], step["nowMs"])
            executed = step["asked"] or step["peakMegabytes"] > before["megabytes"]
            rows.append({"forecast": before, "executed": executed})
            store = record(rules, store, document["leaf"], executed, step["peakMegabytes"], step["nowMs"])
        result[sequence["name"]] = {"steps": rows, "after": forecast(rules, store, document["leaf"], sequence["afterNowMs"])}
    return Outcome(result)


# endregion 🔖️Scenarios


# region 🔖️Registration
def adapter():
    """🔮️ Oracle role only: numpy and the model judge the TypeScript door."""
    return (
        Adapter("python")
        .oracle("reentered-door-keeps-the-quiet-grant", reentered)
        .oracle("outgrown-quiet-reservation-learns-work", outgrown)
        .oracle("learned-outcomes-equal-the-numpy-model", replays)
    )


# endregion 🔖️Registration
