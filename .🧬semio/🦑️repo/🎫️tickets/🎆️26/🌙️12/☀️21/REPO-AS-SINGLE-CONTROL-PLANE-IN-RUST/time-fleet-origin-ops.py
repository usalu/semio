import os,time,concurrent.futures as cf
B="/Volumes/semio-store/v1/origins"
def t(f):
    a=time.time()
    try: f()
    except OSError: pass
    return (time.time()-a)*1000
tot={}
for n in sorted(os.listdir(B)):
    p=f"{B}/{n}/ready.json"
    r={"stat":t(lambda:os.stat(p))}
    h={}
    def op():
        h["fd"]=os.open(p,os.O_RDONLY)
    r["open"]=t(op)
    if "fd" in h:
        r["fstat"]=t(lambda:os.fstat(h["fd"])); r["read"]=t(lambda:os.read(h["fd"],1<<18)); r["close"]=t(lambda:os.close(h["fd"]))
    for f in ["pool.json","attest.json","head.json"]:
        r[f]=t(lambda:os.stat(f"{B}/{n}/{f}"))
    for k,v in r.items(): tot.setdefault(k,[]).append(v)
    print(n,f"sum={sum(r.values()):.0f}ms",{k:round(v) for k,v in r.items()})
for k,v in tot.items(): print(k,"median",round(sorted(v)[len(v)//2]),"max",round(max(v)),"total",round(sum(v)))
