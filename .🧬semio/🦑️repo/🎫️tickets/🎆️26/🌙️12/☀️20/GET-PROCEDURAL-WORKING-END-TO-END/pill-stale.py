"""🥀️ Per recording: drawn by pixels, lost ticks, each stale/busy refusal with the flowEval/toolRun commands sent in the 600 ms before it and after it, the retries logged, the final pill text and what "Evaluate again" did: `pill-stale.py <recording without extension>...`."""
import json, subprocess, sys

for path in sys.argv[1:]:
    verdict = json.loads(open(path + ".jsonl").readline())
    rows = [json.loads(line) for line in open(path + ".rows.jsonl") if line.strip()]
    sent = [(r["t"], r["command"]["action"], (r["command"]["window"] or "?").replace("generation2d-", "")) for r in rows if r.get("direction") == "out" and r.get("command") and r["command"].get("action")]
    pills = [json.loads(line) for line in open(path + ".jsonl")][1:]
    final = [p for p in pills if p.get("type") == "pill"]
    print(path.rsplit("/", 1)[-1], subprocess.run([sys.executable, "-I", "pill-drawn.py", path], capture_output=True, text=True).stdout.split(" ", 1)[1].strip(), "lost", sum(n["action"] == "flowEvalTick" for n in verdict.get("neverSent", [])), "pill", final[-1].get("pill") if final else None, "again", verdict.get("again"), "nodes", [x.get("nodes") for x in (final[-1].get("statuses") or []) if x] if final else None)
    import os, re
    whole = open(path + ".jsonl").read()
    why = json.load(open(path + ".why.json")) if os.path.exists(path + ".why.json") else {"messages": []}
    print("    flowEvalCancel", sum(m["word"] == "flowEvalCancel" and m["direction"] == "out" for m in why["messages"]), "extension refusals", sorted(set(re.findall(r"extension failed to load or run \([a-z-]+\)|extension fault [^\"]{0,90}", whole)))[:3], "release->first change", verdict.get("firstChangeAfter"), "release->drawing", verdict.get("drawnAfter"))
    for refusal in verdict.get("rejections", []):
        t = refusal["t"]
        print("   ", refusal["says"], t, "before", [(a, w, t - at) for at, a, w in sent if t - 600 <= at <= t], "after", [(a, w, at - t) for at, a, w in sent if t < at <= t + 600])
    for line in pills:
        if line.get("type") == "console" and any(word in line["text"] for word in ("retr", "scheduled dispatch", "discarded")):
            print("    console", line["text"][:160])
