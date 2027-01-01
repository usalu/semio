"""🔔️ Rings when one of the 35 norm files that git deleted on 30 December (3647b391ae9) and that still lie on g1-m01 and g1-m07 appears in a journal or on live. Reads only what was added to the journals since its start. Usage, from the checkout root: python3 -I leftover-bell.py [hours, 12]"""
import glob,os,sys,time
D=os.path.dirname(os.path.abspath(__file__));P=[l.strip("\n") for l in open(D+"/🗑️generated/norm-leftovers.txt",encoding="utf8") if l.strip()];N=[f'"path":"{p}"'.encode() for p in P];G="/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl";at={f:os.path.getsize(f) for f in glob.glob(G)};end=time.time()+3600*float(sys.argv[1] if len(sys.argv)>1 else 12);print(time.strftime("%T"),len(P),"paths watched",flush=True)
while time.time()<end:
    time.sleep(120);hit=[p for p in P if os.path.exists(p)]
    for f in glob.glob(G):
        try:n=os.path.getsize(f)
        except OSError:continue
        if n>at.get(f,0):
            with open(f,"rb") as h:h.seek(max(0,at.get(f,0)-4096));b=h.read()
            at[f]=n;hit+=[f.split("/")[-3]+" "+p for p,x in zip(P,N) if x in b]
    if hit:print(time.strftime("%T"),"RINGS",*hit[:40],sep="\n  ");sys.exit(1)
