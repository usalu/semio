"""💽️ The free disk of every machine from the minute rings in the store, its steps from the scheduler's counters file, and the drain marks. Read only. Without arguments one table; with <minutes> it looks every minute and ends as soon as a machine without a mark falls below 12 GiB, a marked one has stayed above 25 GiB for an hour, or one machine takes more than 65 % of all steps of ten minutes. Usage, from the checkout root: python3 -I watch-disks.py [minutes]"""
import importlib.util,json,os,sys,time
spec=importlib.util.spec_from_file_location("m",".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/metrics-history.py");m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
given=lambda:{k[8:]:v.get("offloadedIn",0) for k,v in json.load(open(".cache/f/sidecars/build-scheduler.counters.json"))["groups"].items() if k.startswith("offload.")}
marks=lambda:{r["origin"]:r["untilMs"]/1000 for r in json.load(open(".cache/f/sidecars/build-scheduler.drain.json"))["rows"] if r["untilMs"]/1000>time.time()}
def disks():
    out={}
    for o in sorted(x for x in os.listdir(m.O) if x.startswith("g1-")):
        try:r=m.rows(o,"t2")
        except Exception:continue
        k=[t for t in sorted(r) if "host.disk.free" in r[t] and t/1000>time.time()-3900]
        if k and k[-1]/1000>time.time()-600:out[o]=[r[t]["host.disk.free"][3]/2**30 for t in k]
    return out
def table():
    d,g=marks(),given();print(time.strftime("%H:%M:%S"),"machine: free now (an hour ago), lowest");
    for o,v in sorted(disks().items(),key=lambda x:x[1][-1]):print(f"  {o:10} {v[-1]:6.1f} ({v[0]:.1f}) {min(v):6.1f}","MARK until "+time.strftime("%H:%M",time.localtime(d[o])) if o in d else "")
if len(sys.argv)<2:table();sys.exit()
end=time.time()+60*float(sys.argv[1]);old=[(time.time(),given())]
while time.time()<end:
    time.sleep(60);d=marks();now=given();old.append((time.time(),now));old=[x for x in old if x[0]>time.time()-660];why=[]
    for o,v in disks().items():
        if o not in d and v[-1]<12:why.append(f"{o} at {v[-1]:.1f} GiB without a mark")
        if o in d and o!="g1-m14" and o!="g1-m11" and len(v)>50 and min(v)>25:why.append(f"{o} above 25 GiB for an hour, mark can go")
    diff={k:v-old[0][1].get(k,0) for k,v in now.items()};total=sum(diff.values());top=max(diff,key=diff.get)
    if len(old)>9 and total>100 and diff[top]>total*0.65:why.append(f"{top} took {diff[top]} of {total} steps in ten minutes")
    if why:print("\n".join(why));table();sys.exit()
print("nothing to report");table()
