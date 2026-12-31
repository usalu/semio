"""🎁️ What opening a machine for others brought, from the scheduler's record of lent actions (`.cache/f/sidecars/build-scheduler.lent/<UTC day>.jsonl`, one line per attempt, written when it ends). Reads only. Usage, from the checkout root on the hub: python3 -I what-an-opening-brought.py <worker> <from ISO> <to ISO> (a time without offset is UTC). `seconds of compile` are the seconds of the command itself of the units completed with exit code 0, `seconds held` the time from hand-out to end.
@see ./every-lent-unit-leaves-a-line-2026-12-31.md"""
import datetime, glob, json, sys

worker, *bounds = sys.argv[1:4]


def when(text):
    moment = datetime.datetime.fromisoformat(text.replace("Z", "+00:00"))
    return moment if moment.tzinfo else moment.replace(tzinfo=datetime.timezone.utc)


low, high = map(when, bounds)
files = sorted(glob.glob(".cache/f/sidecars/build-scheduler.lent/*.jsonl"))
if not files:
    sys.exit("no record: .cache/f/sidecars/build-scheduler.lent holds no file / kein Protokoll vorhanden")
rows, broken, first = [], 0, None
for path in files:
    for text in open(path, encoding="utf8"):
        try:
            row = json.loads(text)
            at = when(row["at"])
        except (ValueError, KeyError):
            broken += 1
            continue
        first = at if first is None or at < first else first
        if row["worker"] == worker and low <= at < high:
            rows.append(row)

units = [row for row in rows if row["kind"] == "unit"]
good = [row for row in units if row["end"] == "completed" and row.get("exitCode") == 0]
ends = {}
for row in units:
    name = row["end"] if row["end"] != "completed" else "completed with a result" if row.get("exitCode") == 0 else "completed with a compile error"
    if row["end"] == "refused":
        name += " " + row.get("cause", "?")
    ends[name] = ends.get(name, 0) + 1
others = {}
for row in rows:
    if row["kind"] != "unit":
        others[row["kind"]] = others.get(row["kind"], 0) + 1
nice = sorted({row["niceness"] for row in rows if "niceness" in row})

print(f"{worker}, {low.isoformat()} to {high.isoformat()}")
if first is None or first > low:
    print(f"the record begins at {first.isoformat() if first else '-'}: earlier actions are not in it / das Protokoll beginnt erst dort")
print(f"units taken: {len(units)}; " + (", ".join(f"{name} {count}" for name, count in sorted(ends.items())) or "none"))
print(f"seconds of compile taken over: {sum(row.get('executionSeconds', 0) for row in good):.0f} (seconds held by these units: {sum(row['runSeconds'] for row in good):.0f}; {sum('executionSeconds' not in row for row in good)} without a command time)")
print(f"results taken for storing under a cache key: {sum('key' in row for row in good)}")
print(f"other actions: {', '.join(f'{name} {count}' for name, count in sorted(others.items())) or 'none'}; nice values seen: {nice or 'none reported'}")
if broken:
    print(f"unreadable lines: {broken}")
print("restored later by another machine: not readable today / heute nicht lesbar. The record's key is the action key of the scheduler; other machines restore a unit under its unit key, which the action does not carry, and the cache server keeps who read a key only as counts per producer>consumer pair (fleet/consumption.json).")
