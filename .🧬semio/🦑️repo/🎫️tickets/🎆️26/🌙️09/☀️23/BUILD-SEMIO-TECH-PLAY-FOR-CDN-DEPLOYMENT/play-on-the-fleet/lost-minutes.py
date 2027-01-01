"""⏳ Where the minutes of play's pieces went, from remote-exec's pool and its job logs: for each try the wait for room, the sending, the build, and how it ended. Each minute counts once, in Mac minutes. Usage: python3 -I lost-minutes.py <folder of the pool> [--rows]"""
import collections, json, os, re, sys, time

folder = sys.argv[1]
rows = lambda path: [json.loads(line) for line in open(path, encoding="utf8") if line.strip()] if os.path.exists(path) else []
stamp = lambda text: time.mktime(time.strptime(text, "%Y-%m-%dT%H:%M:%S"))
results = {}
for name in os.listdir(folder):
    if match := re.fullmatch(r"queue-(g1-m\d+)\.results\.jsonl", name):
        for row in rows(os.path.join(folder, name)):
            results[row["id"]] = row
taken, count, tries = {}, collections.Counter(), []
for row in rows(os.path.join(folder, "pool-taken.jsonl")):
    if not row["id"].startswith("play-") or row["by"] == "laid-aside":
        continue
    if row["state"] == "taken":
        count[row["id"]] += 1
        taken[row["id"]] = row
    elif row["id"] in taken:
        start = taken.pop(row["id"])
        job = row.get("job") or f"{row['id']}@{row['by'][3:]}.{count[row['id']]}"
        log = os.path.join(folder, f"queue-{row['by']}-{job}.log")
        text = open(log, encoding="utf8", errors="replace").read() if os.path.exists(log) else ""
        began, started = re.search(r"^(\S+) job ", text, re.M), re.search(r"^(\S+) started", text, re.M)
        waited = re.search(r"^(\S+) waits", text, re.M)
        result = results.get(job, {})
        build = result.get("seconds") or 0
        whole = row["at"] - start["at"]
        room = max(0, (stamp(started[1]) if started else row["at"]) - stamp(waited[1])) if waited else 0
        limited, red = result.get("limited") or "", result.get("red")
        end = "green" if row.get("exit") == 0 else "stopped: last step wanted more memory" if result.get("stalled") or "growth" in str(limited) else "stopped: own people waited" if "own has waited" in limited else "stopped: disk or memory guard" if "disk" in limited else "red by the code" if red else "never began"
        if row["id"] == "play-stdio-media" and count[row["id"]] == 1:
            end, build = "stopped: last step wanted more memory", row["at"] - stamp(began[1]) if began else build
        tries.append({"piece": row["id"], "mac": row["by"], "at": time.strftime("%H:%M", time.localtime(start["at"])), "end": end, "build": build / 60, "room": room / 60, "other": max(0, whole - build - room) / 60, "compiled": json.loads(result.get("units") or "{}").get("build.units.compiled", 0), "shared": json.loads(result.get("units") or "{}").get("build.units.restored.fleet", 0)})
total = collections.defaultdict(lambda: [0, 0.0])
for one in tries:
    for key, value in ((one["end"], one["build"]), ("waiting for memory before the start", one["room"]), ("sending, handing over, clearing up", one["other"])):
        if value:
            total[key][0] += 1
            total[key][1] += value
for key, (number, minutes) in sorted(total.items(), key=lambda row: -row[1][1]):
    print(f"{minutes:7.0f} min  {number:3}  {key}")
print(f"{sum(row[1] for row in total.values()):7.0f} min in all, {len(tries)} tries")
if "--rows" in sys.argv:
    for one in tries:
        print(one["at"], one["mac"], one["piece"][5:], "|", one["end"], "| build", round(one["build"], 1), "room", round(one["room"], 1), "other", round(one["other"], 1), "| compiled", one["compiled"], "shared", one["shared"])
