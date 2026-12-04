"""🏞️ Independent Python oracle (standard library only) of the broker's spare memory: the reclaimable available memory (kernel-available plus a share of the pages the compressor occupies while the pressure is normal) and the memory a ramping grant is still charged for (what its class is expected to hold one look-ahead from now, less what it holds). Plain integer arithmetic, no code shared with the TypeScript or the Rust implementation.
@see ./🟦️.ts"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "📋️cases.json"), encoding="utf-8"))
POLICY = json.load(open(os.path.join(HERE, *[".."] * 6, "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf-8"))["hostCapacity"]
MEMORY, PRESSURE = POLICY["memory"], POLICY["pressure"]


def pressure(sample):
    total = FIX["totalMegabytes"]
    share = sample["kernelAvailableMegabytes"] * 10000 // total
    squeeze = (sample["compressedMegabytes"] or 0) * 10000 // total
    level = {"normal": 0, "warn": 1, "critical": 2}[sample.get("pressure", "normal")]
    if share < PRESSURE["availableCriticalBasisPoints"]:
        level = max(level, 2)
    elif share < PRESSURE["availableWarnBasisPoints"]:
        level = max(level, 1)
    if share < PRESSURE["availableWarnBasisPoints"]:
        if squeeze >= PRESSURE["compressedCriticalBasisPoints"]:
            level = max(level, 2)
        elif squeeze >= PRESSURE["compressedWarnBasisPoints"]:
            level = max(level, 1)
    return level


def available(sample):
    reclaim = 0
    if sample["compressedMegabytes"] is not None and pressure(sample) == 0:
        reclaim = sample["compressedMegabytes"] * MEMORY["compressedReclaimBasisPoints"] // 10000
    return min(FIX["totalMegabytes"], sample["kernelAvailableMegabytes"] + reclaim)


def unrealized(grant):
    held = grant["observedMegabytes"] or 0
    raw = max(0, grant["reservedMegabytes"] - held)
    if grant["ageMilliseconds"] >= grant["rampMilliseconds"]:
        return 0
    horizon = min(grant["ageMilliseconds"] + MEMORY["rampLookaheadMilliseconds"], grant["rampMilliseconds"])
    ahead = -(-grant["reservedMegabytes"] * horizon // grant["rampMilliseconds"]) - held
    return min(raw, max(0, ahead))


def run():
    floor = FIX["floorMegabytes"]
    out = {"samples": [available(row) for row in FIX["samples"]], "ramps": []}
    for row in FIX["ramps"]:
        sample = available(row)
        full = sum(max(0, grant["reservedMegabytes"] - (grant["observedMegabytes"] or 0)) if grant["ageMilliseconds"] < grant["rampMilliseconds"] else 0 for grant in row["grants"])
        ahead = sum(unrealized(grant) for grant in row["grants"])
        out["ramps"].append({"available": sample, "unrealized": ahead, "spare": sample - floor - ahead, "spareFull": row["kernelAvailableMegabytes"] - floor - full})
    return out


if __name__ == "__main__":
    print(json.dumps(run()))
