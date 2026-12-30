"""worker-rebuilds.py: how often the workers really ran the stages that depend on the repo tools, from `ready-timings.json` in the store. The files keep a limited number of runs, so each machine counts only over the time its file covers. Reads only.

usage: python3 -I worker-rebuilds.py [days]
"""
import collections
import glob
import json
import statistics
import sys
import time

days, now, total = float(sys.argv[1]) if len(sys.argv) > 1 else 3, time.time(), collections.defaultdict(list)
print("machine  days covered | runs a day per stage (passed / all), hours a day in all stages")
for file in sorted(glob.glob("/Users/Shared/semio-store/v1/origins/g1-m*/ready-timings.json")):
    machine, runs = file.split("/")[-2], [run for run in json.load(open(file)).get("runs", []) if run.get("startedMs") and run.get("endedMs")]
    if not runs:
        continue
    oldest = min(run["startedMs"] for run in runs) / 1000
    begin = max(now - days * 86400, oldest)
    span, recent = (now - begin) / 86400, [run for run in runs if run["startedMs"] / 1000 >= begin]
    stages = collections.defaultdict(list)
    for run in recent:
        stages[run["stage"]].append(run)
    whole = oldest <= now - days * 86400
    print(f"{machine} {span:4.1f}{'' if whole else ' (file is shorter)'} | " + ", ".join(f"{stage} {sum(run.get('exit') == 0 for run in rows) / span:.1f}/{len(rows) / span:.1f}" for stage, rows in sorted(stages.items())) + f" | {sum(run['endedMs'] - run['startedMs'] for run in recent) / 3.6e6 / span:.1f} h, {len({run.get('digest') for run in recent})} digests, {len(runs)} runs kept")
    if span >= 0.5:
        for stage, rows in stages.items():
            total[stage].append((len(rows) / span, [(run["endedMs"] - run["startedMs"]) / 1000 for run in rows if run.get("exit") == 0], len({run.get("digest") for run in rows}) / span))
print("\nstage | median runs a day and worker | median different digests a day and worker | seconds of a passed run: median, 90 %")
for stage, rows in sorted(total.items()):
    seconds = sorted(value for _, values, _ in rows for value in values)
    print(f"{stage:16} | {statistics.median(row[0] for row in rows):5.1f} ({len(rows)} workers) | {statistics.median(row[2] for row in rows):5.1f} | {f'{statistics.median(seconds):.0f}, {seconds[int(len(seconds) * .9)]:.0f} ({len(seconds)} runs)' if seconds else '-'}")
