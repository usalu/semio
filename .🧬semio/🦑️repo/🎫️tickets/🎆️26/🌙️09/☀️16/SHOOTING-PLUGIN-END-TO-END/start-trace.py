"""🔬️ Lists, per renderer thread of a start-trace.mjs timeline, the busy tasks and what ran inside the long ones. Usage: python3 -I start-trace.py <trace.json>"""
import json, sys, collections

events = json.load(open(sys.argv[1]))
events = events["traceEvents"] if isinstance(events, dict) else events
names = {(e["pid"], e["tid"]): e["args"]["name"] for e in events if e.get("name") == "thread_name"}
start = min(e["ts"] for e in events if e.get("name") in ("navigationStart", "ResourceSendRequest") and e.get("ts"))
threads = collections.defaultdict(list)
for e in events:
    if e.get("ph") == "X" and e.get("dur", 0) > 1000:
        threads[(e["pid"], e["tid"])].append(e)
busy = sorted(threads, key=lambda key: -sum(e["dur"] for e in threads[key] if "RunTask" in e["name"]))
for key in busy[:6]:
    own = sorted(threads[key], key=lambda e: e["ts"])
    tasks = [e for e in own if "RunTask" in e["name"] and e["dur"] > 300_000]
    print(names.get(key), key, "busy", round(sum(e["dur"] for e in own if "RunTask" in e["name"]) / 1e6, 1), "s")
    for task in tasks:
        inside = collections.Counter()
        for e in own:
            if e is not task and task["ts"] <= e["ts"] < task["ts"] + task["dur"]:
                inside[e["name"]] = max(inside[e["name"]], e["dur"])
        print(f"  at {(task['ts'] - start) / 1e6:.2f} s for {task['dur'] / 1e6:.2f} s:", ", ".join(f"{n} {d / 1e3:.0f}ms" for n, d in inside.most_common(7)))
