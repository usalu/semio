"""🐍️ Independent Python oracle (standard library only) of the admission headroom of the host capacity gate. Contract modelled, not the implementation: the room admission gives out is ONE figure derived from the kernel's available memory, `min(available - floor - unrealized, floor(share * budgetBasisPoints / 10000) - committed)` with `share = (total - floor) - unmanaged` and `unmanaged = max(total - available - managed, interactiveReserve)`, `managed` the memory the grants observably hold; the warden's foreign footprint (compressed, swapped and file-backed pages included) is a guard signal and appears nowhere in it. Grants are settled, so committed = managed and nothing is unrealized. `python3 🐍️.py` prints one row per case: unmanaged, headroom, the binding limit and whether each single request is admitted."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
POLICY = json.load(open(os.environ.get("POLICY") or os.path.join(HERE, "..", "..", "..", "..", "..", "..", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf-8"))["hostCapacity"]["memory"]


def floor_of(total):
    return min(total, max(POLICY["floorMinimumMegabytes"], min(POLICY["floorMaximumMegabytes"], total * POLICY["floorBasisPoints"] // 10000)))


def reserve_of(total):
    return min(total, max(POLICY["interactiveReserveMinimumMegabytes"], min(POLICY["interactiveReserveMaximumMegabytes"], total * POLICY["interactiveReserveBasisPoints"] // 10000)))


def run(case):
    total, available = case["totalMegabytes"], case["availableMegabytes"]
    held = sum(row[1] for row in case["grants"])
    floor = floor_of(total)
    unmanaged = max(max(0, total - available - held), reserve_of(total))
    observed = available - floor
    budget = (total - floor - unmanaged) * POLICY["budgetBasisPoints"] // 10000 - held
    headroom = min(observed, budget)
    return {"unmanaged": unmanaged, "headroom": headroom, "binding": "budget" if budget < observed else "available", "admits": [need <= headroom for need in case["requests"]]}


if __name__ == "__main__":
    print(json.dumps([run(case) for case in FIX["cases"]]))
