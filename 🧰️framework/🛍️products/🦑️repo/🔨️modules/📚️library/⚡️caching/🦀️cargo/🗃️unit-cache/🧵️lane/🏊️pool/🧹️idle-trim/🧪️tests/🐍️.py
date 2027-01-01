"""🐍️ The independent oracle of the maintenance trim: plans every case of the vectors from the pool policy alone. Usage: python3 🐍️.py"""
import json, pathlib, re, sys

here = pathlib.Path(__file__).resolve().parent
read = lambda path: json.loads(path.read_text("utf8"))
rules = read(here.parents[3] / "🧬️schema" / "🔣️.json")
find = lambda node: node["pool"] if isinstance(node, dict) and "pool" in node and "maximumLanes" in node["pool"] else next((found for value in (node.values() if isinstance(node, dict) else node if isinstance(node, list) else []) if (found := find(value))), None)
pool = find(rules)
numbered = read(here.parent / "🧬️schema" / "🔣️.json")["numbered"]


def plan(case):
    lanes = []
    for name, age, facts in case["lanes"]:
        product = name.startswith(pool["product"]["prefix"])
        recent = not facts.get("unflavoured") and age * 3600000 < pool["recentMilliseconds"]
        retained = facts.get("held", False) or product and age * 3600000 < pool["product"]["retainMilliseconds"]
        lanes.append({**facts, "id": name, "age": age, "retained": retained, "recent": recent, "product": product, "named": not product and not re.fullmatch(numbered, name)})
    lanes = [lane for lane in lanes if not lane["retained"]]
    safe = lambda lane: lane.get("claimed") or lane["recent"] or lane["named"]
    oldest = sorted(lanes, key=lambda lane: -lane["age"])
    gone = []
    for owner in {lane["owner"] for lane in lanes if "owner" in lane}:
        group = [lane for lane in oldest if lane.get("owner") == owner]
        kept = ([lane for lane in group if lane.get("claimed")] or [lane for lane in group if safe(lane)] or group)[-1]
        gone += [lane["id"] for lane in group if lane is not kept and not safe(lane)]
    count = len(lanes) - len(gone)
    size = sum(lane.get("bytes", 0) for lane in lanes if lane["id"] not in gone)
    quota = max(case["quotaBytes"], sum(lane.get("bytes", 0) for lane in lanes if not lane.get("unflavoured")))
    for lane in oldest:
        if lane["id"] in gone or safe(lane):
            continue
        if count <= pool["maximumLanes"] and size <= quota:
            break
        gone.append(lane["id"])
        count, size = count - 1, size - lane.get("bytes", 0)
    for workspace in {lane["workspace"] for lane in lanes if "workspace" in lane}:
        group = [lane for lane in oldest if lane.get("workspace") == workspace and lane["id"] not in gone and not lane["product"]]
        excess = len(group) - pool["maximumLanesPerWorkspace"]
        gone += [lane["id"] for lane in group if not safe(lane)][:max(0, excess)]
    return sorted(gone)


for case in read(here / "🔣️.json")["cases"]:
    assert plan(case) == case["removed"], (case["name"], plan(case))
sys.exit(0)
