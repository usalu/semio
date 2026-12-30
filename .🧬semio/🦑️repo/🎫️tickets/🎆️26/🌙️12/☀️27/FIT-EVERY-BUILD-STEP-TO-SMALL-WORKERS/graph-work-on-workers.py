"""🕸️ Which workers work out graph slices themselves, from their own reports, once a minute: grant `graph-plan` and the captured helper processes. Reads only. Usage: graph-work-on-workers.py HH:MM <out.tsv>"""
import json, os, sys, time
B = "/Users/Shared/semio-store/v1/origins/"; out = open(sys.argv[2], "a"); seen = {}
def read(o, f):
    try: d = json.load(open(B + o + "/" + f)); return d if time.time() - d["atMs"] / 1000 < 150 else None
    except Exception: return None
while time.strftime("%H:%M") < sys.argv[1]:
    now = time.strftime("%H:%M:%S")
    for o in sorted(os.listdir(B)):
        g, m = read(o, "grants.json"), read(o, "memory.json")
        if not g or not m: continue
        p = [t for t in g["top"] if t["operation"] == "graph-plan"]; h = [(s["megabytes"], round(s["elapsedSeconds"]), round(s["cpuSeconds"])) for s in m["subjects"].get("top", []) if "captured-loaders" in s["owner"]]
        if p or h: print(now, o, sum(t.get("observedMegabytes") or 0 for t in p), max((t["ageSeconds"] for t in p), default=0), json.dumps(h), m["level"], m["host"]["availableMegabytes"], sep="\t", file=out, flush=True)
        k = bool(p)
        if k != seen.get(o, False): print(now, o, "BEGINS" if k else "ENDS", sep="\t", file=out, flush=True); seen[o] = k
    time.sleep(60)
