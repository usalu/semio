import json, sys
rows = [json.loads(l) for l in open(sys.argv[1]) if l.startswith("{")]
pts = [(r["phase"]["done"], r["afterHeap"]) for r in rows if r.get("afterHeap") and r.get("phase")]
pts = sorted(set(pts))
if len(pts) < 2: print("no curve points"); sys.exit(1)
n = len(pts); mx = sum(p[0] for p in pts) / n; my = sum(p[1] for p in pts) / n
den = sum((p[0] - mx) ** 2 for p in pts)
slope = sum((p[0] - mx) * (p[1] - my) for p in pts) / den if den else 0
print(json.dumps({"points": n, "firstDone": pts[0][0], "lastDone": pts[-1][0], "firstMb": pts[0][1], "lastMb": pts[-1][1], "slopeMbPerOwner": round(slope, 4)}))
