"""🌊️ Rings when a Mac suddenly enters a stuck backlog: at least 100 new journal rows within three minutes from one of the named Macs (git's own files left out). Reads only what is added to their journals, every 20 seconds, on the hub. RING, then the end. Usage: burst-bell.py <hours> <log> <g1-m07> …"""
import glob,json,os,sys,time
S="/Users/Shared/semio-store/v1/origins/";M=sys.argv[3:];end=time.time()+float(sys.argv[1])*3600;at={f:os.path.getsize(f) for m in M for f in glob.glob(S+m+"/segments/*.jsonl")};L={m:[] for m in M}
def say(*x):
    with open(sys.argv[2],"a") as h:print(time.strftime("%d. %T"),*x,file=h)
    print(time.strftime("%d. %T"),*x,flush=True)
say("watching",*M)
while time.time()<end:
    time.sleep(20)
    for m in M:
        n=new=0
        for f in glob.glob(S+m+"/segments/*.jsonl"):
            if os.path.basename(f).startswith(".") or os.path.getsize(f)<=at.get(f,0):continue
            with open(f,"rb") as h:h.seek(at.get(f,0));d=h.read()
            e=d.rfind(b"\n")+1;at[f]=at.get(f,0)+e
            for l in d[:e].split(b"\n"):
                try:x=json.loads(l)
                except ValueError:continue
                if "path" in x and not x["path"].startswith(".git/"):n+=1;new+=x.get("base") is None
        L[m]=[x for x in L[m] if time.time()-x[0]<180]+([(time.time(),n,new)] if n else []);t=sum(x[1] for x in L[m])
        if t>=100:say("RING",m,t,"rows in three minutes,",sum(x[2] for x in L[m]),"without a base");sys.exit(0)
