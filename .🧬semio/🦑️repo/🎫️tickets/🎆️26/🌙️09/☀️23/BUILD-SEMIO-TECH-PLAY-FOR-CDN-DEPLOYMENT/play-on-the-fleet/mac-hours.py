"""🕰️ What each Mac of the pool did, minute by minute: a piece of play, a piece of others, or none. A piece ends with the next line of the same id, whoever wrote it. Usage: python3 -I mac-hours.py <pool-taken.jsonl> <from YYYY-MM-DDTHH:MM> <to> <pause from HH:MM the same day> <machine>…"""
import collections, json, sys, time

stamp = lambda text: time.mktime(time.strptime(text, "%Y-%m-%dT%H:%M"))
path, first, last, pause = sys.argv[1:5]
begin, end, pause = stamp(first), stamp(last), stamp(last[:11] + pause)
rows = [json.loads(line) for line in open(path, encoding="utf8") if line.strip()]
for machine in sys.argv[5:]:
    spans, running = [], {}
    for row in rows:
        if row["id"] in running:
            spans.append((running.pop(row["id"]), row["at"], row["id"]))
        if row["state"] == "taken" and row["by"] == machine:
            running[row["id"]] = row["at"]
    spans += [(at, end, name) for name, at in running.items()]
    total, now = collections.Counter(), begin
    for start, stop, name in sorted(spans) + [(end, end, "")]:
        start, stop = min(max(start, now), end), min(stop, end)
        for label, low, high in (("no piece", now, start), ("play" if name.startswith("play-") else "others", start, max(start, stop))):
            total[label + ", before the pause"] += max(0, min(high, pause) - low)
            total[label + ", in the pause"] += max(0, high - max(low, pause))
        now = max(now, start, stop)
    print(machine, {key: round(value / 60) for key, value in sorted(total.items()) if value > 30}, "sum", round(sum(total.values()) / 60), "of", round((end - begin) / 60))
