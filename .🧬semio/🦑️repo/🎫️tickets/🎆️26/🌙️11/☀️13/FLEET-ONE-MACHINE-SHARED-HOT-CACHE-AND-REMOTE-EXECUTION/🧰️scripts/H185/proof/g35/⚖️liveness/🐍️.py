"""⚖️ Independent Python oracle (standard library only) of the liveness law of host admission: the wait-for relation of the queue has no cycle. A waiter only ever waits on a running holder (it ends or is bounded by the warden and the stall watchdog), never on another waiter without a holder behind it, and a queue on an idle host admits whatever fits the drained host. The oracle generates 240 deterministic worlds (own linear generator, no `random`), derives the drained room of the host itself (floor, interactive reserve, budget share, memory the live grants hold) and states per world: which waiters fit an empty host, whether any admission is mandatory, which waiters may wait at all and which verdicts a waiter that waited past the starvation bound may hold."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
BASE = json.load(open(os.environ.get("BASE_FIXTURE") or os.path.join(HERE, "..", "🧫️fixtures", "🔣️.json"), encoding="utf-8"))["policy"]


def lcg(seed):
    state = [seed * 2654435761 % 2**32 or 1]

    def next_int(bound):
        state[0] = (state[0] * 1664525 + 1013904223) % 2**32
        return (state[0] >> 8) % bound

    return next_int


def clamp(value, low, high):
    return max(low, min(high, value))


def drained(total, foreign, running):
    m = BASE["memory"]
    mem = FIX["memory"]
    floor = min(total, max(m["floorMinimumMegabytes"], min(m["floorMaximumMegabytes"], total * m["floorBasisPoints"] // 10000)))
    reserve = min(total, max(mem["interactiveReserveMinimumMegabytes"], min(mem["interactiveReserveMaximumMegabytes"], total * mem["interactiveReserveBasisPoints"] // 10000)))
    resident = sum(row["observed"] for row in running)
    available = max(0, total - foreign - resident)
    cap = total - floor
    share = max(0, cap - reserve)
    room = min(available + resident, total) - floor
    budget = share * m["budgetBasisPoints"] // 10000
    return min(room, budget)


def world(index):
    nxt = lcg(index + 1)
    total = FIX["totalMegabytes"][nxt(len(FIX["totalMegabytes"]))]
    foreign = nxt(7) * total // 14
    running = []
    for at in range(nxt(4)):
        reserved = FIX["needs"][nxt(5)]
        running.append({"reserved": reserved, "observed": reserved * (30 + nxt(90)) // 100, "age": 600000 + nxt(5) * 60000, "at": at})
    waiters = []
    for at in range(1 + nxt(4)):
        waiters.append({"need": FIX["needs"][nxt(len(FIX["needs"]))], "priority": ["batch", "interactive"][nxt(2)], "age": FIX["ages"][nxt(len(FIX["ages"]))], "at": at})
    return {"id": index, "total": total, "foreign": foreign, "running": running, "waiters": waiters}


def judge(case):
    room = drained(case["total"], case["foreign"], case["running"])
    fits = [w["at"] for w in case["waiters"] if w["need"] <= room]
    idle = len(case["running"]) == 0
    starved = FIX["wait"]["starvedMilliseconds"]
    return {
        "drained": room,
        "fits": fits,
        "mustAdmit": idle and len(fits) > 0,
        "mayWaitWithoutHolder": [w["at"] for w in case["waiters"] if w["need"] > room],
        "starvedRefusal": [w["at"] for w in case["waiters"] if idle and w["need"] > room and w["age"] >= starved],
    }


if __name__ == "__main__":
    cases = [world(index) for index in range(FIX["cases"])]
    print(json.dumps({"cases": cases, "expected": [judge(case) for case in cases]}, ensure_ascii=False))
