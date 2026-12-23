"""🧮️ Reads the samples of offload-saturation-memory-sample.py and answers: what each worker books and holds, by owner, which processes stand behind unmeasured grants, and whether a 3600 MB lent job would fit today and with every measured grant booked at its observed peak plus a margin.

The spare figure is rebuilt from the decision code (`📏️decision/🟦️.ts`) and the authored policy: available - floor - light lane - pressure charge - (booked - held), and the managed budget when that is tighter. Rules of single requests (queue order, ramp slots, load) are not modelled, so "fits" means "fits by memory".

Usage: python3 -I offload-saturation-memory-analyse.py <samples.jsonl>"""
import collections
import json
import statistics
import sys

FLOOR_SHARE, LANE, RESERVE, NEED, MARGIN_SHARE, MARGIN_MINIMUM = 0.20, 1024, 4096, 3600, 0.10, 256
rows = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8") if line.strip()]
rows = [row for row in rows if row.get("grants") and row.get("memory") and row.get("host")]


def key(row, grant):
    born = row["grants"]["atMs"] - grant["ageSeconds"] * 1000
    return (row["origin"], grant["operation"], grant["reservedMegabytes"], round(born / 4000))


def identity(row):
    seen, out = {}, []
    for grant in row["grants"]["top"]:
        born = row["grants"]["atMs"] - grant["ageSeconds"] * 1000
        out.append((seen.setdefault((row["origin"], grant["operation"], grant["reservedMegabytes"], born), born), grant))
    return out


lives = collections.defaultdict(list)
for row in rows:
    for born, grant in identity(row):
        stem = (row["origin"], grant["operation"], grant["reservedMegabytes"])
        match = next((life for life in lives[stem] if abs(life["born"] - born) <= 3000), None)
        if match is None:
            match = {"born": born, "seen": []}
            lives[stem].append(match)
        match["seen"].append((row, grant))
        grant["_life"] = match
for group in lives.values():
    for life in group:
        observed = [grant["observedMegabytes"] for _, grant in life["seen"] if grant["observedMegabytes"] is not None]
        life["peak"] = max(observed) if observed else None


def owner(grant):
    operation, label = grant["operation"], grant.get("label", "")
    if operation == "remote-execution" or label.startswith("fleet:") or (operation == "test-file" and grant["priority"] == "lent"):
        return "fleet job"
    if label.startswith("stage:") or operation in ("graph-plan", "maintenance", "dependencies"):
        return "standing role"
    if operation in ("interactive-service", "unadmitted-run"):
        return "machine's own agents"
    return "not attributable (" + operation + ")"


def spare(host, grants, unrealized, committed, managed, lane):
    total, available = host["totalMegabytes"], host["availableMegabytes"]
    floor = max(1536, min(4096, int(total * FLOOR_SHARE)))
    credited = int(host["compressedMegabytes"] * 0.5) if host["pressure"] == "normal" else 0
    swapped = int(max(0, host["swapUsedMegabytes"] - int(total * 0.25)) * 0.5)
    charge = max(0, min(available, credited + swapped, int(total * 0.075)))
    available -= charge
    unmanaged = max(total - available - managed, RESERVE)
    return min(available - lane - floor - unrealized, total - floor - unmanaged - committed), charge


def median(values):
    return int(statistics.median(values)) if values else 0


for origin in sorted({row["origin"] for row in rows}):
    own = [row for row in rows if row["origin"] == origin]
    figures = collections.defaultdict(list)
    for row in own:
        host, grants = row["host"]["memory"], [grant for _, grant in identity(row)]
        by = collections.defaultdict(lambda: [0, 0, 0])
        totals = collections.Counter()
        for grant in grants:
            booked, seen, peak = grant["bookedMegabytes"], grant["observedMegabytes"], grant["_life"]["peak"]
            cell = by[owner(grant)]
            cell[0] += booked
            if seen is None:
                cell[2] += booked
                totals["unmeasured"] += booked
            else:
                cell[1] += seen
                totals["idle"] += max(0, booked - seen)
            held = seen or 0
            corrected = booked if peak is None else min(booked, max(peak + MARGIN_MINIMUM, int(peak * (1 + MARGIN_SHARE))))
            for name, value in (("now", booked), ("corrected", corrected), ("none", held)):
                totals[name + " unrealized"] += max(0, value - held)
                totals[name + " committed"] += value
                totals[name + " managed"] += seen if seen is not None else value
        figures["available"].append(host["availableMegabytes"])
        figures["booked"].append(row["grants"]["bookedMegabytes"])
        figures["listed short"].append(row["grants"]["count"] - len(grants))
        figures["measured unused"].append(totals["idle"])
        figures["unmeasured booked"].append(totals["unmeasured"])
        for name in ("fleet job", "standing role", "machine's own agents"):
            for index, column in enumerate(("booked", "held", "unmeasured")):
                figures[f"{name} {column}"].append(by[name][index] if name in by else 0)
        figures["other booked"].append(sum(cell[0] for label, cell in by.items() if label.startswith("not attr")))
        for name in ("now", "corrected", "none"):
            for lane, suffix in ((LANE, ""), (0, " lane lent")):
                value, charge = spare(host, grants, totals[name + " unrealized"], totals[name + " committed"], totals[name + " managed"], lane)
                figures["spare " + name + suffix].append(value)
        figures["charge"].append(charge)
        tree = row["memory"].get("tree") or []
        figures["replica"].append(sum(item["megabytes"] for item in tree if " replica run" in item["command"]))
        for other in row["memory"]["others"]:
            command = other["command"]
            name = "fleet daemon tree" if "fleet/entry/boot.sh" in command else "Claude" if command == "Claude" else "git fsmonitor" if "fsmonitor" in command else None
            if name:
                figures[name].append(other["megabytes"])
    print(f"\n## {origin}: {len(own)} samples")
    for name, values in figures.items():
        extra = f"  fits {sum(value >= NEED for value in values)}/{len(values)}" if name.startswith("spare") else ""
        print(f"{name:34} median {median(values):6}  min {int(min(values)):6}  max {int(max(values)):6}{extra}")

print("\n## unmeasured grants (never observed in any sample)")
for (origin, operation, reserved), group in sorted(lives.items()):
    for life in group:
        if life["peak"] is not None:
            continue
        first, grant = life["seen"][0]
        longest = max(item["ageSeconds"] for _, item in life["seen"])
        if longest < 60:
            continue
        candidates = collections.Counter()
        for row, _ in life["seen"]:
            for process in (row["memory"].get("tree") or []) + ((row["memory"].get("subjects") or {}).get("top") or []):
                born = row["memory"]["atMs"] - process["elapsedSeconds"] * 1000
                if -15000 <= life["born"] - born <= 30000:
                    candidates[(process["pid"], (process.get("command") or process.get("owner") or "")[:150])] += 1
        booked = [item["bookedMegabytes"] for _, item in life["seen"]]
        print(f"{origin} {operation} {grant['priority']} label={grant.get('label')} reserved {reserved} booked {min(booked)}-{max(booked)} age up to {longest} s, {len(life['seen'])} samples; started with it: " + (" | ".join(f"{pid} {command}" for (pid, command), _ in candidates.most_common(3)) or "no listed process"))

print("\n## build-agent refusal lines")
for origin in sorted({row["origin"] for row in rows}):
    lines = {line for row in rows if row["origin"] == origin for line in row.get("agent") or [] if " refused: " in line}
    print(origin, dict(collections.Counter(line.split()[-1] for line in lines)), "distinct lines", len(lines))
