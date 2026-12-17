"""🐍️ Independent oracle of `need_target`: python3 -I 🐍️need-target.py < 📄️need-target.json prints one expected size per case."""
import json, math, sys
doc = json.load(sys.stdin)
rule, unit = doc["rule"], doc["unit"]
MIB = 1048576
def target(case):
    share = math.floor(case["hostFree"] * case["percent"] / 100 / MIB) * MIB
    need = math.ceil(case["need"] / MIB) * MIB
    declared = case["declared"]
    capacity = max(min(declared, 67108864), min(declared, max(share, need)))
    align = rule["alignBytes"]
    total = case["hostFree"] + case["allocated"]
    kept = max(rule["growHostFreeFloorBytes"], math.floor(total * rule["growHostFreeFloorPercent"] / 100))
    ceiling = min(rule["maximumBytes"], 34359738368, max(total - kept, 0))
    return max(math.floor(min(math.ceil(capacity / align) * align, ceiling) / align) * align - unit, 0)
for case in doc["cases"]:
    print(target(case))
