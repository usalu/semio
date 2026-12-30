"""🕳️ Per recording: drawn, seconds, ticks the guest asked for and the page never sent (from the verdict), and busy/stale refusals: `pill-lost.py <recording without extension>...`."""
import json, sys, collections

for path in sys.argv[1:]:
    verdict = json.loads(open(path + ".jsonl").readline())
    lost = [n for n in verdict.get("neverSent", []) if n["action"] == "flowEvalTick"]
    other = collections.Counter(n["action"] for n in verdict.get("neverSent", []) if n["action"] != "flowEvalTick")
    print(path.rsplit("/", 1)[-1], "drew" if verdict.get("drewAfterDrag") else "FAILED", "lost ticks", len(lost), [(n["window"], n["t"]) for n in lost], "other never-sent", dict(other), "refusals", [r["says"] for r in verdict.get("rejections", [])], "value", verdict.get("value"), "drawnAfter", verdict.get("drawnAfter"))
