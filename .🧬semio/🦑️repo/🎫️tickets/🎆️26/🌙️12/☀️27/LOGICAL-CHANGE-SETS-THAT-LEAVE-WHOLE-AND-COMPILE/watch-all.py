"""👁️ Passes on, one line per source and look, what is new in the watchers of this ticket: gaps on live, overwritten texts, what relief.py cannot land; says when a watcher has ended. FALSE: two calls that the names check mistakes for functions of the same name in 🖱️ui's copy module; plugins mean the builders, read 31 December 2026. Usage: python3 -u -I watch-all.py (from this folder)"""
import os,time,subprocess
F={"🗑️generated/gaps-watch.out":(" GAP "," CLOSED ","Error"),"names-watch.jsonl":('"broken"',),"overwrite-bell.log":("OVERWRITTEN","Traceback","Error"),"relief-told.jsonl":("{",),"relief.log":("ENDED","FAILED","NOT STARTED","FOR THE","queues after"," landed")}
FALSE=("ui::field (1 arguments, takes 7)","ui::progress (2 arguments, takes 1)")
at={f:os.path.getsize(f) if os.path.exists(f) else 0 for f in F};told={}
while True:
    open("relief-present.txt","a").close();os.utime("relief-present.txt")
    for f,w in F.items():
        try:n=os.path.getsize(f)
        except OSError:continue
        if n<at[f]:at[f]=0
        if n>at[f]:
            with open(f,"rb") as h:h.seek(at[f]);b=h.read(n-at[f])
            k=b.rfind(b"\n")+1;at[f]+=k;L=[l for l in b[:k].decode("utf8","replace").split("\n") if any(x in l for x in w) and not any(x in l for x in FALSE)]
            if L:print(f"{f}: {len(L)} new | "+" || ".join(l[:90]+" … "+l[-170:] if len(l)>270 else l for l in L[:6]),flush=True)
    P=subprocess.run(["ps","-axo","command"],capture_output=True,text=True,errors="replace").stdout
    for p in("gaps-watch.sh","names-watch.py","overwrite-bell.py --watch"):
        if p not in P and p not in told:told[p]=1;print(p,"ENDED",flush=True)
    time.sleep(10)
