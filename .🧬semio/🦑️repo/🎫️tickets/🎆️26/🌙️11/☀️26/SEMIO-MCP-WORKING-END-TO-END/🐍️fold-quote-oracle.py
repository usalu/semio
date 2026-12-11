"""Independent oracle for the hydration fold-quote fixture: plain json, no shared code with the Rust verdict."""
import json, sys

path = sys.argv[1]
axes = ["items", "copy", "capacity", "release", "depth"]
failed = 0
for row in json.load(open(path, encoding="utf-8"))["cases"]:
    need, ceiling, remaining = row["need"], row["ceiling"], row["remaining"]
    if row["stepItems"] > row["quotedItems"]:
        got = "unfundable:items-per-step"
    else:
        over = [a for a in axes if need[a] > ceiling[a]]
        if over:
            got = "unfundable:" + over[0]
        elif row["fuelNeed"] > row["ceilingFuel"]:
            got = "unfundable:fuel"
        elif any(need[a] > remaining[a] for a in axes) or row["fuelNeed"] > row["fuel"]:
            got = "wait"
        else:
            got = "funded"
    if got != row["expect"]:
        failed += 1
        print("FAIL", row["name"], got, row["expect"])
print(len(json.load(open(path, encoding="utf-8"))["cases"]), "rows,", failed, "failed")
sys.exit(1 if failed else 0)
