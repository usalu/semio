"""⏲️ Follows the countdown of every sending Mac to new code (`pending` in `attest.json`) and its sync process: writes a line whenever the code, the turn or the process changes, and RING, then the end, when a process is a new one or its ground is no longer `ok`. Reads two records per Mac every 15 seconds. Usage: countdown-watch.py <hours> <log> <g1-m10>…"""
import json,re,sys,time
O="/Users/Shared/semio-store/v1/origins/";end=time.time()+float(sys.argv[1])*3600;log=open(sys.argv[2],"a",encoding="utf8");M=sys.argv[3:];old={}
def say(*a):
    t=time.strftime("%T ")+" ".join(map(str,a));log.write(t+"\n");log.flush();print(t,flush=True)
while time.time()<end:
    ring=False
    for m in M:
        try:a=json.load(open(O+m+"/attest.json"));v=json.load(open(O+m+"/activity.json"))
        except(OSError,ValueError):continue
        p=a.get("pending") or {};k=(v["startedMs"],a["code"][:10],a.get("publishGround"),(p.get("code") or "-")[:8],re.sub(r"\d+ s","… s",(p.get("reason") or "").split(" / ")[0])[:120]);o=old.get(m)
        if o is None:say(m,"start",time.strftime("%d. %T",time.localtime(k[0]/1000)),*k[1:])
        elif o!=k:
            say(m,*k[1:])
            if abs(k[0]-o[0])>5000 or k[2]!=o[2]:say("RING",m,"new process since",time.strftime("%T",time.localtime(k[0]/1000)),"ground",k[2],"code",o[1],"->",k[1]);ring=True
        old[m]=k
    if ring:time.sleep(20);break
    time.sleep(15)
