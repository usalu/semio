"""🌅️ Waits for a silent Mac to publish again, from the store only, every 15 seconds. The same sync process as before: says BACK, then ends. Another start of the sync: says START with its ground, secures at once what was written lately there (`secure-unsent.py round`), and ends. It switches nothing off; `sender-start-guard.py` does that under its own word. Usage: until-it-comes-back.py <m21> <hours> <log>"""
import json,os,subprocess,sys,time
m,hours,log=sys.argv[1:4];S=f"/Users/Shared/semio-store/v1/origins/g1-{m}/";H=os.path.dirname(os.path.abspath(__file__));end=time.time()+float(hours)*3600
def rd(f):
    try:return json.load(open(S+f))
    except (OSError,ValueError):return {}
def say(*x):
    with open(log,"a") as h:print(time.strftime("%d. %T"),*x,file=h)
    print(time.strftime("%d. %T"),*x,flush=True)
first=rd("activity.json").get("startedMs");say("waiting for",m,"its sync since",time.strftime("%d.%m. %T",time.localtime(first/1000)))
while time.time()<end:
    time.sleep(15);a=rd("activity.json");h=rd("host.json")
    if a.get("startedMs") and a["startedMs"]!=first:
        say("START of the sync at",time.strftime("%T",time.localtime(a["startedMs"]/1000)),"ground",rd("attest.json").get("publishGround"),"paused",rd("attest.json").get("sync"))
        for k in range(5):
            r=subprocess.run([sys.executable,"-B",H+"/secure-unsent.py","round",m],capture_output=True,text=True,cwd=H);t=(r.stdout+r.stderr).strip().split("\n")[-1][:400];say("secured:",t)
            if r.returncode==0 and "secured" in t:break
            time.sleep(30)
        sys.exit(0)
    if h.get("atMs") and time.time()-h["atMs"]/1000<45:say("BACK, the same sync; swap",h["memory"]["swapUsedMegabytes"],"MB,",h["memory"]["pressure"]);sys.exit(0)
say("time is over")
