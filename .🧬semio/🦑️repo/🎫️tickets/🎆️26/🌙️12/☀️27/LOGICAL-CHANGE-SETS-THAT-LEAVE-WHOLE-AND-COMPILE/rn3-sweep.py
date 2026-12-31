"""🧹️ Judges the same mixed set of targets as the five rn2-run.py picks of the first false-alarm count, with rust-names-2.py in child processes, and prints every mention found.
Usage: python3 -I rn3-sweep.py"""
import importlib.util as iu,json,os,sys,time
sys.dont_write_bytecode=True
C=os.path.dirname(os.path.abspath(__file__));z=iu.spec_from_file_location("rn",C+"/rust-names-2.py");rs=iu.module_from_spec(z);z.loader.exec_module(rs)
start=time.time();w=rs.World();manifests=w.all_manifests();every={a:[(q,k,r) for q in manifests if q.startswith(a+"/") for k,r in w.roots(q)] for a in("🧰️framework","✏️s","🌎️hub")}
def pick(area,quota,shift):
    """🎲️ Evenly spread targets of one area."""
    all_=every[area];step=max(1,len(all_)/quota);return[all_[int((i+shift)*step)] for i in range(min(quota,len(all_)))]
targets=[]
for quota,shift in((70,0),(15,0.5)):
    for a in every:targets+=pick(a,quota,shift)
for a,quota in zip(every,(150,150,120)):targets+=pick(a,quota,0.3)
targets=sorted(set(targets));print(len(targets),"distinct targets",flush=True)
out,skipped,peak=rs.spread("rust-names-2",{},targets,size=80,progress=True);found={}
for k,v,t in out:found.setdefault(k,v)
os.makedirs(C+"/🗑️generated",exist_ok=True);json.dump([[list(k),v] for k,v in sorted(found.items())],open(C+"/🗑️generated/rn3-sweep.json","w"),ensure_ascii=False)
mentions={k:v for k,v in found.items() if "mention " in v}
for k,v in sorted(mentions.items()):print(f"+ {k[1]}\n    importer {k[0]}\n    target   {k[2]}\n    {v}")
print(len(targets),"targets",len(found),"findings",len(mentions),"mentions;",round(time.time()-start),"s wall; largest child",peak>>20,"MB; skipped",sorted(skipped.items(),key=lambda x:-x[1])[:8])
