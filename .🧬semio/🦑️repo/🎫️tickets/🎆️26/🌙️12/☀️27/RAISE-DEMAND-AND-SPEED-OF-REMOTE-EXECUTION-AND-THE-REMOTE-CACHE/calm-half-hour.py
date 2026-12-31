"""🌿️ Reads a marked machine's records every 15 s until its swap was below <GB> and its memory calm for 30 minutes without a gap and its sync had nothing left to send in the last three readings, or until <hours> are over; opens nothing. Usage: python3 -I calm-half-hour.py <worker> <swap GB> <hours> <log>"""
import json, sys, time

worker, limit, hours, log = sys.argv[1], float(sys.argv[2]) * 1000, float(sys.argv[3]), sys.argv[4]
base = f"/Users/Shared/semio-store/v1/origins/{worker}/"
load = lambda name: json.load(open(base + name, encoding="utf8"))
rows, since, sent, end = [], time.time(), 0, time.time() + hours * 3600
while time.time() < end:
    try:
        activity, memory, waiting = load("activity.json"), load("memory.json"), load("waiters.json")
        host = memory["host"]
        row = (activity["turnMs"] / 1000, host["swapUsedMegabytes"], host["availableMegabytes"], host["swapVolumeFreeMegabytes"] / 1024, activity["total"] - activity["done"], waiting["count"], waiting["grantableMegabytes"])
        old = time.time() - min(activity["wallMs"], memory["atMs"]) / 1000
        calm = row[1] < limit and memory["level"] == "calm" and old < 300
    except (OSError, ValueError, KeyError):
        time.sleep(15)
        continue
    with open(log, "a", encoding="utf8") as handle:
        handle.write(time.strftime("%Y-%m-%dT%H:%M:%S ") + f"round {row[0]:.0f} swap {row[1]} available {row[2]} disk {row[3]:.1f} left {row[4]} waiting {row[5]} grantable {row[6]} {memory['level']} age {old:.0f}\n")
    if not calm:
        since, rows = time.time(), []
    else:
        rows.append(row)
    sent = sent + 1 if row[4] == 0 else 0
    if time.time() - since >= 1800 and sent >= 3:
        break
    time.sleep(15)
met = time.time() - since >= 1800 and sent >= 3
print("MET" if met else "NOT MET", worker, f"{(time.time() - since) / 60:.0f} calm minutes, nothing left to send in the last {sent} readings")
if rows:
    print(f"round median {sorted(r[0] for r in rows)[len(rows) // 2]:.0f} max {max(r[0] for r in rows):.0f} s | swap max {max(r[1] for r in rows)} MB | available min {min(r[2] for r in rows)} MB | disk min {min(r[3] for r in rows):.1f} GiB | waiting max {max(r[5] for r in rows)} | grantable min {min(r[6] for r in rows)} MB | {len(rows)} readings")
