"""🐍️ Independent Python oracle (standard library only) of backfill past a head of the line in host admission. Contract modelled, not the implementation: a head that does not fit waits; requests behind it may run ahead only as follows. While the head waited less than `bypassMilliseconds` they run when they fit. From `bypassMilliseconds` (no measured waits: the backfill bound is `bypassMilliseconds`) until it waited `starvedMilliseconds` the head reserves strictly and nothing runs ahead. From then on a head that is far from starting (the room now below 75 % of its need) yields: a request runs ahead when it fits the room now and fits beside the head once every grant that ran when the head arrived has ended: `drained - head - committed(grants admitted since the head arrived) - requests admitted in this round`, `drained = min(available + held, total) - floor` within the budget share. A head that is near (the room now at least 75 % of its need) keeps the next free room for as long as it waits. A refused request holds the line on its own wait too, so the cases let the requests behind the head arrive within a millisecond of it. The head itself is admitted as soon as it fits. `python3 🐍️.py` prints, per case, the ids of the requests admitted ahead of the head and whether the head runs."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
POLICY = json.load(open(os.environ.get("POLICY") or os.path.join(HERE, "..", "..", "..", "..", "..", "..", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf-8"))["hostCapacity"]


def run(case):
    mem, wait = POLICY["memory"], POLICY["wait"]
    total, available = FIX["totalMegabytes"], case.get("availableMegabytes", FIX["availableMegabytes"])
    grants = case.get("grants", FIX["grants"])
    head, stream = case.get("headMegabytes", FIX["headMegabytes"]), case.get("stream", FIX["stream"])
    held = sum(row[1] for row in grants)
    floor = min(total, max(mem["floorMinimumMegabytes"], min(mem["floorMaximumMegabytes"], total * mem["floorBasisPoints"] // 10000)))
    reserve = min(total, max(mem["interactiveReserveMinimumMegabytes"], min(mem["interactiveReserveMaximumMegabytes"], total * mem["interactiveReserveBasisPoints"] // 10000)))
    unmanaged = max(max(0, total - available - held), reserve)
    share = (total - floor) - unmanaged
    free_available, free_budget = available - floor, share * mem["budgetBasisPoints"] // 10000 - held
    drained = min(min(available + held, total) - floor, share * mem["budgetBasisPoints"] // 10000)
    waited = case["headWaitedSeconds"] * 1000
    if head <= min(free_available, free_budget):
        return {"ahead": [], "head": True}
    drains = head <= drained
    room = min(free_available, free_budget)
    far = "farHeadBasisPoints" in wait and room * 10000 < head * wait["farHeadBasisPoints"]
    ahead, extra = [], drained - head
    for index, need in enumerate(stream):
        if need > min(free_available, free_budget):
            continue
        if drains and waited >= wait["bypassMilliseconds"]:
            if waited < (wait.get("farHeadMilliseconds", wait["starvedMilliseconds"]) if far else wait["starvedMilliseconds"]) or need > extra:
                if not (far and waited >= wait["deadlineBatchMilliseconds"] and len(ahead) < wait["maximumBypasses"]):
                    continue
        ahead.append(index)
        free_available -= need
        free_budget -= need
        extra -= need
    return {"ahead": ahead, "head": False}


if __name__ == "__main__":
    print(json.dumps([run(case) for case in FIX["cases"]]))
