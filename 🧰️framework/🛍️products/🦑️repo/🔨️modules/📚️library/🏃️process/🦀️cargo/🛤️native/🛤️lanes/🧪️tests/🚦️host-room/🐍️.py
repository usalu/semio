"""🚦️ Independent oracle of the host room of the lane pool: the room is the free disk above the shared disk-recovery floor, a running lane still owes its expected final size less what it already holds (never below 0), a dead holder owes nothing. `python3 🐍️.py` writes the expectations into the fixture, `python3 🐍️.py check` verifies the fixture byte for byte.
@see ../../../🦀️.rs"""
import json, os, sys
import importlib.util, pathlib

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = os.path.join(HERE, "..", "🧫️fixtures", "💽️host-room.json")
GIB = 1 << 30


def owed(expected, recorded, written):
    return max(0, expected - max(recorded or 0, written or 0))


def verdict(wanted, kept, reclaim, cap, free, reserve):
    if wanted == 0:
        return "place"
    demand = wanted + reserve
    if wanted > cap or (free is not None and demand > free + kept + reclaim):
        return "refuse"
    if kept + wanted > cap or (free is not None and demand > free + reclaim):
        return "wait"
    return "place"


def room(case):
    need = case["need"]
    lanes = [lane for lane in case["lanes"] if lane.get("claimed") or lane["id"] in need["requested"]]
    idle = [lane for lane in case["lanes"] if lane not in lanes]
    kept = sum(lane.get("bytes") or 0 for lane in lanes)
    reclaim = sum(lane.get("bytes") or 0 for lane in idle)
    running = [lane for lane in lanes if lane.get("flavour") == need["flavour"]]
    growth = sum(owed(need["wantedBytes"], lane.get("bytes"), lane.get("writtenBytes")) for lane in running)
    host = need.get("hostFreeBytes")
    floor = need.get("floorBytes", 0)
    volume = need["volume"][1] if need.get("volume") else None
    constraints = [(host, floor), (volume, floor if host is None else 0)]
    known = [(free, reserve) for free, reserve in constraints if free is not None]
    free, reserve = min(known, key=lambda pair: pair[0]-pair[1]) if known else (None, floor)
    result = verdict(need["wantedBytes"], kept, reclaim, need["capacityBytes"], free, growth + reserve)
    facts = {"wantedBytes": need["wantedBytes"], "keptBytes": kept, "capacityBytes": need["capacityBytes"], "freeBytes": free, "reclaimableBytes": reclaim, "growthBytes": growth}
    return {"victims": [], "shortage": facts if result == "refuse" else None, "waiting": facts if result == "wait" else None, "cannotHold": None}


def host_disk(publication, now, stale):
    try:
        at = publication["atMs"]
        if abs(now - at) > stale:
            return None
        return {"freeBytes": publication["volume"]["freeBytes"], "floorBytes": publication["thresholds"]["hardBytes"]}
    except (KeyError, TypeError):
        return None


def lane(identifier, written=None, recorded=None, claimed=True):
    row = {"id": identifier, "claimed": claimed, "lastUsedMs": 1000, "crateKey": "k" + identifier, "flavour": "f"}
    if recorded is not None:
        row["bytes"] = recorded
    if written is not None:
        row["writtenBytes"] = written
    return row


def need(wanted, free=None, floor=0, volume=None):
    row = {"capacityBytes": 80 * GIB, "requested": [], "flavour": "f", "wantedBytes": wanted, "placing": True, "floorBytes": floor}
    if free is not None:
        row["hostFreeBytes"] = free
    if volume is not None:
        row["volume"] = volume
    return row


BOUNDS = {"maximumLanes": 64, "maximumLiveLanes": 64, "quotaBytes": 1 << 50}
SIXTEEN = lambda written: [lane("r%02d" % index, written=written) for index in range(16)]
CASES = [
    {"name": "roomy host cannot admit one byte beyond the backing volume", "lanes": [], "need": need(3 * GIB, free=124 * GIB, floor=15 * GIB, volume=[72 * GIB, 3 * GIB - 1])},
    {"name": "separate backing volume can exactly fit the new lane without reserving the host floor twice", "lanes": [], "need": need(3 * GIB, free=124 * GIB, floor=15 * GIB, volume=[72 * GIB, 3 * GIB])},
    {"name": "roomy backing volume cannot release the independent host recovery floor", "lanes": [], "need": need(3 * GIB, free=18 * GIB - 1, floor=15 * GIB, volume=[72 * GIB, 40 * GIB])},
    {"name": "the 21:47 incident: sixteen running lanes owe their whole estimate, the image has 44.8 GiB free and the disk 124 GiB: the backing volume still limits admission", "lanes": SIXTEEN(None), "need": need(3 * GIB, free=124 * GIB, floor=15 * GIB, volume=[72 * GIB, int(44.8 * GIB)])},
    {"name": "the same lanes with only the backing volume observation are not placed", "lanes": SIXTEEN(None), "need": need(3 * GIB, floor=0, volume=[72 * GIB, int(44.8 * GIB)])},
    {"name": "replay of g1-server 21:47 with the measured numbers: 17 running lanes, 2.8 GB wanted, 44.8 GB free in the image, 114.8 GB free on the disk above its 16.1 GB floor: the backing volume cannot cover all outstanding growth", "lanes": [lane("r%02d" % index) for index in range(17)], "need": need(2800000000, free=114770323702, floor=16106127360, volume=[77308362752, 44768464896])},
    {"name": "the same 17 lanes with no host observation keep the local fallback floor", "lanes": [lane("r%02d" % index) for index in range(17)], "need": need(2800000000, floor=2147483648, volume=[77308362752, 44768464896])},
    {"name": "what running lanes already wrote is credited: 16 lanes at 1 GiB of 3 GiB owe 32 GiB, not 48 GiB", "lanes": SIXTEEN(1 * GIB), "need": need(3 * GIB, free=52 * GIB, floor=15 * GIB)},
    {"name": "the same room without the credit does not place the lane", "lanes": SIXTEEN(None), "need": need(3 * GIB, free=52 * GIB, floor=15 * GIB)},
    {"name": "a lane that wrote more than the estimate owes nothing and never a negative amount", "lanes": [lane("a", written=5 * GIB), lane("b", written=7 * GIB)], "need": need(3 * GIB, free=3 * GIB + 20 * GIB, floor=20 * GIB)},
    {"name": "the larger of the recorded size and the live measure is what a lane holds", "lanes": [lane("a", written=1 * GIB, recorded=2 * GIB), lane("b", written=2 * GIB, recorded=1 * GIB)], "need": need(3 * GIB, free=2 * GIB + 3 * GIB + 10 * GIB - 1, floor=10 * GIB)},
    {"name": "exactly the room for the lane, its owed growth and the floor is enough", "lanes": [lane("a", written=1 * GIB), lane("b", written=1 * GIB)], "need": need(3 * GIB, free=3 * GIB + 4 * GIB + 10 * GIB, floor=10 * GIB)},
    {"name": "one byte less and the lane is not placed", "lanes": [lane("a", written=1 * GIB), lane("b", written=1 * GIB)], "need": need(3 * GIB, free=3 * GIB + 4 * GIB + 10 * GIB - 1, floor=10 * GIB)},
    {"name": "a lane of another flavour owes nothing to this one", "lanes": [dict(lane("a"), flavour="g")], "need": need(3 * GIB, free=3 * GIB + 10 * GIB, floor=10 * GIB)},
    {"name": "an idle lane that is no holder owes nothing and is reclaimable", "lanes": [lane("a", claimed=False, recorded=2 * GIB)], "need": need(3 * GIB, free=1 * GIB, floor=0)},
]
PUBLICATIONS = [
    {"name": "a fresh publication gives the free bytes and the hard watermark", "now": 100000, "publication": {"atMs": 99000, "volume": {"freeBytes": 124 * GIB}, "thresholds": {"hardBytes": 15 * GIB}}},
    {"name": "a publication older than the stale bound is no room", "now": 100000, "publication": {"atMs": 60000, "volume": {"freeBytes": 124 * GIB}, "thresholds": {"hardBytes": 15 * GIB}}},
    {"name": "a publication without a threshold is no room", "now": 100000, "publication": {"atMs": 99999, "volume": {"freeBytes": 124 * GIB}}},
]
OWED = [
    {"name": "nothing written", "expected": 3 * GIB, "recorded": None, "written": None},
    {"name": "partly written", "expected": 3 * GIB, "recorded": 1 * GIB, "written": 2 * GIB},
    {"name": "more than expected", "expected": 3 * GIB, "recorded": 9 * GIB, "written": None},
]


def build():
    stale = json.load(open(os.path.join(HERE, "..", "..", "🧬️schema", "🔣️.json")))["definitions"]["UnitCache"]["const"]["pool"]["room"]["publicationStaleMilliseconds"]
    return {
        "version": 1,
        "description": "Host room vectors of the lane pool, expectations written by the independent Python oracle 🚦️host-room/🐍️.py.",
        "bounds": BOUNDS,
        "room": [dict(case, expect=room(dict(case, bounds=BOUNDS))) for case in CASES],
        "owed": [dict(row, expect=owed(row["expected"], row["recorded"], row["written"])) for row in OWED],
        "host": [dict(row, expect=host_disk(row["publication"], row["now"], stale)) for row in PUBLICATIONS],
    }


if __name__ == "__main__":
    text = json.dumps(build(), indent=1, ensure_ascii=False) + "\n"
    try:
        fixtures.expect_fixture(FIXTURE, text)
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))
