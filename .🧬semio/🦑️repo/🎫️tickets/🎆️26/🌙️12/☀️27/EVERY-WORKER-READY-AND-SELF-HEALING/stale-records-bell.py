"""🕰️ Rings when a running Mac lets one of the records of its readiness role grow old: `attest.json` written within ten minutes, but `ready.json`, `memory.json`, `grants.json` or `waiters.json` older than twenty minutes or not there, by what the file itself says (`updatedMs`, `atMs`), else by its file time. Looks every four minutes, in the store only, and needs two looks in a row. Macs named with --known are only written down. Usage: stale-records-bell.py <hours> <log> [--known=g1-m01,…] | once | test"""
import glob,json,os,sys,tempfile,time
S="/Users/Shared/semio-store/v1/origins/";F={"ready.json":"updatedMs","memory.json":"atMs","grants.json":"atMs","waiters.json":"atMs"}
def old(d,now):
    """⏳️ The records of one running Mac that are too old, with their age in hours; None for a Mac that does not run."""
    try:
        if now-os.path.getmtime(d+"/attest.json")>600:return None
    except OSError:return None
    out={}
    for f,k in F.items():
        try:
            with open(f"{d}/{f}") as h:t=json.load(h).get(k)
            a=(now-(t/1000 if isinstance(t,(int,float)) else os.path.getmtime(f"{d}/{f}")))/3600
        except FileNotFoundError:a=None
        except (OSError,ValueError):continue
        if a is None or a>1/3:out[f[:-5]]="none" if a is None else f"{a:.1f} h"
    return out
def test():
    """🧪️ Fresh, old, missing, and a Mac that is off."""
    with tempfile.TemporaryDirectory() as t:
        now=time.time();w=lambda f,x:open(f"{t}/{f}","w").write(json.dumps(x));w("attest.json",{});[w(f,{k:now*1000}) for f,k in F.items()];assert old(t,now)=={};w("ready.json",{"updatedMs":(now-7200)*1000});os.remove(t+"/waiters.json");assert old(t,now)=={"ready":"2.0 h","waiters":"none"};os.utime(t+"/attest.json",(now-900,)*2);assert old(t,now) is None
    print("all good")
def look():return {os.path.basename(d):o for d in sorted(glob.glob(S+"g1-m??")) for o in [old(d,time.time())] if o is not None}
if __name__=="__main__":
    a=sys.argv[1:]
    if a==["test"]:test();sys.exit(0)
    if a==["once"]:
        for m,o in look().items():print(m,o or "all fresh")
        sys.exit(0)
    known=next((x[8:].split(",") for x in a if x.startswith("--known=")),[]);end=time.time()+float(a[0])*3600;before=set()
    def say(*x):
        with open(a[1],"a") as h:print(time.strftime("%d. %T"),*x,file=h)
        print(time.strftime("%d. %T"),*x,flush=True)
    say("first look",{m:o for m,o in look().items() if o})
    while time.time()<end:
        now={m:o for m,o in look().items() if o and m not in known};hit=set(now)&before
        if hit:say("RING",{m:now[m] for m in hit});sys.exit(0)
        before=set(now);time.sleep(240)
