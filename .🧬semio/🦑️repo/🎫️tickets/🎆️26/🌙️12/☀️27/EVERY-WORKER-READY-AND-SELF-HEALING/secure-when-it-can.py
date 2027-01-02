"""🛟 Waits, from the store only, for the moment when a Mac in need can be read again, then secures what was written there: at once after a new start of its sync; or, with the same sync, as soon as its record shows at least <room> GiB free and normal pressure three times in a row (a minute and a half). It switches nothing off: after a new start `sender-start-guard.py` does that under its own word. First the small round (newest first, ends when answers are slow), then the ordinary round, but not when the small one had to end. A <room> of 9999 waits for a new start only. Usage: secure-when-it-can.py <m15> "01.01.2027 22:46" <room> <hours> <log>"""
import json,os,subprocess,sys,time
m,since,room,hours,log=sys.argv[1:6];S=f"/Users/Shared/semio-store/v1/origins/g1-{m}/";H=os.path.dirname(os.path.abspath(__file__));end=time.time()+float(hours)*3600;good=0;seen=0
def rd(f):
    try:return json.load(open(S+f))
    except (OSError,ValueError):return {}
def say(*x):
    with open(log,"a") as h:print(time.strftime("%d. %T"),*x,file=h)
    print(time.strftime("%d. %T"),*x,flush=True)
first=rd("activity.json").get("startedMs");assert first;say("waiting for",m,"| its sync since",time.strftime("%d.%m. %T",time.localtime(first/1000)),"| room needed",room,"GiB")
while time.time()<end:
    a=rd("activity.json").get("startedMs");h=rd("host.json");why=None
    if a and a>first+5000:why="START of the sync at "+time.strftime("%T",time.localtime(a/1000))+", ground "+str(rd("attest.json").get("publishGround"))
    elif h.get("atMs",0)>seen and time.time()-h["atMs"]/1000<60:
        seen=h["atMs"];good=good+1 if h["disk"]["freeBytes"]/2**30>=float(room) and h["memory"]["pressure"]=="normal" else 0
        if good>=3:why=f"ROOM, the same sync: {h['disk']['freeBytes']/2**30:.1f} GiB free"
    if why:
        say(why)
        for c in (["small-round.py",m,since,"0.1"],["secure-unsent.py","round",m]):
            r=subprocess.run([sys.executable,"-B",H+"/"+c[0],*c[1:]],capture_output=True,text=True,cwd=H);say(c[0],"exit",r.returncode,(r.stdout+r.stderr).strip().split("\n")[-1][:400])
            if "ENDED EARLY" in r.stdout:say("answers too slow, no further round");break
        sys.exit(0)
    time.sleep(10)
say("time is over")
