"""🧪 Independent model of the headroom gate decision.

Reads a JSON list of cases on stdin (`rule` and `facts`) and answers each with the verdict of the model: nothing to do when the
free bytes hold the requirement, otherwise the image (its filesystem plus one MiB of overhead) grows by at least the missing
bytes, rounded up to the alignment, and by half again when that is larger, but never beyond what the host keeps free after its
reserve (the larger of the absolute floor and the percentage of free plus the image's own allocation) nor beyond the image
maximum; when even the minimum does not fit, the verdict names the cause, the host disk or the image maximum. It shares no code
with the TypeScript implementation.
"""
import json
import math
import sys

OVERHEAD = 1 << 20
PLATFORM_CAP = 1 << 35


def decide(c):
    r, f = c["rule"], c["facts"]
    need = f["requiredBytes"] - f["availableBytes"]
    maximum = min(r["maximumBytes"], PLATFORM_CAP) if c.get("capped", True) else r["maximumBytes"]
    if need <= 0:
        return {"kind": "admit"}
    if f["hostFreeBytes"] is None:
        return {"kind": "refuse", "reason": "host-unknown", "needBytes": need, "imageMaximumBytes": maximum}
    total = f["hostFreeBytes"] + f["allocatedBytes"]
    keep = max(r["growHostFreeFloorBytes"], total * r["growHostFreeFloorPercent"] // 100)
    host_bound = max(0, total - keep)
    align = r["alignBytes"]
    ceiling = min(maximum, host_bound) // align * align
    capacity = f["imageBytes"] + OVERHEAD
    minimum = -(-(capacity + need) // align) * align
    if minimum > ceiling:
        return {"kind": "refuse", "reason": "image-maximum" if host_bound >= minimum else "host-free", "needBytes": need, "imageMaximumBytes": maximum}
    step = -(-(capacity * 3 // 2 + (capacity * 3 % 2)) // align) * align
    target = min(max(minimum, step), ceiling) - OVERHEAD
    return {"kind": "grow", "needBytes": need, "targetBytes": target, "addedBytes": target - f["imageBytes"], "imageMaximumBytes": maximum}


if __name__ == "__main__":
    print(json.dumps([decide(c) for c in json.load(sys.stdin)]))
