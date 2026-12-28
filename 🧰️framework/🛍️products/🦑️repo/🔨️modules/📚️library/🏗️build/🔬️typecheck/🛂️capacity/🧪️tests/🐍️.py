"""🧮️ Independent oracle of the typecheck booking: the reservation, its source, whether the machine can ever grant it and the compiler heap."""
import json
import math
import pathlib
import re

fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))
rules = fixture["rules"]


def half_up(value):
    return math.floor(value + 0.5)


def book(total, peaks):
    share = total * rules["floorBasisPoints"] // 10000
    floor = min(total, max(rules["floorMinimumMegabytes"], min(rules["floorMaximumMegabytes"], share)))
    room = (total - floor) * rules["budgetBasisPoints"] // 10000
    margin = (10000 + rules["marginBasisPoints"]) / 10000
    if len(peaks) >= rules["minimumSamples"]:
        rank = math.ceil(len(peaks) * rules["quantileBasisPoints"] / 10000)
        megabytes, source = max(rules["minimumMegabytes"], half_up(sorted(peaks)[rank - 1] * margin)), "measured"
    elif peaks and half_up(max(peaks) * margin) > rules["firstRunMegabytes"]:
        megabytes, source = half_up(max(peaks) * margin), "outgrown"
    else:
        megabytes, source = min(rules["firstRunMegabytes"], room), "first-run"
    declared = max(rules["heapMinimumMegabytes"], min(rules["heapMaximumMegabytes"], math.floor(total * rules["heapHostShare"])))
    return {"megabytes": megabytes, "source": source, "fits": megabytes <= room, "heapMegabytes": min(declared, megabytes)}


def heap_options(options, ceiling):
    pattern = r"--max-old-space-size[= ](\d+)"
    if re.search(pattern, options):
        return re.sub(pattern, lambda match: f"--max-old-space-size={min(int(match.group(1)), ceiling)}", options)
    return f"{options} --max-old-space-size={ceiling}".strip()


failures = [case["name"] for case in fixture["booking"] if book(case["totalMegabytes"], case["peaks"]) != case["expected"]]
failures += [row["options"] for row in fixture["heapOptions"] if heap_options(row["options"], row["ceiling"]) != row["expected"]]
print(json.dumps({"cases": len(fixture["booking"]) + len(fixture["heapOptions"]), "failures": failures}, ensure_ascii=False))
raise SystemExit(1 if failures else 0)
