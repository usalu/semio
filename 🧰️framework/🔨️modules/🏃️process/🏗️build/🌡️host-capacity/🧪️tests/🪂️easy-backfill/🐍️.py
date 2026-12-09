"""🪂️ Independent Python oracle (standard library only) of conservative (EASY) backfilling in host admission. Contract modelled, not the implementation: a head of the line that cannot fit waits for its shadow, the first estimated end of running grants (stretched by `wait.backfillMarginBasisPoints`, past due ends never count) after which the room covers it. A later request runs ahead of it when it fits the room now and cannot delay that start: it is expected to end (stretched) no later than the shadow while the head has not aged (`wait.agingMilliseconds`), or its least need fits beside the head at the shadow (it then reserves at most that extra room). A head of priority `top` and a head without a shadow keep the strict reservation, except that a request that fits beside the head right now always runs. A head that is admitted in the tick is no head any more: the requests behind it are judged against the room it left, in the same tick. What runs ahead and ends by its estimate frees its memory at that end for the next shadow. Printed as JSON: `queue` (per case what ran ahead and whether the head ran), `shadows` and `verdicts` (per vector of the fixtures)."""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
POLICY = json.load(open(os.environ.get("POLICY") or os.path.join(HERE, "..", "..", "..", "..", "..", "..", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf-8"))["hostCapacity"]
MEM, WAIT = POLICY["memory"], POLICY["wait"]
MARGIN = WAIT["backfillMarginBasisPoints"]


def stretched(expected_ms):
    return -((-expected_ms * (10000 + MARGIN)) // 10000)


def shadow(room, need, releases):
    if room >= need:
        return None
    ends = sorted([row for row in releases if row[0] > 0 and row[1] > 0], key=lambda row: row[0])
    for at, (end, megabytes) in enumerate(ends):
        room += megabytes
        if room >= need and (at + 1 == len(ends) or ends[at + 1][0] > end):
            return {"atSeconds": end / 1000, "extraMegabytes": room - need}
    return None


def verdict(at_ms, extra, need, expected_ms, head_waited_ms):
    if expected_ms is not None and head_waited_ms < WAIT["agingMilliseconds"] and stretched(expected_ms) <= at_ms:
        return {"by": "time", "cap": None}
    return {"by": "room", "cap": extra} if need <= extra else None


def run(case):
    total, available = FIX["totalMegabytes"], case.get("availableMegabytes", FIX["availableMegabytes"])
    grants = case.get("grants", FIX["grants"])
    held = sum(row["megabytes"] for row in grants)
    floor = min(total, max(MEM["floorMinimumMegabytes"], min(MEM["floorMaximumMegabytes"], total * MEM["floorBasisPoints"] // 10000)))
    reserve = min(total, max(MEM["interactiveReserveMinimumMegabytes"], min(MEM["interactiveReserveMaximumMegabytes"], total * MEM["interactiveReserveBasisPoints"] // 10000)))
    unmanaged = max(max(0, total - available - held), reserve)
    share = (total - floor) - unmanaged
    free_available, free_budget = available - floor, share * MEM["budgetBasisPoints"] // 10000 - held
    waited = case["headWaitedSeconds"] * 1000
    priority = case.get("headPriority", FIX["headPriority"])
    head = case.get("headMegabytes", FIX["headMegabytes"])
    releases = [(stretched(row["expectedSeconds"] * 1000) - FIX["ageSeconds"] * 1000, row["megabytes"]) for row in grants if "expectedSeconds" in row]
    if head <= min(free_available, free_budget):
        ahead = []
        free_available -= head
        free_budget -= head
        for index, item in enumerate(case["stream"]):
            for jobs in range(item.get("preferredJobs", 1), 0, -1):
                need = item.get("fixedMegabytes", item.get("megabytes", 0)) + jobs * item.get("perJobMegabytes", 0)
                if need <= min(free_available, free_budget):
                    ahead.append({"index": index, "jobs": jobs, "megabytes": need})
                    free_available -= need
                    free_budget -= need
                    break
        return {"ahead": ahead, "head": True}
    drained = min(min(available + held, total) - floor, share * MEM["budgetBasisPoints"] // 10000)
    ahead, pending, taken = [], [], 0
    for index, item in enumerate(case["stream"]):
        room = min(free_available, free_budget)
        least = item.get("fixedMegabytes", item.get("megabytes", 0)) + item.get("perJobMegabytes", 0)
        expected = item["expectedSeconds"] * 1000 if "expectedSeconds" in item else None
        cap = math.inf
        if priority == "top":
            allowed = least + head <= min(free_available, free_budget)
        else:
            found = shadow(room, head, releases + pending)
            answer = None if found is None else verdict(found["atSeconds"] * 1000, found["extraMegabytes"], least, expected, waited)
            fits_beside = least + head <= min(free_available, free_budget)
            allowed = answer is not None or fits_beside
            if answer is not None and answer["cap"] is not None:
                cap = answer["cap"]
        if not allowed:
            continue
        for jobs in range(item.get("preferredJobs", 1), 0, -1):
            need = item.get("fixedMegabytes", item.get("megabytes", 0)) + jobs * item.get("perJobMegabytes", 0)
            if need <= free_available and need <= free_budget and need <= cap:
                ahead.append({"index": index, "jobs": jobs, "megabytes": need})
                free_available -= need
                free_budget -= need
                taken += need
                if expected is not None:
                    pending.append((stretched(expected), need))
                break
    return {"ahead": ahead, "head": False}


def main():
    shadows = []
    for row in FIX["shadows"]:
        found = shadow(row["roomMegabytes"], row["headMegabytes"], [(item["endsInSeconds"] * 1000, item["megabytes"]) for item in row["releases"]])
        shadows.append(found)
    verdicts = [verdict(row["shadowSeconds"] * 1000, row["extraMegabytes"], row["needMegabytes"], row["expectedSeconds"] * 1000 if "expectedSeconds" in row else None, row["headWaitedSeconds"] * 1000) for row in FIX["verdicts"]]
    print(json.dumps({"queue": [run(case) for case in FIX["cases"]], "shadows": shadows, "verdicts": verdicts}))


if __name__ == "__main__":
    main()
