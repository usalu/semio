"""Who takes Cargo work now and what holds the memory: one row per worker from the published records and the scheduler's own list. Usage: worker-table.py [title]. Appends to worker-table.md. Reads only."""
import json,os,subprocess,sys,time,urllib.request
O="/Users/Shared/semio-store/v1/origins/";N=time.time()*1000
def used(m):
    q=rec(m,"grants.json");return f"{q.get('bookedMegabytes')}, {sum(x.get('observedMegabytes') or 0 for x in q.get('top',[]))}" if q else "?"
def load(m):
    q=rec(m,"host.json");c=q.get("cpu") or {};return f"{q.get('load') or c.get('load') or c.get('load1')}, {q.get('cores') or c.get('cores')}"
def rec(m,f):
    try: return json.load(open(O+m+"/"+f,encoding="utf-8"))
    except Exception: return {}
o=subprocess.run(["repo","remote-execution","status","--language=en"],capture_output=True,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"},timeout=120).stdout.decode();i=o.find('{')
s=json.JSONDecoder().raw_decode(o[i:])[0] if i>=0 else {};s=s.get("data",s);W={w["origin"]:w for w in ((s.get("server") or {}).get("workers") or [])}
R=["| Machine | Takes jobs | Why not / withheld | Free MB | Pressure | Guard level, hold | Load, cores | Booked MB | Booked, used of it MB | Replica service MB | All standing services MB | AI servers (count, MB) | Largest other |","|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
for m in sorted(set(W)|{x for x in os.listdir(O) if x.startswith("g1-")}):
    g=rec(m,"memory.json");old=not g or N-g["atMs"]>6e5
    if old and m not in W: continue
    r=rec(m,"ready.json");d=r.get("degraded") or {};w=W.get(m);T=(g.get("tree") or []) if not old else []
    pick=lambda k:[x["megabytes"] for x in T if k in x["command"]]
    boot=sum(x["megabytes"] for x in g.get("others",[]) if "boot.sh" in x["command"] or "SemioFleetHost" in x["command"]) if not old else "?"
    q=[(x["megabytes"],x.get("owner") or x.get("command")) for x in g.get("others",[])+(g.get("subjects") or {}).get("top",[]) if "boot.sh" not in (x.get("command") or "") and "SemioFleetHost" not in (x.get("command") or "")] if not old else [];b=max(q,default=(0,"?"),key=lambda x:x[0])
    why=[] if w else ["not connected"]
    if w and w.get("draining"): why.append("draining"+({"g1-m11":" (our mark until 15:36: far behind, results unreliable)"}.get(m,"")))
    if w and not w.get("headroom"): why.append("no headroom")
    if d.get("capabilitiesWithheld"): why.append("withholds "+", ".join(d["capabilitiesWithheld"]))
    R.append("| "+" | ".join(map(str,[m,"yes" if not why else "no","; ".join(why) or "-",g["host"]["availableMegabytes"] if not old else "record old",g["host"]["pressure"] if not old else "?",f"{g.get('level')}, {g.get('hold')}" if not old else "?",load(m),g["grants"]["megabytes"] if not old else "?",used(m),sum(pick("replica run")) if not old else "?",boot,f"{len(pick('mcp'))}, {sum(pick('mcp'))}",f"{b[0]} {b[1][-48:]}".replace("|","/")]))+" |")
t="## "+time.strftime("%d. %H:%M ")+(sys.argv[1] if len(sys.argv)>1 else "")+f"\n\nScheduler answered: {bool(W)}\n\n"+"\n".join(R)+"\n\n"
open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"worker-table.md"),"a",encoding="utf-8").write(t);print(t)
