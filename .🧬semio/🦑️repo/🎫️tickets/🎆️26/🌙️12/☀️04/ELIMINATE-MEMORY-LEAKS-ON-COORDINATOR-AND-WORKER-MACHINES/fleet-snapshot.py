"""📸 Appends one per-machine memory snapshot of every fleet origin (warden mirrors) to 🗑️generated/fleet.jsonl and prints a table."""
import json, os, pathlib, re, sys, time

ORIGINS = pathlib.Path("/Users/Shared/semio-store/v1/origins")
OUT = pathlib.Path(__file__).parent / "🗑️generated" / "fleet.jsonl"
KINDS = [
    ("replica", re.compile(r"--boot-child")),
    ("fsevents", re.compile(r"fseventsd")),
    ("fsmonitor", re.compile(r"fsmonitor--daemon")),
    ("unitcache", re.compile(r"--semio-un")),
    ("slicepool", re.compile(r"👷️worker")),
    ("servicehost", re.compile(r"service host run|--eval")),
    ("bootsh", re.compile(r"boot\.sh run")),
    ("bunexe", re.compile(r"^bun\.exe$")),
    ("decoder", re.compile(r"VTDecoderXPCService")),
]

def kind(command):
    for name, pattern in KINDS:
        if pattern.search(command):
            return name
    return None

def snapshot(origin):
    data = json.loads((origin / "memory.json").read_text())
    rows = {}
    for entry in data.get("tree", []) + data.get("others", []):
        name = kind(entry.get("command", ""))
        if name:
            rows.setdefault(name, []).append((entry["megabytes"], entry.get("elapsedSeconds")))
    host = data["host"]
    return {"origin": origin.name, "ageS": round(time.time() - data["atMs"] / 1000), "level": data["level"], "availMB": host["availableMegabytes"], "swapMB": host["swapUsedMegabytes"], "foreignMB": data.get("foreign", {}).get("megabytes"), "kinds": {name: max(v)[0] for name, v in rows.items()}, "ages": {name: max(v)[1] for name, v in rows.items()}}

rows = []
for origin in sorted(ORIGINS.iterdir()):
    try:
        rows.append(snapshot(origin))
    except Exception as error:
        rows.append({"origin": origin.name, "error": str(error)})
OUT.parent.mkdir(exist_ok=True)
with OUT.open("a") as handle:
    handle.write(json.dumps({"at": time.strftime("%H:%M"), "rows": rows}) + "\n")
names = [name for name, _ in KINDS]
print("origin     age  level   avail  swap " + " ".join(f"{n[:9]:>9}" for n in names))
for row in rows:
    if "error" in row:
        print(row["origin"], row["error"]); continue
    print(f"{row['origin']:<10}{str(row['ageS']):>4}s {str(row['level']):<7}{str(row['availMB']):>6}{str(row['swapMB']):>6} " + " ".join(f"{row['kinds'].get(n, ''):>9}" for n in names))
