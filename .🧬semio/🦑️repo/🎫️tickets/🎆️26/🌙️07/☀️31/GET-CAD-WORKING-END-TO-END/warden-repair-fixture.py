"""Trims the recorded warden alarms of 2026-11-29 15:14 to 15:24 into the privacy-clean replay fixture of the out-of-memory law test: no owner text, no command, no path, no machine name; pids renumbered in order of appearance, time as seconds since the first alarm. Usage: python3 warden-repair-fixture.py <alarms.jsonl> <fixture.json>"""
import datetime
import json
import sys

source, target = sys.argv[1], sys.argv[2]
rows = [json.loads(line) for line in open(source, encoding="utf-8")]
local = lambda row: datetime.datetime.fromtimestamp(row["atMs"] / 1000)
window = [row for row in rows if local(row).strftime("%Y-%m-%d") == "2026-11-29" and "15:14:00" <= local(row).strftime("%H:%M:%S") <= "15:24:59"]
window.sort(key=lambda row: row["atMs"])
start = window[0]["atMs"] // 1000
numbers = {}
for row in window:
    numbers.setdefault(row["pid"], len(numbers) + 1)

subjects = []
for pid, number in numbers.items():
    seen = [row for row in window if row["pid"] == pid]
    first = seen[0]
    subjects.append({
        "pid": number, "kind": first["kind"],
        "megabytes": max(row["megabytes"] for row in seen),
        "suspendedAtStart": first["action"] == "cancel" and first["reason"] == "overdue",
    })

seconds = {}
for row in window:
    second = row["atMs"] // 1000 - start
    seconds.setdefault(second, row["host"])
ticks = [{"second": second, "availableMegabytes": host["availableMegabytes"], "pressure": host["pressure"], "swapOutMegabytesPerSecond": host["swapOutMegabytesPerSecond"]} for second, host in sorted(seconds.items())]

recorded = []
for row in window:
    recorded.append({"second": row["atMs"] // 1000 - start, "action": row["action"], "reason": row["reason"], "kind": row["kind"], "pid": numbers[row["pid"]], "megabytes": row["megabytes"]})

fixture = {
    "_comment": "Trimmed and privacy-clean record of the warden alarms of 2026-11-29 15:14 to 15:24 (a 16 GB macOS host, kernel pressure critical, available memory 1,678 to 2,700 MB, the OS panel for too little application memory showed from 15:21): no owner, command or path, pids renumbered, time in seconds since the first alarm. `subjects` are the processes the recorded alarms acted on (megabytes: the largest footprint the alarms charged them), `ticks` the host numbers at each alarm second, `recorded` the actions the recorded policy took. `expect` is written by the independent Python oracle of the replay (python3 🐍️.py --write), never by the TypeScript implementation.",
    "totalMegabytes": 16384,
    "host": {"swapUsedMegabytes": 7000, "swapFreeMegabytes": 8192, "swapVolumeFreeMegabytes": 40000, "compressedMegabytes": 5000},
    "model": {"criticalBelowAvailableMegabytes": 3200, "explanation": "The kernel was critical at up to 2,700 MB available in the record and never reported a calmer level in the window; the simulated kernel is critical while the available memory is below 3,200 MB and normal above it."},
    "subjects": subjects,
    "ticks": ticks,
    "recorded": recorded,
}
json.dump(fixture, open(target, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
open(target, "a").write("\n")
print(len(window), "alarms", len(ticks), "ticks", len(subjects), "subjects")
