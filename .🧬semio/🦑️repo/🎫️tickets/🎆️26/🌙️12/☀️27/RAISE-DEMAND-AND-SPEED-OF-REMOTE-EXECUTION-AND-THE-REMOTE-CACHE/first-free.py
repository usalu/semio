"""🥇️ Runs one pinned compile on g1-m21 or g1-m17, whichever is free first by `start-when-free.py` (3,000 MB grantable on g1-m17, since units of other machines slip in while its mark is off, 2,048 on g1-m21, which is asked only with `--m21-too`: no room there for a new lane since 31 December, 01:27; word of the main session, 30 December, about 21:48: the draw workspace, then the 2 crates of g1-m22). On g1-m17, which carries a drain mark, the job goes through `one-job-past-a-mark.py`, with the sync's start read now; every other machine is refused. `@MACHINE@` in the command becomes the machine.
Usage, from the checkout root: python3 -I first-free.py <minutes> <log> [--m21-too] [--dry-run] -- <command with @MACHINE@…>; exit: the command's, 3 none free in time, 4 a limit or a mark not back, 5 no job ran in the window."""
import json,os,subprocess,sys,time
H=os.path.dirname(os.path.abspath(__file__))+"/";cut=sys.argv.index("--");minutes,log=float(sys.argv[1]),sys.argv[2];dry="--dry-run" in sys.argv[3:cut];template=sys.argv[cut+1:];NEED={"g1-m21":"2048","g1-m17":"3000"}
say=lambda *w:print(time.strftime("%H:%M:%S"),*w,flush=True)
if not any("@MACHINE@" in w for w in template):say("the command does not name @MACHINE@");sys.exit(2)
end=time.time()+60*minutes;good={"g1-m17":0,"g1-m21":0} if "--m21-too" in sys.argv[3:cut] else {"g1-m17":0};told=0;took=None
while took is None:
    lines=[]
    for m in good:
        r=subprocess.run([sys.executable,"-I",H+"start-when-free.py",m,NEED[m],"0"],capture_output=True,text=True);good[m]=good[m]+1 if r.returncode==0 else 0;lines.append(m+" "+r.stdout.strip()[9:])
        if good[m]>=2 and took is None:took=m
    if took or time.time()-told>60:print(time.strftime("%H:%M:%S"),"\n         ".join(lines),flush=True);told=time.time()
    if took is None:
        if time.time()>end:say("neither was free in time, nothing started");sys.exit(3)
        time.sleep(20)
command=[w.replace("@MACHINE@",took) for w in template];env=dict(os.environ)
if took=="g1-m17":
    env["SYNC_STARTED"]=str(json.load(open(f"/Users/Shared/semio-store/v1/origins/{took}/activity.json"))["startedMs"])
    command=[sys.executable,"-I",H+"one-job-past-a-mark.py",took,log,"--",*command]
say("takes",took,"sync started",env.get("SYNC_STARTED","-"),":"," ".join(command)[-200:])
if dry:sys.exit(0)
os.execve(sys.executable,[sys.executable,"-I",H+"start-when-free.py",took,NEED[took],"2","--",*command],env)
