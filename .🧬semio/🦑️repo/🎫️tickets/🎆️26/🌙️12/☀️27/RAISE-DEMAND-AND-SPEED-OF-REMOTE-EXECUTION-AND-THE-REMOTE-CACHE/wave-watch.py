"""🌊️ Follows the shared graph wave of the fleet by reading only what every machine publishes about itself: the union of the owners named in `pool-published-<wave>-*.txt` (a name means computed OR accepted from the store, so it says what is there, never what was worked), what the pools computed (`published`) and accepted (`stored`) since the look before by their own counters, which begin at 0 with each start of a pool, so a restart makes the figure a lower bound, the machines at work, and whether named owners are done. Appends one line per look to `wave.jsonl`, and ends when two looks in a row are slower than the floor or nothing is left. Starts no program. Usage: python3 -I wave-watch.py <wave prefixes, comma separated, or new: every list written to within three hours> <floor per minute> <seconds between looks> <looks> [name…]"""
import glob,json,os,re,sys,time
W,F,S,N=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),int(sys.argv[4]);names=sys.argv[5:];B="/Users/Shared/semio-store/v1/origins/";L=os.path.expanduser("~/.local/share/semio/rce-logs/20261231/wave.jsonl")
def lists():
    return W.split(",") if W!="new" else sorted({os.path.basename(f).split("-")[2] for f in glob.glob(B+"g1-*/pool-published-*.txt") if os.path.exists(f) and time.time()-os.path.getmtime(f)<10800})
def look():
    per={};all_=set()
    for f in [f for w in lists() for f in glob.glob(B+f"g1-*/pool-published-{w}*.txt")]:
        try:s={x.strip() for x in open(f,encoding="utf8") if x.strip()}
        except OSError:continue
        m=f.split("/")[-2];per[m]=per.get(m,set())|s;all_|=s
    state={};total=0
    for m in sorted(x for x in os.listdir(B) if x.startswith("g1-")):
        try:d=json.load(open(B+m+"/pool.json"))
        except (OSError,ValueError):continue
        if time.time()-os.path.getmtime(B+m+"/pool.json")<300:total=d["units"] if d["units"]>total else total;state[m]=(d.get("children") or 0,d.get("ownersPerMinute") or 0,d["failed"],d["startedMs"],d["published"],d["stored"])
    global lines;lines={w:(sum(len([1 for x in open(f) if x.strip()]) for f in g),len({x.strip() for f in g for x in open(f) if x.strip()})) for w in lists() for g in [glob.glob(B+f"g1-*/pool-published-{w}*.txt")]}
    return time.time(),all_,{m:len(s) for m,s in per.items()},state,total
was=None;slow=0
for i in range(N):
    t,a,per,state,total=look();grown=lambda k:sum(x[k]-(was[3][m][k] if m in was[3] and was[3][m][3]==x[3] else 0) for m,x in state.items());made,kept=(None,None) if was is None else (grown(4),grown(5));pace=None if was is None else made/((t-was[0])/60)
    r={"at":time.strftime("%T",time.localtime(t)),"done":len(a),"of":total,"pace":None if pace is None else round(pace,1),"computed":made,"accepted":kept,"newNames":None if was is None else len(a)-len(was[1]),"own":round(sum(x[1] for x in state.values()),1),"machines":{m:{"done":per.get(m,0),"new":per.get(m,0)-(was[2].get(m,0) if was else per.get(m,0)),"children":c,"perMinute":p,"failed":f} for m,(c,p,f,*_) in state.items() if c or per.get(m)},"lines":lines,"named":{n:sorted(x for x in a if x.endswith(n))[:6] for n in names}}
    open(L,"a").write(json.dumps(r,ensure_ascii=False)+"\n");print(r["at"],"lists (lines, names)",lines,"|",r["done"],"of",total,"computed a minute",r["pace"],"| computed",made,"accepted",kept,"new names",r["newNames"],"|","own count",r["own"],"|"," ".join(f"{m[3:]}:{v['done']}(+{v['new']},{v['children']}c,{v['perMinute']}/min,f{v['failed']})" for m,v in r["machines"].items()),"|",{k:len(v) for k,v in r["named"].items()},flush=True);was=(t,a,per,state)
    slow=slow+1 if pace is not None and pace<F else 0
    if slow>=2:print("ATTENTION: slower than",F,"a minute in two looks");break
    if total and len(a)>=total:print("the wave is done");break
    if i<N-1:time.sleep(S)
