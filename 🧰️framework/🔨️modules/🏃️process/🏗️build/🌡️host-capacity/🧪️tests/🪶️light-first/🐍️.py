"""🐍️ Independent Python oracle (standard library only) of the order of a light cargo request in host admission. Contract modelled, not the implementation: a request flagged light is not held behind the head of the line and is admitted whenever its own small reservation fits the free memory and the budget; any other request is held behind an older request that has not started unless both fit together."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
MEM = json.load(open(os.environ.get("POLICY") or os.path.join(HERE, "..", "..", "..", "..", "..", "..", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf-8"))["hostCapacity"]["memory"]


def run(case):
    total, available, held = FIX["totalMegabytes"], case["availableMegabytes"], case["heldMegabytes"]
    floor = min(total, max(MEM["floorMinimumMegabytes"], min(MEM["floorMaximumMegabytes"], total * MEM["floorBasisPoints"] // 10000)))
    reserve = min(total, max(MEM["interactiveReserveMinimumMegabytes"], min(MEM["interactiveReserveMaximumMegabytes"], total * MEM["interactiveReserveBasisPoints"] // 10000)))
    measured = max(0, total - available - held)
    unmanaged = max(measured, reserve)
    observed = available - floor
    budget = (total - floor - unmanaged) * MEM["budgetBasisPoints"] // 10000 - held
    waiting = sorted(case["waiters"], key=lambda row: -row["waitedSeconds"])
    admitted = []
    for row in [row for row in waiting if row.get("light")]:
        if row["megabytes"] <= min(observed, budget):
            admitted.append(row["id"])
            observed -= row["megabytes"]
            budget -= row["megabytes"]
    unstarted = []
    for row in [row for row in waiting if not row.get("light")]:
        fits = row["megabytes"] <= min(observed, budget)
        behind = unstarted[0] if unstarted else None
        together = behind is not None and row["megabytes"] + behind["megabytes"] <= min(observed, budget)
        if fits and (behind is None or together):
            admitted.append(row["id"])
            observed -= row["megabytes"]
            budget -= row["megabytes"]
        else:
            unstarted.append(row)
    return sorted(admitted)


if __name__ == "__main__":
    print(json.dumps([run(case) for case in FIX["cases"]]))
