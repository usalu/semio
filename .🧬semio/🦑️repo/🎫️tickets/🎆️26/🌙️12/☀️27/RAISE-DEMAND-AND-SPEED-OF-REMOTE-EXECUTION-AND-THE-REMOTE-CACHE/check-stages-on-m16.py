"""🔬️ One type check of one or more stages together on g1-m16, in the line of `m16_line.py`, from 22:00 (at once with M16_FIRST=1, only on the word of the main session); nothing runs beside it. The stages must not share a file. It books 5,632 MB, waits for that room, and prints the exit code and the end of the output (6,000 characters: when they are full, check fewer stages at once).
Usage, on the hub, from the checkout root: python3 -I check-stages-on-m16.py <name> <stage folder...> [--also <live file...>]"""
import hashlib,json,os,re,shutil,signal,subprocess,sys,time
HOME=os.path.expanduser("~/");HERE=os.path.dirname(os.path.abspath(__file__))+"/";BASE=HOME+".local/share/semio/";D=BASE+"rce-logs/on-m16/";B="/Users/Shared/semio-store/v1/origins/g1-m16/";LOCK=HERE+"../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh"
say=lambda *w:print(time.strftime("%H:%M:%S"),*w,flush=True)
if sys.argv[1:2]==["--join"]:
    target,*stages=sys.argv[2:];shutil.rmtree(target,ignore_errors=True);bases={};deletes=[]
    for s in stages:
        d=json.load(open(s+"/stage.json"))
        for p,h in d["bases"].items():
            if p in bases:sys.exit(f"two stages change {p}")
            bases[p]=h
        deletes+=d.get("deletes",[])
        for part in("base","tree"):
            if os.path.isdir(s+"/"+part):shutil.copytree(s+"/"+part,target+"/"+part,dirs_exist_ok=True,symlinks=True)
    json.dump({"version":1,"id":os.path.basename(target),"lane":"agent","title":"joined for one type check, never to land","bases":bases,"deletes":deletes},open(target+"/stage.json","w"),ensure_ascii=False,indent=1);sys.exit(0)
words=sys.argv[2:];cut=words.index("--also") if "--also" in words else len(words);also=words[cut+1:];name=sys.argv[1];stages=[os.path.abspath(os.path.expanduser(s)) for s in words[:cut]];target=BASE+"zz-check-"+re.sub(r"[^A-Za-z0-9-]","",name)
os.environ.update(SEMIO_REPO_SELF_REINSTALL="off",BUN_RUNTIME_TRANSPILER_CACHE_PATH="0",OFFER_MEGABYTES="5632");os.makedirs(D,exist_ok=True)
def st():
    h=json.load(open(B+"memory.json"))["host"];g=json.load(open(B+"grants.json"));top=g["top"]
    return h["availableMegabytes"]-2457-sum(max(0,x["bookedMegabytes"]-(x["observedMegabytes"] or 0)) for x in top)-max(0,g["bookedMegabytes"]-sum(x["bookedMegabytes"] for x in top)),h["swapUsedMegabytes"],round(h["swapVolumeFreeMegabytes"]/1024,2)
sys.path.insert(0,HERE);from m16_alone import Alone;from m16_line import Line;quiet=Alone(say);line=Line(5632,say,None if os.environ.get("M16_FIRST") else 22);entered=False
def ended(n,_):raise SystemExit(f"signal {n}")
for n in(signal.SIGTERM,signal.SIGHUP):signal.signal(n,ended)
try:
    line.__enter__();end=time.time()+1800
    entered=True;quiet.__enter__()
    while True:
        room,swap,disk=st()
        if room>=5632 and disk>9:break
        if time.time()>end:sys.exit(f"no room of 5,632 MB in 30 minutes: {st()}")
        time.sleep(5)
    r=subprocess.run(["sh",LOCK,"python3","-I",os.path.abspath(__file__),"--join",target,*stages],capture_output=True,text=True)
    if r.returncode:sys.exit((r.stdout+r.stderr).strip()[-600:])
    bases=json.load(open(target+"/stage.json"))["bases"];off=[p for p,h in bases.items() if (hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.exists(p) else None)!=h]
    if off:say("NOT ON LIVE'S TEXT any more:",off)
    paths=[p for p in bases if p.endswith((".ts",".tsx",".mts")) and os.path.exists(target+"/tree/"+p)]+also;log=D+name+".log";say(len(stages),"stage(s),",len(bases),"files,",len(paths),"checked with their importers; room, swap, disk",(room,swap,disk))
    c=subprocess.Popen([HOME+".local/bin/bun",HERE+"offer-one-machine.ts","g1-m16","typecheck",target,*paths],stdout=open(log,"w"),stderr=subprocess.STDOUT);peak=0;start=time.time()
    while c.poll() is None:
        try:
            r,s,d=st();peak=max([peak]+[x["observedMegabytes"] or 0 for x in json.load(open(B+"grants.json"))["top"] if x["bookedMegabytes"]>=3000])
            if d<9 or s-swap>1024:say("STOPPING: swap",swap,"->",s,"disk",d);c.send_signal(signal.SIGTERM);c.wait()
        except (OSError,ValueError,KeyError):pass
        time.sleep(3)
    text=open(log,errors="replace").read();tail=re.search(r"TAIL exit (\S+)\n(.*)\nTAIL END",text,re.S);say("ended",c.returncode,"after",round(time.time()-start),"s, highest memory seen",peak,"MB, log",log)
    if tail:print("check exit",tail[1],"" if len(tail[2])<5990 else "| THE OUTPUT IS CUT, check fewer stages at once");print(tail[2])
    else:print(text[-1500:])
    sys.exit(c.returncode)
finally:
    if entered:quiet.__exit__()
    line.__exit__()
    subprocess.run(["sh",LOCK,"rm","-rf",target])
