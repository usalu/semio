"""🎯️ Independent oracle of the expected size of a new lane: nearest-rank percentile of the recorded sizes of the lanes of its flavour and crate set (else its flavour), at least the floor; the vectors are `../🧫️fixtures/🧱️room.json` (`expected`). Also computes the refusal of the room from the same vectors (the lanes still to grow and the free floor count). Also pins the constants to the sizing a lane image is born with (`laneSizing` of the growth schema) in both copies of the pool policy.
Run: python3 -I 🐍️.py (exit status 0 when every vector, the numpy cross-check and the pins hold)."""
import json, math, os, sys

here = os.path.dirname(os.path.abspath(__file__))
library = os.path.normpath(os.path.join(here, *[".."] * 6))
native = os.path.join(here, "..", "..", "🧬️schema", "🔣️.json")
unit_cache = os.path.join(library, "⚡️caching", "🦀️cargo", "🗃️unit-cache", "🧬️schema", "🔣️.json")
growth = os.path.normpath(os.path.join(library, "..", "..", "..", "..", "🔨️modules", "🏃️process", "📦️artifacts", "🏗️native-build", "💾️storage", "🍎️image", "🪜️growth", "🧬️schema", "🔣️.json"))


def load(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def expected(lanes, flavour, crate_key, estimate):
    def sizes(same_set):
        return sorted(l["bytes"] for l in lanes if l.get("flavour") == flavour and l.get("bytes") and (not same_set or (crate_key and l["crateKey"] == crate_key)))
    sample = sizes(True) or sizes(False)
    if not sample:
        return 0
    basis = estimate["smallSampleRankBasisPoints"] if len(sample) < estimate["smallSampleCount"] else estimate["percentileBasisPoints"]
    rank = max(1, math.ceil(len(sample) * basis / 10000)) - 1
    return max(sample[rank], estimate["floorBytes"])


def numpy_expected(lanes, flavour, crate_key, estimate):
    import numpy
    def sizes(same_set):
        return [l["bytes"] for l in lanes if l.get("flavour") == flavour and l.get("bytes") and (not same_set or (crate_key and l["crateKey"] == crate_key))]
    sample = sizes(True) or sizes(False)
    if not sample:
        return 0
    basis = estimate["smallSampleRankBasisPoints"] if len(sample) < estimate["smallSampleCount"] else estimate["percentileBasisPoints"]
    return max(int(numpy.percentile(sample, basis / 100, method="inverted_cdf")), estimate["floorBytes"])


def shortage(case):
    need = case["need"]
    wanted = need["wantedBytes"]
    if wanted <= 0:
        return None
    asked = set(need["requested"])
    lanes = [lane for lane in case["lanes"] if not lane.get("retained")]
    kept = [lane for lane in lanes if lane.get("claimed") or lane["id"] in asked]
    kept_bytes = sum(lane.get("bytes") or 0 for lane in kept)
    reclaimable = sum(lane.get("bytes") or 0 for lane in lanes if lane not in kept)
    growth = sum(max(0, wanted - (lane.get("bytes") or 0)) for lane in kept if lane.get("flavour") == need.get("flavour"))
    free = need["volume"][1] if need.get("volume") else None
    if kept_bytes + wanted > need["capacityBytes"] or (free is not None and wanted + growth + need.get("floorBytes", 0) > free + reclaimable):
        return {"wantedBytes": wanted, "keptBytes": kept_bytes, "capacityBytes": need["capacityBytes"], "freeBytes": free, "reclaimableBytes": reclaimable, "growthBytes": growth}
    return None


def main():
    estimates = [load(native)["definitions"]["UnitCache"]["const"]["pool"]["estimate"], load(unit_cache)["definitions"]["Policy"]["const"]["pool"]["estimate"]]
    assert estimates[0] == estimates[1], "the two copies of the pool policy differ"
    sizing = load(growth)["definitions"]["Protocol"]["const"]["laneSizing"]
    assert estimates[0]["percentileBasisPoints"] == sizing["percentileBasisPoints"] and estimates[0]["floorBytes"] == sizing["floorBytes"], "the estimate is not the lane image sizing"
    rows = load(os.path.join(here, "..", "🧫️fixtures", "🧱️room.json"))["expected"]
    try:
        import numpy  # noqa: F401
        checked = True
    except ImportError:
        checked = False
    for row in rows:
        want = expected(row["lanes"], row.get("flavour"), row.get("crateKey"), estimates[0])
        assert want == row["expect"], (row["name"], want, row["expect"])
        if checked:
            assert numpy_expected(row["lanes"], row.get("flavour"), row.get("crateKey"), estimates[0]) == row["expect"], row["name"]
    rooms = load(os.path.join(here, "..", "🧫️fixtures", "🧱️room.json"))["room"]
    for case in rooms:
        assert shortage(case) == case["expect"]["shortage"], case["name"]
    print(f"estimate oracle: {len(rows)} estimates and {len(rooms)} rooms ok; numpy cross-check {'on' if checked else 'skipped (numpy missing)'}")


main()
