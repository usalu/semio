"""📐️ Independent Python oracle (standard library only) of the size of a tooling publication and of the rung it degrades to while it waits. It reads the rules from `promotion.verify.publication` of the sealed policy and writes the vectors `size.json`: the learned peak plus a bounded margin, a stopped run taught as a lower bound without margin, the cap of a fraction of the physical memory, the segmented size, and the rung after a wait.

    python3 size.py            rewrites size.json
    python3 size.py --check    exits non-zero when size.json is stale
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SEALED = os.path.join(HERE, "..", "..", "..", "..", "🔣️.json")
TARGET = os.path.join(HERE, "size.json")
RULES = json.load(open(SEALED, encoding="utf-8"))["promotion"]["verify"]["publication"]
FLAT = 5120
CEILING = 8192


def ceil_div(a, b):
    return -(-a // b)


def size(total, completed, stopped):
    completed = completed[: RULES["windowSamples"]]
    stopped = stopped[: RULES["windowSamples"]]
    learned = None
    if completed:
        peak = max(completed)
        learned = peak + min(ceil_div(peak * RULES["marginBasisPoints"], 10000), RULES["marginMaximumMegabytes"])
    bound = max(stopped) if stopped else None
    base = learned if learned is not None else FLAT
    wanted = max(base, bound if bound is not None else 0)
    cap = min(total * RULES["capBasisPoints"] // 10000, CEILING)
    megabytes = max(1, min(wanted, cap))
    if wanted > cap:
        basis = "capped"
    elif bound is not None and bound > base:
        basis = "stopped"
    elif learned is None:
        basis = "flat"
    else:
        basis = "learned"
    return {"megabytes": megabytes, "segmentMegabytes": min(RULES["segmentMegabytes"], megabytes), "capMegabytes": cap, "basis": basis}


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
)
STOPPED = ([], [5244], [6555], [3000], [5244, 6555, 4100])
WAITS = (0, 1000, 44999, 45000, 120000, 299999, 300000, 3600000)


def build():
    sizes = []
    for total in (4096, 8192, 16384, 24576, 32768, 65536):
        for completed in COMPLETED:
            for stopped in STOPPED:
                sizes.append({"totalMegabytes": total, "completed": completed, "stopped": stopped, "expect": size(total, completed, stopped)})
    return {"rules": RULES, "flatMegabytes": FLAT, "ceilingMegabytes": CEILING, "sizes": sizes, "rungs": [{"waitedMilliseconds": waited, "expect": rung(waited)} for waited in WAITS]}


if __name__ == "__main__":
    text = json.dumps(build(), ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv:
        if open(TARGET, encoding="utf-8").read() != text:
            sys.exit("stale vectors")
    else:
        open(TARGET, "w", encoding="utf-8").write(text)
