"""🏃️ Judges a fixed, mixed set of workspace crate targets on live with one parser, without reading or writing any cache.
Usage: python3 -I rn2-run.py <rust-names|rust-names-2> <name of the result in the generated folder> [targets per area] [shift of the pick, 0 to 1] [one area]"""
import collections,cProfile,importlib.util as iu,json,os,pstats,sys,time
sys.dont_write_bytecode=True
C=os.path.dirname(os.path.abspath(__file__));z=iu.spec_from_file_location("rn",f"{C}/{sys.argv[1]}.py");rs=iu.module_from_spec(z);z.loader.exec_module(rs)
quota=int(sys.argv[3]) if len(sys.argv)>3 else 60;wall=time.time();cpu=time.process_time();w=rs.World();manifests=w.all_manifests();areas={}
shift=float(sys.argv[4]) if len(sys.argv)>4 else 0
for a in sys.argv[5:] or("🧰️framework","✏️s","🌎️hub"):
    all_=[(q,k,r) for q in manifests if q.startswith(a+"/") for k,r in w.roots(q)]
    step=max(1,len(all_)/quota);areas[a]=(len(all_),[all_[int((i+shift)*step)] for i in range(min(quota,len(all_)))])
profile=cProfile.Profile() if os.environ.get("RN2_PROFILE") else None
if profile:profile.enable()
found={};done=[];files=set()
for a,(total,picked) in areas.items():
    print(a,len(picked),"of",total,flush=True)
    for q,k,r in picked:
        start=time.process_time();c=w.crate(q,k,r);out=w.judge(c);files|=c["files"]
        for key,note in out.items():found.setdefault(key,[note,q,k,r])
        done.append((a,q,k,r,len(c["files"]),len(out),round(time.process_time()-start,2)))
        print(f"  {len(done)} {done[-1][6]} s {len(c['files'])} files {len(out)} findings {q[-90:]} {k}",flush=True)
if profile:profile.disable();pstats.Stats(profile).sort_stats("cumulative").print_stats(25)
result=dict(targets=done,files=len(files),cpu=time.process_time()-cpu,wall=time.time()-wall,found=[[list(k),v] for k,v in sorted(found.items())],skipped={k:len(v) for k,v in w.skipped.items()},examples={k:[[x[0],"::".join(x[1])] for x in sorted(v)[:12]] for k,v in w.skipped.items()})
os.makedirs(C+"/🗑️generated",exist_ok=True);json.dump(result,open(f"{C}/🗑️generated/rn2-{sys.argv[2]}.json","w"),ensure_ascii=False)
print(len(done),"targets",len(files),"files",len(found),"findings",round(result["cpu"]),"s cpu",round(result["wall"]),"s wall")
