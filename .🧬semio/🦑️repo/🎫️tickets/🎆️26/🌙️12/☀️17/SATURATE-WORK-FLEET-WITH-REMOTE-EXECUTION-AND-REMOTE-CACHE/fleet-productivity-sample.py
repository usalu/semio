import json, subprocess, sys, time
out, interval, count = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
def ask(*args):
    r = subprocess.run(["repo", "fleet", "status", "--json", "--language=en", *args], capture_output=True, text=True, timeout=120)
    return json.loads(r.stdout)
for i in range(count):
    row = {"at": time.strftime("%Y-%m-%dT%H:%M:%S")}
    try:
        h = ask("--section=hosts")
        t = h["totals"]
        ex = [w for w in h["workers"] if w.get("execution") and w["state"] != "offline"]
        row.update(execution=t["execution"], cores=t["cores"], workers=t["workers"], watts=t["power"]["totalWatts"],
                   refusing=[w["origin"] for w in ex if w["execution"]["state"] == "refusing"],
                   lowDisk=[w["origin"] for w in h["workers"] if w["state"] != "offline" and (w["diskFreeBytes"] or 1 << 60) < 24 << 30],
                   hubLoad=next(w["load"] for w in h["workers"] if w["origin"] == "g1-server"))
        s = ask()
        row.update(readiness=s["workers"]["counts"], rates=s["rates"]["fleet"], offload={k: s["offload"][k] for k in ("out", "fellBack", "refused", "lost")})
    except Exception as e:
        row["error"] = repr(e)[:300]
    with open(out, "a") as f:
        f.write(json.dumps(row) + "\n")
    if i + 1 < count:
        time.sleep(interval)
