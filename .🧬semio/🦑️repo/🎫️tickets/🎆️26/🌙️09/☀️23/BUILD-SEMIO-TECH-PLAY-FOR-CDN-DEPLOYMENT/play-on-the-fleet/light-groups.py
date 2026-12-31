"""🧺️ The groups of the large run: the light hub components in groups of at most <size>, each next one the one that adds the fewest own crates to what its machine has compiled before (it keeps them), then the extensions, one job each. Heavy ones (measured above 4 GB) and those built already are left out and named. Usage: python3 -I light-groups.py <size> [--done=<component,…>] [--later=<component,…>: at the end, code not proven yet] [--json=<file>] <closures.json>..."""
import json, sys

HEAVY = {"stdio": 9306, "process": 8944, "architect": 8131, "cad": 8036, "puzzle": 6148, "flow": 5105, "space": 5055, "sourcing": 4824, "note": 4814, "raster": 4577, "procedural": 4553, "stdio-office": 4231, "sourcing-beams": 4221, "sourcing-slabs": 4196, "sourcing-windows": 4116}
size = int(sys.argv[1])
done = set(next((word[7:].split(",") for word in sys.argv if word.startswith("--done=")), []))
later = set(next((word[8:].split(",") for word in sys.argv if word.startswith("--later=")), []))
rows = {row["component"]: row for path in sys.argv[2:] if not path.startswith("--") for row in json.load(open(path)) if row.get("names")}
missing = [name for name in HEAVY if name not in rows]
have = set().union(*(set(rows[name]["names"]) for name in done)) if done else set()
left = [name for name in rows if name not in HEAVY and name not in done]
order = []
for hub, behind in ((True, False), (False, False), (True, True), (False, True)):
    part = {name for name in left if (rows[name]["workspace"] == "🌎️hub") == hub and (name in later) == behind}
    while part:
        best = min(part, key=lambda name: (len(set(rows[name]["names"]) - have), len(rows[name]["names"]), name))
        fresh = set(rows[best]["names"]) - have
        order.append((best, len(fresh)))
        have |= fresh
        part.remove(best)
groups = []
for name, fresh in order:
    place = rows[name]["workspace"]
    if groups and groups[-1]["workspace"] == place and len(groups[-1]["components"]) < size:
        groups[-1]["components"].append(name)
        groups[-1]["crates"].append(rows[name]["crate"])
        groups[-1]["new"] += fresh
    else:
        groups.append({"workspace": place, "components": [name], "crates": [rows[name]["crate"]], "new": fresh})
for number, group in enumerate(groups, 1):
    print(f"{number:3} new {group['new']:5} | {group['workspace'][-40:]} | {', '.join(group['components'])}")
print("light", len(left), "in", len(groups), "jobs, own crates new", sum(group["new"] for group in groups), "| heavy", len(HEAVY), "of them without a known closure:", missing)
target = next((word[7:] for word in sys.argv if word.startswith("--json=")), None)
if target:
    json.dump(groups, open(target, "w", encoding="utf8"), ensure_ascii=False, indent=1)
