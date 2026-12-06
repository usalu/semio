"""🐍️ Independent Python oracle (standard library only) of the order of a user-facing interactive service in host admission. Contract modelled, not the implementation: a request of the operation `interactive-service` is served before every batch request, however long they waited, never waits behind a head of the line or a barrier, and may use the memory that the interactive reserve keeps back (`reserve - measured unmanaged`); a batch request needs `need <= min(available - floor, share - held)` with `share = (total - floor) - max(measured unmanaged, reserve)`, the service `need <= min(available - floor, share - held + reserve slack)`. Requests are admitted in service order while they fit what is left. `python3 🐍️.py` prints, per case, the admitted ids in admission order."""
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
    slack = unmanaged - measured
    order = sorted(FIX["waiters"], key=lambda row: (0 if row["operation"] == "interactive-service" else 1, -row["waitedSeconds"]))
    admitted = []
    for row in order:
        extra = slack if row["operation"] == "interactive-service" else 0
        if row["megabytes"] <= min(observed, budget + extra):
            admitted.append(row["id"])
            observed -= row["megabytes"]
            budget -= row["megabytes"]
    return admitted


if __name__ == "__main__":
    print(json.dumps([run(case) for case in FIX["cases"]]))
