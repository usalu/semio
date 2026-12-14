"""🛫️ Watches one armed worker after its lift and retires it again as soon as it republishes old content or a delete: lift-watch.py <origin> <bun> <minutes>."""
import json,os,subprocess,sys,time
here=os.path.dirname(os.path.abspath(__file__));origin,bun,minutes=sys.argv[1],sys.argv[2],int(sys.argv[3])
store=f"/Users/Shared/semio-store/v1/origins/{origin}/"
def record(name):
    try: return json.load(open(store+name+".json"))
    except (OSError,ValueError): return {}
def say(*words): print(time.strftime("%H:%M:%S"),*words,flush=True)
lifted,last,end=None,None,time.time()+minutes*60
while time.time()<end:
    retired,attest,activity=record("retired"),record("attest"),record("activity")
    state=(retired.get("retired"),attest.get("files"),(attest.get("queue") or {}).get("incoming"),attest.get("sync"))
    if state!=last: say("retired",state[0],"files",state[1],"queue",state[2],"sync",state[3],"stage",activity.get("stage"),activity.get("done"),"/",activity.get("total"));last=state
    if retired.get("retired") is False and lifted is None: lifted=retired["wallMs"];say("LIFTED")
    if lifted and retired.get("retired"): say("RETIRED AGAIN by",retired.get("by"),str(retired.get("reason"))[:300]);sys.exit(2)
    if lifted:
        out=subprocess.run([sys.executable,"-I",here+"/audit-puts.py",origin,str(lifted)],capture_output=True,text=True).stdout
        if " sent 0 " not in out: say(out[:1500])
        if any(verdict in out for verdict in ("OLD CONTENT AGAIN","GIT HEAD CONTENT","OVERWROTE FRESH HEAD","DELETE")):
            say("re-retiring:",subprocess.run([bun,here+"/sw-retire.ts",origin],capture_output=True,text=True).stdout);sys.exit(3)
    time.sleep(45 if lifted else 15)
say("watch over")
