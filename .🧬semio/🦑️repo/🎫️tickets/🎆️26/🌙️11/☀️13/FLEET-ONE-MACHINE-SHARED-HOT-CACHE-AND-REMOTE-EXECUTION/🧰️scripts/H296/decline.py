import sys,glob,os,time
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from ring import read
root="/Users/Shared/semio-store/v1/origins"
now=int(time.time()*1000)
win=int(sys.argv[1]) if len(sys.argv)>1 else 3600
out=[]
for o in sorted(os.listdir(root)):
    p=f"{root}/{o}/metrics/t2.ring"
    if not os.path.exists(p): continue
    ids,rows,bucket,head=read(p)
    tot={};loads=[];cores=None;busy=[]
    for s,sl in rows.items():
        if now-s>win*1000: continue
        for k,v in sl.items():
            if k.startswith("exec.decline.") or k.startswith("build.units.") or k in("exec.offload.out","exec.offload.in","exec.offload.fellback"): tot[k]=tot.get(k,0)+v[3]
        if "host.cpu.load" in sl: loads.append(sl["host.cpu.load"][4])
        if "host.cpu.busy" in sl: busy.append(sl["host.cpu.busy"][4])
        if "host.cpu.cores" in sl: cores=sl["host.cpu.cores"][4]
    out.append((o,cores,(sum(loads)/len(loads) if loads else None),(max(loads) if loads else None),(sum(busy)/len(busy) if busy else None),tot))
for o,c,l,m,b,t in out:
    print(o,"cores",c,"load avg",None if l is None else round(l,1),"max",None if m is None else round(m,1),"busy",None if b is None else round(b,2))
    print("   ",{k:int(v) for k,v in sorted(t.items())})
