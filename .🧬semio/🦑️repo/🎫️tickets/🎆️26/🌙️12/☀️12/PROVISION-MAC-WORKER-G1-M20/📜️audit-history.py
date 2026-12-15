"""🧭 For each path g1-m20 published, lists every journal event of all origins on that path, to tell whether the published base was the fleet head at that moment."""
import glob, json, sys
segment = sys.argv[1]
mine = [json.loads(line) for line in open(segment)]
paths = {e["path"] for e in mine}
history = {p: [] for p in paths}
for file in sorted(glob.glob("/Volumes/semio-store/v1/origins/*/segments/[0-9]*.jsonl")):
    for line in open(file, errors="replace"):
        if '"path"' not in line: continue
        try: e = json.loads(line)
        except ValueError: continue
        if e.get("path") in history: history[e["path"]].append(e)
for e in mine:
    events = sorted(history[e["path"]], key=lambda x: x["hlc"])
    before = [x for x in events if x["hlc"] < e["hlc"] and not x["hlc"].endswith("g1-m20")]
    after = [x for x in events if x["hlc"] > e["hlc"] and not x["hlc"].endswith("g1-m20")]
    head = before[-1] if before else None
    verdict = "new-path" if head is None else ("on-head" if head.get("sha256") == e.get("base") else "STALE-BASE")
    print(verdict, "head=%s/%s" % ((head or {}).get("hlc", "-")[:30], ((head or {}).get("sha256") or (head or {}).get("operation", "-"))[:8]), "base=%s" % (e.get("base") or "-")[:8], "later=%d" % len(after), e["path"][-60:])
