"""🕒️ Writes at every quarter of an hour what each machine lent, borrowed, was refused, compiled and restored, as a table that grows. Read only, apart from its two files. Usage, from the checkout root on the hub: python3 -I quarter-hours.py <folder> <hours>"""
import json,os,subprocess,sys,time
F,end=sys.argv[1]+"/quarter-hours",time.time()+float(sys.argv[2])*3600;H=os.path.dirname(os.path.abspath(__file__));Q=900
def snap(a,b):
    r=subprocess.run([os.path.expanduser("~/.local/bin/bun"),H+"/quarter-snapshot.ts",str(int(a*1000)),str(int(b*1000))],capture_output=True,text=True,timeout=120,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
    return json.loads(r.stdout.strip().split("\n")[-1])
last=snap(time.time()-60,time.time());began=time.time()
if not os.path.exists(F+".md"):open(F+".md","w").write("# Lending per quarter of an hour\n\nin/out/refused: from the scheduler's lasting counters. compiled/restored: what the machine's own unit cache did; restored = from the fleet's cache + from its own. The first row is a part of a quarter.\n\n| from | to | machine | taken in | given out | refused | compiled itself | restored | why refused |\n|---|---|---|---|---|---|---|---|---|\n")
while time.time()<end:
    time.sleep(Q-time.time()%Q+2);now=time.time()
    try:s=snap(began,now)
    except (subprocess.TimeoutExpired,ValueError,IndexError):continue
    s["since"]=began;open(F+".jsonl","a").write(json.dumps(s,ensure_ascii=False)+"\n");rows=[]
    for m,x in s["machines"].items():
        y=last["machines"].get(m,{});d={k:x.get(k,0)-y.get(k,0) for k in("in","out","refused")}
        if any(d.values()) or x.get("compiled") or x.get("restoredFleet"):
            why=json.dumps(x.get("why") or "",ensure_ascii=False) if d["refused"] else ""
            rows.append(f'| {time.strftime("%H:%M",time.localtime(began))} | {time.strftime("%H:%M",time.localtime(now))} | {m} | {d["in"]} | {d["out"]} | {d["refused"]} | {x.get("compiled",0)} | {x.get("restoredFleet",0)} + {x.get("restoredHere",0)} | {why[:200].replace("|","/")} |')
    open(F+".md","a").write("\n".join(rows)+"\n" if rows else "");last,began=s,now
