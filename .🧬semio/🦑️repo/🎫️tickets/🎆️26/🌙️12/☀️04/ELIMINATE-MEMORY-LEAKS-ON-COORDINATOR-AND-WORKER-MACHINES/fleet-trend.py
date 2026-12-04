"""📉 Reads 🗑️generated/fleet.jsonl and prints, per machine and process kind, first/min/max/last megabytes and whether the process restarted in between."""
import json, pathlib

series = [json.loads(line) for line in (pathlib.Path(__file__).parent / "🗑️generated" / "fleet.jsonl").read_text().splitlines()]
print(f"{len(series)} samples {series[0]['at']}..{series[-1]['at']}")
table = {}
for sample in series:
    for row in sample["rows"]:
        for name, mb in row.get("kinds", {}).items():
            age = row["ages"].get(name)
            table.setdefault((row["origin"], name), []).append((mb, age))
for (origin, name), values in sorted(table.items()):
    mbs = [mb for mb, _ in values]
    ages = [age for _, age in values if age is not None]
    restarted = any(b < a for a, b in zip(ages, ages[1:]))
    print(f"{origin:<10}{name:<12} first={mbs[0]:>5} min={min(mbs):>5} max={max(mbs):>5} last={mbs[-1]:>5} delta={mbs[-1]-mbs[0]:>+6} n={len(mbs)}{' restarted' if restarted else ''}")
