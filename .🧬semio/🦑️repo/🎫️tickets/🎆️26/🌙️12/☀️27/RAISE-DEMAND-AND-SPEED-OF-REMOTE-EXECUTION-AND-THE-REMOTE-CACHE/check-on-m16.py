"""🔬️ One type check of many live files on g1-m16, in the line of `m16_line.py`, from 22:00 (at once with M16_FIRST=1); nothing runs beside it. More than 96 files book 5,632 MB, fewer 4,096 (word of the main session, 30 December 2026: 187 files used 5,420). It is ended when swap grows by more than 1 GB or the disk falls below 9 GiB; the rows of the errors are fetched from the stored answer. Only on the word of the main session while type checks are held back.
Usage, on the hub, from the checkout root: python3 -I check-on-m16.py <list, path in column 1> <name> [<from> <to>]"""
import json,os,re,signal,subprocess,sys,time
os.chdir("/Users/ueli/Documents/semio");os.environ.update(SEMIO_REPO_SELF_REINSTALL="off",BUN_RUNTIME_TRANSPILER_CACHE_PATH="0")
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/";K=T+"RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/";PP=T+"FAST-LANDINGS-AND-TESTS/publication-proof.py";HOME=os.path.expanduser("~/");D=HOME+".local/share/semio/rce-logs/on-m16/";B="/Users/Shared/semio-store/v1/origins/g1-m16/";Q=HOME+".local/share/semio/test-on-m16.queue/"
name=sys.argv[2];say=lambda *w:print(time.strftime("%H:%M:%S"),*w,flush=True)
def st():
    h=json.load(open(B+"memory.json"))["host"];g=json.load(open(B+"grants.json"));top=g["top"]
    room=h["availableMegabytes"]-2457-sum(max(0,x["bookedMegabytes"]-(x["observedMegabytes"] or 0)) for x in top)-max(0,g["bookedMegabytes"]-sum(x["bookedMegabytes"] for x in top))
    return room,h["availableMegabytes"],h["swapUsedMegabytes"],round(h["swapVolumeFreeMegabytes"]/1024,2)
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from m16_alone import Alone;from m16_line import Line;quiet=Alone(say);line=None;entered=False
def ended(n,_):raise SystemExit(f"signal {n}")
for n in(signal.SIGTERM,signal.SIGHUP):signal.signal(n,ended)
try:
    paths=[l.split("\t")[0] for l in open(sys.argv[1],encoding="utf8").read().splitlines() if l.strip()]
    if len(sys.argv)>4:paths=paths[int(sys.argv[3]):int(sys.argv[4])]
    booked=5632 if len(paths)>96 else 4096
    line=Line(booked,say,None if os.environ.get("M16_FIRST") else 22);line.__enter__();end=time.time()+3600
    entered=True;quiet.__enter__()
    while True:
        r,a,s0,d=st()
        if r>=booked and d>9:break
        if time.time()>end:sys.exit(f"no room for an hour: {st()}")
        time.sleep(5)
    say(len(paths),"files; room, available, swap, disk",(r,a,s0,d));subprocess.run(["python3","-I",PP,"read","g1-m16",D+name+"-before.json"],capture_output=True)
    log=D+name+".log";open(log,"w").close()
    begun=time.time();c=subprocess.Popen(["python3","-I",K+"class-trial.py","typecheck","g1-m16",log,"1560","--","repo","fleet","run","--on=g1-m16",f"--memory={booked}","--seconds=1500","--language=en","typecheck","--no-importers",*paths],stdout=subprocess.DEVNULL)
    low=[1e9,0,1e9];seen={};said=set();stopped=None
    while c.poll() is None:
        try:
            r,a,s,d=st();low=[min(low[0],a),max(low[1],s),min(low[2],d)]
            for x in json.load(open(B+"grants.json"))["top"]:
                if x["bookedMegabytes"]>=3000:k=str(x.get("label") or "");seen[k]=max(seen.get(k,0),x["observedMegabytes"] or 0)
            if not stopped and (d<9 or s-s0>1024):stopped=f"swap {s0} -> {s}, disk {d}";say("STOPPING:",stopped);c.send_signal(signal.SIGTERM)
        except (OSError,ValueError,KeyError):pass
        for l in open(log+".out",errors="replace") if os.path.exists(log+".out") else []:
            if re.match(r"(Capturing a consistent source snapshot for repo typecheck|Source snapshot sha256|typecheck: checking )",l) and l[:90] not in said:said.add(l[:90]);say("seen:",l.strip()[:230])
        time.sleep(3)
    ended=time.time();say("lowest available, highest swap, lowest disk",low,"| highest seen",seen)
    for l in open(log).read().splitlines():
        if "command ended" in l or "marks" in l.lower():say(l[20:])
    line.__exit__();time.sleep(30);subprocess.run(["python3","-I",PP,"read","g1-m16",D+name+"-after.json"],capture_output=True)
    r=subprocess.run(["python3","-I",PP,"compare",D+name+"-before.json",D+name+"-after.json"],capture_output=True,text=True);say("publications: compare exit",r.returncode)
    if r.returncode not in(0,2):e=subprocess.run(["python3","-I",PP,"explain",D+name+"-after.json"],capture_output=True,text=True);say("explain exit",e.returncode,(e.stdout+e.stderr).strip()[-500:])
    rows=None
    for folder in os.scandir(HOME+".cache/semio/cas/v1/o"):
        for e in os.scandir(folder.path):
            try:
                if not begun<=e.stat(follow_symlinks=False).st_mtime<=ended+60 or e.stat().st_size>8388608:continue
                raw=open(e.path,"rb").read()
                if b'"operation"' in raw and b"typecheck" in raw and b'"tail"' in raw:rows=json.loads(raw)["tail"]["stdout"]
            except (OSError,ValueError,KeyError):pass
    out=[l.rstrip() for l in open(log+".out",errors="replace")]
    if rows is not None:open(D+name+"-rows.txt","w").write(rows)
    print(rows if rows is not None else "\n".join(l[:300] for l in out if l.startswith("typecheck:") or "finished on" in l)[-3000:]);print("rows",D+name+"-rows.txt" if rows is not None else "not found","| whole output",log+".out")
finally:
    if entered:quiet.__exit__()
    if line:line.__exit__()
