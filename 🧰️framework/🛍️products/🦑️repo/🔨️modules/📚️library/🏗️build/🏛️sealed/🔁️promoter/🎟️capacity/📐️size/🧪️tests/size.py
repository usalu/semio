"""📐️ Independent Python oracle (standard library only) of the size of a tooling publication and of the rung it degrades to while it waits. It reads the rules from `promotion.verify.publication` of the sealed policy and writes the vectors `size.json`: the learned peak plus a bounded margin, a stopped run taught as a lower bound without margin, the cap of a fraction of the physical memory, the segmented size, and the rung after a wait.

    python3 size.py            rewrites size.json
    python3 size.py    exits non-zero with the diff when size.json is stale (`SEMIO_FIXTURES_UPDATE=1` rewrites it)
"""
import json
import os
import sys
import importlib.util
import pathlib

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE = os.path.dirname(os.path.abspath(__file__))
SEALED = os.path.join(HERE, "..", "..", "..", "..", "🔣️.json")
TARGET = os.path.join(HERE, "size.json")
RULES = json.load(open(SEALED, encoding="utf-8"))["promotion"]["verify"]["publication"]
FLAT = json.load(open(SEALED, encoding="utf-8"))["promotion"]["verify"]["publicationMegabytes"]
CEILING = 8192
FORGET = json.load(open(SEALED, encoding="utf-8"))["promotion"]["ownLimit"]["forgetMilliseconds"]


def ceil_div(a, b):
    return -(-a // b)


def margined(peak):
    return peak + min(ceil_div(peak * RULES["marginBasisPoints"], 10000), RULES["marginMaximumMegabytes"])


def current_stops(samples, now, succeeded):
    return [peak for at, peak in samples if peak is not None and now - at < FORGET and (succeeded is None or at > succeeded)]


def size(total, completed, stopped, segmented):
    completed = completed[: RULES["windowSamples"]]
    stopped = stopped[: RULES["windowSamples"]]
    segmented = segmented[: RULES["windowSamples"]]
    floor = RULES["segmentFloorMegabytes"]
    section = max(floor, margined(max(segmented))) if segmented else None
    learned = max(floor, margined(max(completed))) if completed else None
    bound = max(stopped) if stopped else None
    base = learned if learned is not None else (section if section is not None else min(FLAT, RULES["segmentMegabytes"]))
    wanted = max(base, bound or 0, section or 0)
    cap = min(total * RULES["capBasisPoints"] // 10000, CEILING, RULES["boundMegabytes"])
    megabytes = max(1, min(wanted, cap))
    if wanted > cap:
        basis = "capped"
    elif bound is not None and bound > max(base, section or 0):
        basis = "stopped"
    elif learned is None and section is None:
        basis = "flat"
    else:
        basis = "learned"
    return {"megabytes": megabytes, "segmentMegabytes": min(section if section is not None else RULES["segmentMegabytes"], megabytes), "capMegabytes": cap, "basis": basis, "sections": learned is None}


def rung(waited):
    if waited < RULES["degradeAfterMilliseconds"]:
        return "full"
    if waited < RULES["deferAfterMilliseconds"]:
        return "segmented"
    return "deferred"


COMPLETED = (
    [],
    [3900],
    [3979, 4031],
    [3754, 3942, 3962, 4031],
    [4031, 5244, 3900],
    [8000],
    [3900] * 4 + [3900] * 16 + [9000],
    [1200, 900],
    [900, 940],
    [1500, 1700],
)
STOPPED = ([], [5244], [6555], [3000], [5244, 6555, 4100], [1800], [1700, 1900, 1100])
SEGMENTED = ([], [1100], [1100, 1300, 900], [300], [2600], [1900, 100], [1100] * 3 + [900] * 20 + [4000])
NOW = 1000000000
STOPS = ([], [[NOW - 1, 3569]], [[NOW - 172800000, 4049], [NOW - 172800001, 3569]], [[NOW - FORGET, 2000], [NOW - FORGET + 1, 1900]], [[NOW - 10, 1800], [NOW - 30, 2500]], [[NOW - 5, None]])
SUCCESSES = (None, NOW - 20, NOW)
WAITS = (0, 1000, 44999, 45000, 120000, 299999, 300000, 3600000)
SINCES = (None, 0, 1000, 59999, 60000, 119999, 120000, 600000)
DEFER_WAITS = (0, 299999, 300000, 300001, 420000, 1799999, 1800000, 3600000)
WAIT_FACTS = (
    {"queued": 5, "active": 3, "spareMegabytes": 100},
    {"queued": 4, "active": 3, "spareMegabytes": 100},
    {"queued": 6, "active": 3, "spareMegabytes": 100},
    {"queued": 5, "active": 2, "spareMegabytes": 100},
    {"queued": 5, "active": 4, "spareMegabytes": 100},
    {"queued": 5, "active": 3, "spareMegabytes": 355},
    {"queued": 5, "active": 3, "spareMegabytes": 356},
    {"queued": 5, "active": 3, "spareMegabytes": 50},
    {"queued": 5, "active": 3, "spareMegabytes": 100},
)


def progressed(previous, current):
    return current["queued"] < previous["queued"] or current["active"] < previous["active"] or current["spareMegabytes"] - previous["spareMegabytes"] >= RULES["progressSpareMegabytes"]


def deferral(waited, since):
    if waited < RULES["deferAfterMilliseconds"]:
        return "wait"
    if waited >= RULES["deferMaximumMilliseconds"]:
        return "defer"
    return "wait" if since is not None and since < RULES["progressWindowMilliseconds"] else "defer"


def build():
    sizes = []
    for total in (4096, 8192, 16384, 24576, 32768, 65536):
        for completed in COMPLETED:
            for stopped in STOPPED:
                for segmented in SEGMENTED:
                    sizes.append({"totalMegabytes": total, "completed": completed, "stopped": stopped, "segmented": segmented, "expect": size(total, completed, stopped, segmented)})
    current = [{"nowMilliseconds": NOW, "samples": [{"atMs": at, **({} if peak is None else {"peakMegabytes": peak})} for at, peak in samples], "succeededAtMilliseconds": succeeded, "expect": current_stops(samples, NOW, succeeded)} for samples in STOPS for succeeded in SUCCESSES]
    return {"rules": RULES, "flatMegabytes": FLAT, "ceilingMegabytes": CEILING, "forgetMilliseconds": FORGET, "current": current, "sizes": sizes, "rungs": [{"waitedMilliseconds": waited, "expect": rung(waited)} for waited in WAITS], "deferrals": [{"waitedMilliseconds": waited, "sinceProgressMilliseconds": since, "expect": deferral(waited, since)} for waited in DEFER_WAITS for since in SINCES], "progress": [{"previous": previous, "current": current, "expect": progressed(previous, current)} for previous in WAIT_FACTS[:1] for current in WAIT_FACTS]}


if __name__ == "__main__":
    text = json.dumps(build(), ensure_ascii=False, indent=1) + "\n"
    try:
        fixtures.expect_fixture(TARGET, text)
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
