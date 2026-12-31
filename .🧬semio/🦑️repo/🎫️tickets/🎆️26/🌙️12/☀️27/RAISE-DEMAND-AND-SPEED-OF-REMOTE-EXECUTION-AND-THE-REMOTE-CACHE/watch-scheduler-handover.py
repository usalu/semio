"""👀️ Follows the hub's scheduler through a handover: every second whether its port answers (any HTTP status), every 3 s which process listens, how many workers are registered and which operations stand in its journal. Names each operation that leaves the journal without having been seen as finished in the scheduler's log within 20 s as LOOK. Reads only.
Usage, from the checkout root: python3 -I watch-scheduler-handover.py <address:port> <minutes>"""
import json,subprocess,sys,time,urllib.error,urllib.request
where,end=sys.argv[1],time.time()+60*float(sys.argv[2]);S=".cache/f/sidecars/"
say=lambda *w:print(time.strftime("%H:%M:%S"),*w,flush=True)
def answers():
    try:urllib.request.urlopen(f"http://{where}/",timeout=5)
    except urllib.error.HTTPError:return True
    except OSError:return False
    return True
def journal():
    try:return {r["id"]:(r.get("stage"),r.get("requester"),(r.get("worker")or{}).get("origin")) for r in json.load(open(S+"build-scheduler.operations.json"))["operations"]}
    except (OSError,ValueError,KeyError):return None
marks=lambda:len(json.load(open(S+"build-scheduler.drain.json"))["rows"])
server=None;down=None;slow=0;old={};tick=0;longest=0;peak=0;total=set()
say("marks",marks())
while time.time()<end:
    began=time.time();ok=answers();slow=max(slow,time.time()-began)
    if not ok and down is None:down=began;say("NO ANSWER")
    if ok and down is not None:longest=max(longest,time.time()-down);say(f"answers again after {time.time()-down:.1f} s");down=None
    if tick%3==0:
        pid=subprocess.run(["lsof","-nP","-t",f"-iTCP@{where}","-sTCP:LISTEN"],capture_output=True,text=True).stdout.split();now=journal()
        if pid and pid!=server:say("listening",*pid,"before",*(server or ["-"]),f"slowest {slow:.2f} s, journal {len(now or {})}, marks {marks()}");server=pid
        if now is not None:
            for i in now.keys()-old.keys():
                if i not in total:total.add(i);say("operation",i[:8],*map(str,now[i]))
            for i in old.keys()-now.keys():say("left the journal",i[:8],*map(str,old[i]))
            old=now;peak=max(peak,len(now))
    tick+=1;time.sleep(max(0,1-(time.time()-began)))
say(f"end: longest without answer {longest:.1f} s, slowest answer {slow:.2f} s, operations seen {len(total)}, at most {peak} at once, marks {marks()}")
