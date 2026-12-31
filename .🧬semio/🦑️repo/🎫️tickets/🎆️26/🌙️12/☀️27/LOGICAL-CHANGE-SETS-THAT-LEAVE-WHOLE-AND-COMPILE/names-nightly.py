"""🌙️ Once a night, at 05:15: does every source on live still find the names it imports? names-live-lacks.py reads all of framework, plugins and hub for candidates; Bun's bundler, one file at a time and under no-write-to-live.sh, decides. The first night writes names-known.tsv; later nights end (and ring) when a name vanished that is not in it, else go on. Skips a night while the hub is on hold (QUIET in hub-slot.py status) or its load is above 60. Counts only code: names of types leave no trace in the bundler.
Usage: python3 -u -B -I names-nightly.py <nights> <scratch folder> [--now]"""
import csv,os,re,subprocess,sys,time
C=os.path.dirname(os.path.abspath(__file__))+"/";R="/Users/ueli/Documents/semio";B=os.path.expanduser("~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun");H=C+"../../☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py";K=C+"names-known.tsv";S=sys.argv[2];say=lambda *a:print(time.strftime("%d %T"),*a,flush=True)
def held():return "QUIET" in subprocess.run([sys.executable,"-I",H,"status"],capture_output=True,text=True).stdout or os.getloadavg()[1]>60
def look():
    r=subprocess.run(["nice","-n","15",sys.executable,"-I",C+"names-live-lacks.py","🧰️framework/🔨️modules","🧰️framework/🛍️products","✏️s","🌎️hub"],capture_output=True,text=True,timeout=1800);say((r.stdout or r.stderr).strip()[-200:])
    if r.returncode:raise SystemExit("the reader failed: "+r.stderr[-300:])
    I=sorted({x[2] for x in list(csv.reader(open(C+"names-live-lacks.tsv",encoding="utf8"),delimiter="\t",quoting=csv.QUOTE_NONE))[1:] if x[0]!="no type"});out=set();n=0
    for i in I:
        if held():say("stopped: the hub is busy or on hold,",n,"of",len(I),"asked");return None
        try:r=subprocess.run([C+"../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh","nice","-n","15",B,"build","--target=bun","--packages=external","--outdir="+S+"/out","./"+i],cwd=R,capture_output=True,text=True,timeout=120,env={**os.environ,"TMPDIR":S,"BUN_RUNTIME_TRANSPILER_CACHE_PATH":"0"})
        except subprocess.TimeoutExpired:say("no answer in 120 s:",i);continue
        e=r.stdout+r.stderr;n+=1;out|={(f,m) for f,m in re.findall(r'No matching export in "([^"]+)" for import "([^"]+)"',e)}|{("(file) "+m,i) for m in re.findall(r'Could not resolve: "(\.[^"]+)"',e)}
    say("importers asked",n,"names lacking",len(out));return out
os.makedirs(S,exist_ok=True);os.chdir(R)
for night in range(int(sys.argv[1])):
    if "--now" not in sys.argv:
        t=time.localtime();at=time.mktime(t[:3]+(5,15,0,0,0,-1));at+=86400 if at<=time.time() else 0
        while time.time()<at:time.sleep(min(600,max(1,at-time.time())))
    if held():say("this night is left out: hub on hold or load over 60");continue
    now=look()
    if now is None:continue
    if not os.path.isfile(K):
        with open(K,"w",encoding="utf8") as f:[print(*x,sep="\t",file=f) for x in sorted(now)]
        say("first list written,",len(now),"rows");continue
    known={tuple(l.rstrip("\n").split("\t")) for l in open(K,encoding="utf8")};new=sorted(now-known);say("back since the first list",len(known-now))
    if new:[say("VANISHED",*x) for x in new];break
