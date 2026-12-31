#!/usr/bin/env python3
"""⏲️ round-watch.py <minutes>: every 30 s, from the published records only, what g1-m15, m18 and m21 do: seconds of publish and follow in the last round, files waiting, git's objects among them; beside it the hub's disk operations a second and its load. For the ten quiet minutes and to see g1-m21's plan end. Asks no machine."""
import json,os,subprocess,sys,time
R="/Users/Shared/semio-store/v1/origins/";end=time.time()+60*float(sys.argv[1])
def rd(m,n):
    try:return json.load(open(R+m+"/"+n,encoding="utf8"))
    except (OSError,ValueError):return {}
while time.time()<end:
    o=subprocess.run(["iostat","-d","-w","10","-c","2"],capture_output=True,text=True).stdout.strip().split("\n");names=o[0].split();v=o[-1].split();ops=sum(float(x) for x in v[1::3])
    row=[]
    for m in("g1-m15","g1-m18","g1-m21"):
        s=rd(m,"activity.json").get("stages") or {};q=rd(m,"attest.json").get("queue") or {};i,c=q.get("incoming",0),q.get("checkout",0)
        row.append(f"{m[3:]} publish {s.get('publish',0)/1000:.0f} follow {s.get('follow',0)/1000:.0f} waiting {i} git {i-c}")
    print(time.strftime("%T"),f"hub {ops:.0f} ops/s load {os.getloadavg()[0]:.0f} |"," | ".join(row),flush=True);time.sleep(20)
