"""📮️ How many new files lie unsent on each running Mac: looks only into the folders below ✏️s, 🧰️framework and 🌎️hub from which that Mac has sent something in the last days, and into folders beside them that live does not have; counts files that are neither on live nor in any journal and older than ten minutes. So a LOWER bound: a folder nothing was sent from is not seen. Names and times only, no contents. Writes 🗑️generated/new-files-left-behind.json. With --all also every other tracked place, tickets included (writes …-all.json). Usage, from the checkout root: python3 -I new-files-left-behind.py [days, 3] [Mac…] [--all]"""
import sys;"--old" in sys.argv and (sys.argv.remove("--old") or True) or sys.exit("STOPS: this older program does not say when a Mac gives no real answer (too large, left for the next call, no answer). Move it to ask_mac.py first, or run it with --old and read its numbers as at least.")
import collections,glob,json,os,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__));ALL="--all" in sys.argv;sys.argv=[a for a in sys.argv if a!="--all"];days=float(sys.argv[1]) if len(sys.argv)>1 else 3;M=sys.argv[2:] or ["m01","m07","m10","m14","m15","m16","m18","m21"];top=("✏️s/","🧰️framework/","🌎️hub/");dirs=collections.defaultdict(set);known=set();now=time.time()
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    o=f.split("/")[-3][3:]
    for l in open(f,encoding="utf8",errors="replace"):
        try:r=json.loads(l)
        except ValueError:continue
        p=r.get("path","")
        if ALL or p.startswith(top):
            known.add(p)
            if o in M and r["operation"]=="put" and now-int(r["hlc"].split("-")[0])/1000<days*86400:dirs[o].add(os.path.dirname(p))
skip=("node_modules","target","dist","__pycache__","🗑️generated",".cache");out={}
for m in M:
    todo=sorted(dirs[m]);seen=set(todo);new=[];asked=silent=0
    while todo and asked<(6000 if ALL else 1500):
        part,todo=todo[:60],todo[60:];asked+=len(part)
        try:rows=json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":part},ensure_ascii=False)],capture_output=True,text=True,timeout=40).stdout)["result"]["rows"]
        except Exception:silent+=len(part);continue
        for w in rows:
            for e in w.get("entries",[]):
                p=(w["dir"]+"/" if w["dir"] else "")+e[0]
                if os.path.lexists(p) or e[0] in skip or e[0].endswith((".tmp",".DS_Store")):continue
                if e[1]=="d":
                    if p not in seen:seen.add(p);todo.append(p)
                elif p not in known and now-e[3]/1000>600:new.append((time.strftime("%d %b %H:%M",time.localtime(e[3]/1000)),e[2],p))
        time.sleep(.3)
    out[m]=sorted(new,key=lambda x:x[2]);t=collections.Counter("/".join(p.split("/")[:3]) for _,_,p in new);print(m,"new and unsent:",len(new),"| manifests",sum(p.endswith("Cargo.toml") for _,_,p in new),"| folders looked at",asked,"no answer",silent,"not looked at",len(todo),"|",dict(t.most_common(5)),flush=True)
json.dump(out,open(D+"/🗑️generated/new-files-left-behind"+("-all" if ALL else "")+".json","w",encoding="utf8"),ensure_ascii=False,indent=0);print(time.strftime("%T"))
