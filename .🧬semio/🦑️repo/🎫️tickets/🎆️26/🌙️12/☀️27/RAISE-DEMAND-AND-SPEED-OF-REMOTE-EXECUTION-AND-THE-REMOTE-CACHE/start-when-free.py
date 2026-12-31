"""🚦️ Starts one command as soon as a worker is free for it by its own records in the fleet store, and says every minute what is missing. Free means, in two readings START_STEP seconds apart (environment, 20 without it): every record younger than 2 minutes (the disk record 10, if it shows 30 GiB or more: g1-m17 renews it only about every five minutes), 20 GiB of free disk, 4,096 MB available, memory calm, NO local job waiting for memory, the needed megabytes grantable, and the last publishing pass below 30 s. While the command runs it is asked to stop (SIGINT) when the disk falls below 12 GiB or memory leaves calm in two readings. Asks nothing of the worker, lifts no mark.
Usage: python3 -I start-when-free.py <origin> <needed MB> <minutes to wait> [-- <command…>]; without a command it reads once and ends with 0 (free) or 1. Exit: the command's, 3 not free in time, 4 stopped by a limit."""
import json,os,signal,subprocess,sys,time
origin,need,minutes=sys.argv[1],int(sys.argv[2]),float(sys.argv[3]);command=sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else [];B=f"/Users/Shared/semio-store/v1/origins/{origin}/"
say=lambda *w:print(time.strftime("%H:%M:%S"),*w,flush=True)
def read():
    now=time.time()*1000;d={n:json.load(open(B+n+".json")) for n in("host","memory","waiters","activity")}
    roomy=d["host"]["disk"]["freeBytes"]/2**30>=30
    old=[n for n,at in(("host",d["host"]["atMs"]),("memory",d["memory"]["atMs"]),("waiters",d["waiters"]["atMs"]),("activity",d["activity"]["wallMs"])) if now-at>(600000 if n=="host" and roomy else 120000)]
    return dict(old=old,disk=d["host"]["disk"]["freeBytes"]/2**30,available=d["memory"]["host"]["availableMegabytes"],calm=d["memory"]["level"]=="calm" and not d["memory"]["hold"],waiting=d["waiters"]["count"],grantable=d["waiters"]["grantableMegabytes"],stage=d["activity"].get("stage"),turn=d["activity"].get("turnMs",0)/1000)
def missing():
    try:r=read()
    except (OSError,ValueError,KeyError) as e:return [f"record unreadable: {e!r}"],""
    why=[f"record {n} is too old" for n in r["old"]]
    for bad,text in((r["disk"]<20,"disk below 20 GiB"),(r["available"]<4096,"less than 4 GB available"),(not r["calm"],"memory not calm"),(r["waiting"]>0,f"{r['waiting']} local jobs wait for memory"),(r["grantable"]<need,f"only {r['grantable']} of {need} MB grantable"),(r["turn"]>=30,f"publishing pass {r['turn']:.0f} s")):
        if bad:why.append(text)
    return why,f"disk {r['disk']:.1f} GiB, available {r['available']} MB, grantable {r['grantable']} MB, waiting {r['waiting']}, pass {r['turn']:.0f} s ({r['stage']})"
if not command:
    why,line=missing();say(line,"| FREE" if not why else "| NOT FREE: "+"; ".join(why));sys.exit(1 if why else 0)
end=time.time()+60*minutes;good=0;told=0
while good<2:
    why,line=missing();good=0 if why else good+1
    if time.time()-told>60 or good==2:say(line,"| waiting for: "+"; ".join(why) if why else "| free");told=time.time()
    if good<2:
        if time.time()>end:say("not free in time, nothing started");sys.exit(3)
        time.sleep(float(os.environ.get("START_STEP","20")))
say("starting");child=subprocess.Popen(command,start_new_session=True)
def stop(n,_):os.killpg(child.pid,signal.SIGINT)
for n in(signal.SIGTERM,signal.SIGINT,signal.SIGHUP):signal.signal(n,stop)
bad=0;limit=False
while child.poll() is None:
    time.sleep(10)
    try:r=read();bad=bad+1 if r["disk"]<12 or not r["calm"] else 0
    except (OSError,ValueError,KeyError):continue
    if bad>=2 and not limit:limit=True;say(f"LIMIT: disk {r['disk']:.1f} GiB, calm {r['calm']}; asking the command to stop");os.killpg(child.pid,signal.SIGINT)
say("command ended",child.returncode);sys.exit(4 if limit else child.returncode if child.returncode>=0 else 128-child.returncode)
