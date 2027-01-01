"""🔁️ Follows the agents of the named Macs over a landing that makes them end and start anew: waits until the stage is live, then writes a line for every change (code arrived on the disk, agent gone, agent new) and one BACK per Mac when its agent runs the code on its disk, began after the landing, and has lived two minutes. Ends when all are back, or prints who is missing when one has been without an agent for five minutes, or after <minutes>. A machine without a current code record is judged by the process in `sidecars.json` only, and says so. Reads only. Usage: agents-come-back.py <stage> <minutes> <log> <g1-m01>…"""
import json,os,sys,time
O="/Users/Shared/semio-store/v1/origins/";L="/Users/ueli/Documents/semio/";S,lim,LOG,M=os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/",float(sys.argv[2])*60,sys.argv[3],sys.argv[4:];T=lambda s:time.strftime("%T",time.localtime(s))
def say(*a):
    t=T(time.time())+" "+" ".join(map(str,a));open(LOG,"a",encoding="utf8").write(t+"\n");print(t,flush=True)
def rd(m,f):
    try:return json.load(open(O+m+"/"+f))
    except(OSError,ValueError):return {}
def look(m):
    s=next((x for x in rd(m,"sidecars.json").get("roles",[]) if x["name"]=="build-agent"),{});c=rd(m,"sidecar-code.json");a=(c.get("roles") or {}).get("agent") if time.time()-(c.get("atMs") or 0)/1000<900 else None;return s.get("pid"),(s.get("startedMs") or 0)/1000,a and (a["pid"],a["startedMs"]/1000,a["running"],a["disk"])
def live():
    for p in json.load(open(S+"stage.json"))["bases"]:
        try:
            if open(L+p,"rb").read()!=open(S+"tree/"+p,"rb").read():return False
        except OSError:return False
    return True
was={m:look(m) for m in M};say("before:",{m:(w[0],w[2] and w[2][2]) for m,w in was.items()})
while not live():
    was={m:look(m) for m in M};time.sleep(5)
at=time.time();say("LIVE");back={};gone={};old=dict(was);seen=set()
while time.time()-at<lim and len(back)<len(M):
    for m in M:
        n=look(m);now=time.time()
        if n[2] and n[2][3]!=(was[m][2] or (0,0,0,0))[3] and m not in seen:seen.add(m);say(m,"new code on its disk")
        if n[0]!=old[m][0] or n[2] and old[m][2] and n[2][0]!=old[m][2][0]:say(m,"agent",(old[m][0],old[m][2] and old[m][2][0]),"->",(n[0],n[2] and n[2][0]))
        old[m]=n
        if n[0] is None:gone.setdefault(m,now)
        else:gone.pop(m,None)
        if m in back:continue
        if n[2]:ok=n[2][1]>at and n[2][2]==n[2][3] and m in seen and now-n[2][1]>=120
        else:ok=n[0] is not None and n[1]>at and now-n[1]>=120
        if ok and n[0] is not None:back[m]=now;say("BACK",m,"since",T(n[2][1] if n[2] else n[1]),"" if n[2] else "(by its process only)",f"| {len(back)} of {len(M)}")
    bad=[m for m,t in gone.items() if time.time()-t>300]
    if bad:say("MISSING FOR FIVE MINUTES",bad,"| back so far",sorted(back));break
    time.sleep(10)
say("END: back",sorted(back),"| not yet",{m:{"process":old[m][0],"runs":old[m][2] and old[m][2][2],"disk":old[m][2] and old[m][2][3]} for m in M if m not in back})
