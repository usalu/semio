#!/usr/bin/env python3
"""🐍️ Independent model of the bound of a whole graph read (standard library only), written from the description of the schema: the pool width the free memory carries, the swap lines, waiting foreground work, the parent bound (minimum width, never a restart), the refusal of a short host, the refusal of a parent past its hard budget, and the children shed. Reads {"policy","rows"} and prints one verdict per row."""
import json, sys

doc = json.load(open(sys.argv[1], encoding="utf-8"))
p = doc["policy"]
BIG = 10 ** 9
out = []
for r in doc["rows"]:
    s = r["sample"]
    kids = s["children"]
    held = sum(k["megabytes"] for k in kids)
    avail = min(s["availableMegabytes"], BIG)
    peak = max(p["workerMinimumMegabytes"], r["workerPeakMegabytes"] if r["workerPeakMegabytes"] is not None else p["workerAssumedMegabytes"])
    headroom = max(0, (avail + held - p["floorMegabytes"]) // peak)
    cap = max(p["minimumWidth"], min(p["maximumWidth"], r["cores"]))
    total, used, rate = s.get("totalMegabytes"), s.get("swapUsedMegabytes"), s.get("swapOutMegabytesPerSecond")
    depth = 0
    if total is not None and used is not None and total > 0:
        if used * 10000 >= total * p["swapDangerBasisPoints"]:
            depth = 2
        elif used * 10000 >= total * p["swapGuardBasisPoints"]:
            depth = 1
    if depth == 0 and rate is not None and rate >= p["swapActiveMegabytesPerSecond"]:
        depth = 1
    if total is not None and total > 0:
        share = min(p["parentBoundMaximumMegabytes"], max(p["parentBoundMinimumMegabytes"], total * p["parentBoundBasisPoints"] // 10000))
    else:
        share = p["parentBoundMaximumMegabytes"]
    parent = s["parentMegabytes"]
    bound = max(p["parentBoundMinimumMegabytes"], min(share, parent + avail - p["floorMegabytes"]))
    previous = r["currentWidth"] if r["currentWidth"] is not None else max(len(kids), p["minimumWidth"])
    width = min(max(p["minimumWidth"], min(headroom, cap)), previous + p["growStep"])
    hold = False
    code = "headroom" if headroom < len(kids) else "calm"
    if depth == 1:
        width = min(width, max(p["minimumWidth"], len(kids) - p["shrinkStep"]))
        code = "swap-guard"
    if depth == 2:
        width, hold, code = p["minimumWidth"], True, "swap-danger"
    elif s.get("foregroundWaiting", 0) > 0:
        width, code = min(width, p["foregroundWidth"]), "foreground"
    over = parent >= bound
    if over and depth < 2:
        width, code = p["minimumWidth"], "heap-bound"
    shed = []
    if depth >= 1 or avail < p["floorMegabytes"]:
        ordered = sorted(kids, key=lambda k: (-k["megabytes"], k["pid"]))
        shed = [k["pid"] for k in ordered[: max(0, len(kids) - width)]]
    if depth == 2 and avail < p["hostShortAvailableMegabytes"] and len(kids) <= p["minimumWidth"]:
        action, code, shed = "refuse", "host-short", []
    elif parent >= p["parentHardMegabytes"]:
        action, code = "refuse", "heap-bound"
    else:
        action = "none" if code == "calm" else "narrow"
    out.append({"action": action, "code": code, "width": width, "hold": hold, "shed": shed, "boundMegabytes": bound, "headroomWorkers": headroom, "swapDepth": depth})
print(json.dumps(out))
