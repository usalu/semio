import json,glob,os,sys,time,subprocess
S="/Users/Shared/semio-store/v1/origins"
origins=sys.argv[1].split(","); rounds=int(sys.argv[2]); gap=int(sys.argv[3])
D="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS"
mark={}
for o in origins:
    s=sorted(glob.glob(f"{S}/{o}/segments/*.jsonl"))[-1]; mark[o]=(s,os.path.getsize(s))
cut=time.time()-3*86400
for r in range(rounds):
    time.sleep(gap)
    for o in origins:
        segs=sorted(glob.glob(f"{S}/{o}/segments/*.jsonl")); new=[]
        for s in segs:
            if s<mark[o][0]: continue
            start=mark[o][1] if s==mark[o][0] else 0
            data=open(s,"rb").read()[start:]
            for l in data.splitlines():
                if l.strip():
                    try: new.append(json.loads(l))
                    except: pass
            mark[o]=(s,start+len(data))
        work=[e for e in new if not e["path"].startswith(".git/")]
        stat=f"{time.strftime('%H:%M:%S')} {o} new={len(new)} nongit={len(work)}"
        bad=[]
        if work:
            mine={}
            for e in work: mine[e["path"]]=e
            paths=set(mine); last={}
            for oo in os.listdir(S):
                if oo==o: continue
                for g in glob.glob(f"{S}/{oo}/segments/*.jsonl"):
                    if os.stat(g).st_mtime<cut: continue
                    for l in open(g,"rb"):
                        if not any(p.encode() in l for p in list(paths)[:1]) and False: continue
                        try: e=json.loads(l)
                        except: continue
                        p=e.get("path")
                        if p in paths and (p not in last or e["hlc"]>last[p]["hlc"]): last[p]=e
            for p,m in mine.items():
                h=last.get(p)
                if m["operation"]!="put" or (h and (h["operation"]!="put" or h["sha256"]!=m["sha256"])): bad.append(p)
            stat+=f" differs-or-delete={len(bad)}"
        print(stat,flush=True)
        if bad:
            print("RETIRING",o,bad[:5],flush=True)
            subprocess.run(["bun",f"{D}/sw-retire.ts",o],cwd=D)
            origins=[x for x in origins if x!=o]
