"""📏️ One line of fleet figures (cache, units, offload, workers, disk) from `repo fleet status` and `repo remote-execution status`, appended to a table; -1 is a figure the status did not answer. Usage from the checkout root: python3 -I fleet-figures.py <table.tsv>"""
import json,subprocess,sys,time
def ask(needed,*words):
    for _ in range(8):
        text=subprocess.run(["repo",*words,"--language=en"],capture_output=True,text=True,timeout=180).stdout
        answer=json.loads(text[text.index("{"):]) if "{" in text else {}
        if all(answer.get(key) for key in needed):return answer
        time.sleep(5)
    raise SystemExit(f"{' '.join(words)}: no answer with {', '.join(needed)} in 8 tries")
fleet,execution=ask(("workers","rates","summary"),"fleet","status","--json"),ask(("server",),"remote-execution","status")
rates=(fleet["rates"] or {}).get("fleet") or {}
hour=lambda name:(rates.get(name) or [0,0,0])[1] if rates else -1
workers,rows,server=fleet["workers"],fleet["workers"]["rows"],execution["server"]
live=[row for row in rows if row["liveness"] in("ready","working","idle")]
hit,miss=hour("cache.remote.ac.hit"),hour("cache.remote.ac.miss")
figures={"time":time.strftime("%Y-%m-%d %H:%M"),"ready":workers["counts"]["ready"],"registered":len(server["workers"]),"draining":sum(w["draining"] for w in server["workers"]),"headroom":sum(w["headroom"] for w in server["workers"]),"running":sum(w["running"] for w in server["workers"]),"queued":server["counters"]["queued"],"completed":server["counters"]["completed"],"scheduler-since":server["startedAt"][11:19],"cache-hit-percent":round(100*hit/max(1,hit+miss)) if rates else -1,"cache-refused-hour":hour("cache.remote.refused"),"compiled-hour":hour("build.units.compiled"),"stored-hour":hour("build.units.stored"),"no-idle-machine-hour":hour("exec.decline.no-idle-machine"),"exec-refused-hour":hour("exec.refused"),"disk-below-12GiB":sum((r["diskFreeBytes"] or 1<<60)<12<<30 for r in live),"alerts":fleet["summary"]["alerts"]}
path=sys.argv[1]
try:new=not open(path).read(1)
except FileNotFoundError:new=True
with open(path,"a") as table:
    if new:table.write("\t".join(figures)+"\n")
    table.write("\t".join(map(str,figures.values()))+"\n")
print(json.dumps(figures))
