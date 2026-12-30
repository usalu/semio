#!/usr/bin/env python3
"""🧮 Independent oracle of the floor-dependent numbers in the capacity run-request fixtures (standard library only).
usage: python3 -I capacity-floor-fixture-oracle.py ROOT [--write]   proves it reproduces the fixtures at 2000 basis points, then derives them at the floor of the policy under ROOT."""
import copy, json, os, sys

root = sys.argv[1]
host = os.path.join(root, "🧰️framework", "🔨️modules", "🏃️process", "🏗️build", "🌡️host-capacity")
tests = os.path.join(host, "📏️decision", "🧭️run", "🧪️tests")
load = lambda *path: json.load(open(os.path.join(*path), encoding="utf8"))
policy = load(root, "🧰️framework", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🔣️policy.json")["hostCapacity"]
grant = load(host, "🦀️cargo-grant", "🧬️schema", "🔣️.json")["definitions"]["Policy"]["const"]
tools, prepared, rows = load(tests, "cargo-tools.json"), load(tests, "prepared.json"), load(tests, "🔣️.json")


def floor(total, basis):
    memory = policy["memory"]
    return min(total, max(memory["floorMinimumMegabytes"], min(memory["floorMaximumMegabytes"], total * basis // 10000)))


def units_fitting(megabytes):
    count = 0
    for peak in sorted((unit["megabytes"] for unit in grant["unitPeakClasses"]), reverse=True):
        if peak > megabytes:
            return max(1, count)
        megabytes, count = megabytes - peak, count + 1
    return max(1, count + megabytes // grant["typicalUnitMegabytes"])


def reshape(request, total, basis):
    memory = policy["memory"]
    share = total * memory.get("interactiveReserveBasisPoints", 0) // 10000
    reserve = min(total, max(min(share, memory.get("interactiveReserveMaximumMegabytes", total)), memory.get("interactiveReserveMinimumMegabytes", 0))) if "interactiveReserveBasisPoints" in memory else 0
    limit = max(0, total - floor(total, basis) - reserve) * memory["budgetBasisPoints"] // 10000
    hard, jobs = policy["estimates"]["minimumMegabytes"], request["minimumJobs"]
    fixed, per = request["fixedMegabytes"], request["perJobMegabytes"]
    need = fixed + jobs * per
    if hard > limit:
        return
    if need > limit:
        fixed, per = fixed * limit // need, per * limit // need
        fixed = max(fixed, hard - jobs * per)
    least = fixed + jobs * per
    request.update(fixedMegabytes=fixed, perJobMegabytes=per, preferredJobs=max(jobs, min(request["preferredJobs"], (limit - fixed) // per)))
    if "minimumMegabytes" in request:
        request["minimumMegabytes"] = min(request["minimumMegabytes"], least)
    if "floorMegabytes" in request:
        request["floorMegabytes"] = min(request["floorMegabytes"], request.get("minimumMegabytes", least))


def sized(row, basis):
    expected, total = copy.deepcopy(row["expected"]), row["totalMegabytes"]
    rules, base, learned = policy["estimates"], expected["base"], expected["learned"]
    ceiling = (total - floor(total, basis)) * rules["maximumShareBasisPoints"] // 10000
    words = row["expected"]["lineage"]
    unit = grant["subcommandUnitMegabytes"].get(words[1].split(":")[1], grant["typicalUnitMegabytes"])
    declared = base.get("envelopePerJobMegabytes", base["perJobMegabytes"])
    declared = expected["scaled"].get("envelopePerJobMegabytes", declared)
    nominal = next(r["megabytes"] for name, r in policy["kinds"].items() if name == "build")
    fixed_base = min(base["fixedMegabytes"], ceiling)
    per_base = min(base["perJobMegabytes"], max(rules["minimumMegabytes"], ceiling - fixed_base))
    scale = lambda amount: (amount * learned["ratioBasisPoints"] + 5000) // 10000
    variable = scale(per_base)
    fixed = max(scale(fixed_base), rules["minimumMegabytes"] - variable)
    need = fixed + variable
    if need > ceiling:
        fixed, variable = fixed * ceiling // need, variable * ceiling // need
    if expected["measured"]:
        curve = max(1, fixed + variable)
    slot = not expected["measured"] and (fixed < fixed_base or variable < per_base)
    per = max(variable, unit)
    preferred = max(base["minimumJobs"], min(base["preferredJobs"], units_fitting(max(0, ceiling - fixed))))
    least = fixed + base["minimumJobs"] * per
    reduced = grant["orchestration"]["floorMegabytes"] + unit
    request = expected["request"]
    request.update(fixedMegabytes=fixed, perJobMegabytes=per, preferredJobs=preferred, envelopePerJobMegabytes=per_base)
    request["rampSlot"] = slot
    if expected["measured"]:
        request["curveMegabytes"] = curve
    request.pop("minimumMegabytes", None), request.pop("floorMegabytes", None)
    if least > reduced:
        request.update(minimumMegabytes=least, floorMegabytes=reduced)
    reshape(request, total, basis)
    fixed, preferred = request["fixedMegabytes"], request["preferredJobs"]
    for key, jobs in (("one", 1), ("preferred", preferred)):
        expected[key].update(jobs=jobs, cpu=request["cpuPerJob"] * jobs, memoryMegabytes=per_base * jobs, fixedMegabytes=fixed, floorMegabytes=floor(total, basis))
    return expected


ordered = lambda value: json.dumps(value, sort_keys=True)
for case in tools["cases"]:
    for key in ("request", "one", "preferred"):
        assert ordered(sized(case, 2000)[key]) == ordered(case["expected"][key]), (case["id"], key, sized(case, 2000)[key], case["expected"][key])
totals = {row["name"]: row.get("total") for row in rows}
for name, proof in prepared.items():
    assert proof["plan"]["floorMegabytes"] == floor(totals[name], 2000), name
current = policy["memory"]["floorBasisPoints"]
changed = []
for case in tools["cases"]:
    derived = sized(case, current)
    for key in ("request", "one", "preferred"):
        if derived[key] != case["expected"][key]:
            changed.append((case["id"], key, {k: (case["expected"][key].get(k), v) for k, v in derived[key].items() if case["expected"][key].get(k) != v}))
            if ordered(case["expected"].get("ramped")) == ordered(case["expected"]["request"]) and key == "request":
                case["expected"]["ramped"] = derived[key]
            case["expected"][key] = derived[key]
for name, proof in prepared.items():
    proof["plan"]["floorMegabytes"] = floor(totals[name], current)
for row in changed:
    print(*row)
print("basis", current, "changed rows", len(changed), "prepared floors", sorted({p["plan"]["floorMegabytes"] for p in prepared.values()}))
if "--write" in sys.argv:
    for name in ("cargo-tools.json", "prepared.json"):
        path = os.path.join(tests, name)
        text = open(path, encoding="utf8").read()
        data = tools if name == "cargo-tools.json" else prepared
        indent = 2 if text.startswith("{\n  ") or text.startswith("[\n  ") else None
        open(path, "w", encoding="utf8").write(json.dumps(data, ensure_ascii=False, indent=indent, separators=None if indent else (",", ":")) + ("\n" if text.endswith("\n") else ""))
