"""👁️ Runs one carried component build on one machine past its mark, and a second time when the first came back green; on the hub, from the checkout root, only with the word of remote-exec for this machine and this job. The limits for disk, memory and waiting are those of one-job-past-a-mark.py; the job ends after five minutes (--most=<seconds> for a real component), and at once when work of the machine's own runs or waits there. Starts nothing while the hub has 28 GiB or less free, because its store then refuses results. Records from before the first run which crates the machine publishes to the shared cache (wave-of-crates.py): a crate that appears in run 1 and not in run 2 was restored; if none of ours appears in run 1, run 2 says nothing.
Usage: python3 -I two-runs.py <machine> <digest> <workspace> <crate> <name> --go [--once: one run only] [--most=<seconds>, 60 to 7200] [--describe: the crates, separated by commas, in one job that also describes them, by joint-components.sh]; without --go it only says whether it could start."""
import hashlib,json,os,subprocess,sys,time
machine,source,workspace,crate,name=sys.argv[1:6];H=os.path.dirname(os.path.abspath(__file__))+"/";G=H+"🗑️generated/";M=os.path.abspath(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27")+"/"
START=M+"RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/one-job-past-a-mark.py";WAVE=M+"FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/wave-of-crates.py";B=f"/Users/Shared/semio-store/v1/origins/{machine}/"
most=next((int(w.split('=',1)[1]) for w in sys.argv[6:] if w.startswith('--most=')),300)
if not 60<=most<=7200:raise SystemExit('--most= takes 60 to 7200 seconds')
say=lambda *w:print(time.strftime("%H:%M:%S"),*w,flush=True)
def disk():return json.load(open(B+"host.json"))["disk"]["freeBytes"]/2**30
def hub():s=os.statvfs("/System/Volumes/Data");return s.f_bavail*s.f_frsize/2**30
if hub()<=28:say(f"not started: the hub has {hub():.1f} GiB free");sys.exit(3)
if "--go" not in sys.argv[6:]:say("could start; nothing is started without --go");sys.exit(0)
rows=f"{G}{name}-rows.jsonl";open(rows,"w").close();ours=tuple(one.replace("-","_") for one in crate.split(","));spans=[]
wave=subprocess.Popen([sys.executable,"-I",WAVE,time.strftime("%Y-%m-%d %H:%M:%S"),"100",rows],stdout=open(G+name+"-wave.log","w"),stderr=subprocess.STDOUT,start_new_session=True)
try:
    for run in((1,) if "--once" in sys.argv else (1,2)):
        out=os.path.expanduser(f"~/.local/share/semio/{name}-out-{run}");began=time.time();say(f"run {run} on {machine}: disk before {disk():.2f} GiB, hub {hub():.1f}")
        env={**os.environ,"CARRIED_SECONDS":str(most),"SYNC_STARTED":str(json.load(open(B+"activity.json"))["startedMs"])}
        code=subprocess.run([sys.executable,"-I",START,machine,f"{G}{name}-{run}-mark.log","--own-wait=0",f"--most={most}","--",H+("joint-components.sh" if "--describe" in sys.argv else "carried-component.sh"),machine,source,workspace,crate,f"{G}{name}-{run}.log",out],env=env).returncode
        spans.append((began,time.time()));say(f"run {run}: exit {code}, {time.time()-began:.0f} s, disk after {disk():.2f} GiB")
        for base,_,files in os.walk(out):
            for f in files:
                p=os.path.join(base,f);say(" came back:",os.path.relpath(p,out),os.path.getsize(p),"bytes",hashlib.sha256(open(p,"rb").read()).hexdigest()[:16])
        if code:sys.exit(code)
        time.sleep(60 if "--once" in sys.argv else 150)
finally:
    wave.terminate();wave.wait(30)
    for line in open(rows):
        if f'"{machine}"' in line and any(o in line for o in ours):say("published:",line.strip()[:300])
    say("runs:",[tuple(time.strftime("%H:%M:%S",time.localtime(t)) for t in s) for s in spans])
