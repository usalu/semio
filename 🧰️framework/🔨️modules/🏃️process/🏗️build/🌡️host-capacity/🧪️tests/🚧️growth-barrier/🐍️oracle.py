"""🚧️ Independent Python oracle (standard library only) of the growth barrier of the capacity gate: from the cases of `📋️cases.json` and the policy file named by `POLICY` it prints, per case, the reach (total minus floor minus unmanaged resident footprint) and the verdict of the measured plan growth and of the small request behind it.
@see ./📋️cases.json
@see ../../📏️decision/🟦️.ts"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
with open(os.environ["POLICY"], encoding="utf8") as handle:
    POLICY = json.load(handle)["hostCapacity"]
with open(os.path.join(HERE, "📋️cases.json"), encoding="utf8") as handle:
    FIXTURE = json.load(handle)


def floor(total):
    memory = POLICY["memory"]
    return min(memory["floorMaximumMegabytes"], max(memory["floorMinimumMegabytes"], total * memory["floorBasisPoints"] // 10000))


def verdicts(case):
    total = FIXTURE["totalMegabytes"]
    memory = POLICY["memory"]
    reserve = min(memory["interactiveReserveMaximumMegabytes"], max(memory["interactiveReserveMinimumMegabytes"], total * memory["interactiveReserveBasisPoints"] // 10000))
    reach = (total - floor(total) - max(case["unmanagedMegabytes"], reserve)) * memory["budgetBasisPoints"] // 10000
    tracked = sum(row["observedMegabytes"] for row in case["grants"])
    free_now = case["availableMegabytes"] - floor(total)
    growth_fits_now = case["growthMegabytes"] - next(row["reservedMegabytes"] for row in case["grants"] if row["id"] == "plan____") <= free_now
    growth = case["growthMegabytes"]
    small = case["smallMegabytes"]
    result = {}
    if growth_fits_now:
        result["plan____"] = "admit"
        result["small___"] = "admit"
        return {"reach": reach, "verdicts": result}
    if growth > reach:
        result["plan____"] = "wait:growth-exceeds-host"
        result["small___"] = "admit" if small <= free_now else "wait:memory"
        return {"reach": reach, "verdicts": result}
    result["plan____"] = "wait:memory"
    held = case["smallPriority"] == "lent" or case["growthWaitedMilliseconds"] >= POLICY["wait"]["bypassMilliseconds"]
    result["small___"] = "wait:queue-order" if held else ("admit" if small <= free_now else "wait:memory")
    return {"reach": reach, "verdicts": result}


if __name__ == "__main__":
    json.dump([verdicts(case) for case in FIXTURE["cases"]], sys.stdout)
