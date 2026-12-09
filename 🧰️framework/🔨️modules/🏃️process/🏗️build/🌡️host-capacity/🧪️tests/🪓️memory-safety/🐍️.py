"""🪓️ Independent Python oracle (standard library only) of the memory safety of host admission (2026-12-06): from the counters of a host it derives the pressure the sampler reports (the compressed and swapped memory count as consumed) and the machine ceiling of the sum of all reservations (physical memory minus the floor minus the interactive reserve, within the budget). `python3 🐍️.py` prints both for every case of `🧫️fixtures/🔣️.json`.
@see ./🧫️fixtures/🔣️.json
@see ./🟦️.test.ts"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
SAMPLING = json.load(open(os.path.join(HERE, "..", "..", "🧬️schema", "🔣️.json"), encoding="utf-8"))["definitions"]["SamplingPolicy"]["const"]["pressure"]
MIB = 1048576


def pressure(counters, physical_megabytes):
    physical = physical_megabytes * MIB
    share = counters["availableBytes"] * 10000 / physical
    squeeze = counters["compressedBytes"] * 10000 / physical
    swapped = counters["swapUsedBytes"] * 10000 / physical
    ranks = [0]
    ranks.append(2 if share < SAMPLING["availableCriticalBasisPoints"] else 1 if share < SAMPLING["availableWarnBasisPoints"] else 0)
    if share < SAMPLING["availableWarnBasisPoints"]:
        ranks.append(2 if squeeze >= SAMPLING["compressedCriticalBasisPoints"] else 1 if squeeze >= SAMPLING["compressedWarnBasisPoints"] else 0)
        ranks.append(2 if swapped >= SAMPLING["swapCriticalBasisPoints"] else 1 if swapped >= SAMPLING["swapWarnBasisPoints"] else 0)
        both = squeeze + swapped
        ranks.append(2 if both >= SAMPLING["backingCriticalBasisPoints"] else 1 if both >= SAMPLING["backingWarnBasisPoints"] else 0)
    return ["normal", "warn", "critical"][max(ranks)]


def ceiling(total, memory):
    floor = min(total, max(memory["floorMinimumMegabytes"], min(memory["floorMaximumMegabytes"], total * memory["floorBasisPoints"] // 10000)))
    reserve = min(total, max(memory["interactiveReserveMinimumMegabytes"], min(memory["interactiveReserveMaximumMegabytes"], total * memory["interactiveReserveBasisPoints"] // 10000)))
    return max(0, total - floor - reserve) * memory["budgetBasisPoints"] // 10000


def main():
    memory = json.load(open(os.path.join(HERE, "..", "..", "..", "..", "..", "..", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json"), encoding="utf-8"))["hostCapacity"]["memory"]
    print(json.dumps({"pressure": [pressure(case["counters"], case["physicalMegabytes"]) for case in FIXTURE["pressureCases"]], "ceiling": [ceiling(total, memory) for total in FIXTURE["totals"]]}))


if __name__ == "__main__":
    main()
