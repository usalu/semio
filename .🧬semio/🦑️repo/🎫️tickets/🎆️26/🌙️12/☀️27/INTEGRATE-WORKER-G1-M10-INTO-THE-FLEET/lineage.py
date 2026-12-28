"""🧾️ Tells for every file that lacks lines of ours whether the peers built on our version (every put since ours has a base that leads back to it) or replaced it without knowing it."""
import glob, json, datetime
B = "/Users/ueli/semio-g1-m10-integration-2026-12-27/"
report = {row[2]: row for row in json.load(open(B + "survival.json")) if row[0] >= 3}
events = {path: [] for path in report}
for name in glob.glob("/Volumes/semio-store/v1/origins/*/segments/*"):
    for line in open(name, errors="replace"):
        if '"put"' not in line: continue
        try: event = json.loads(line)
        except ValueError: continue
        if event["path"] in events and event["hlc"] > "1798341000000": events[event["path"]].append((event["hlc"], event["sha256"], event.get("base")))
blind = []
for path, row in sorted(report.items(), key=lambda item: -item[1][0]):
    chain, broken, ours = set(), None, False
    for hlc, sha, base in sorted(events[path]):
        origin = hlc.split("-", 2)[2]
        if origin == "g1-m10": chain.add(sha); ours = True; broken = None if base in chain or broken is None else broken
        elif ours and base in chain: chain.add(sha)
        elif ours and sha not in chain: broken = (datetime.datetime.fromtimestamp(int(hlc[:13]) / 1000).strftime("%H:%M"), origin, "no base" if base is None else "other base")
    if broken: blind.append(path); print(f"{row[0]}/{row[1]}", *broken, path[-100:])
json.dump(blind, open(B + "blind.json", "w"), ensure_ascii=False); print(len(blind), "of", len(report))
