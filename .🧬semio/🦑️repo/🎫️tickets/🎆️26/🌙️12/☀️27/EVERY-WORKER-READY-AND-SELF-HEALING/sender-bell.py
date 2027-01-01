"""📤️ Rings when a Mac that may send falls among those that only receive: its `publishGround` in `attest.json` is no longer `ok` in two looks a minute apart, or its `head.json` names no event of its own for two hours although a session there was active in the last 30 minutes. No record says how many files wait to be sent, so the active session stands in for it; a Mac that had sent nothing for a day at the start is watched for its ground only. Ends at the first ring. Reads three small records per Mac and minute, asks nothing there. Usage: sender-bell.py <hours> <g1-m01>…"""
import json,sys,time
O="/Users/Shared/semio-store/v1/origins/";end=time.time()+float(sys.argv[1])*3600;M=sys.argv[2:];began=time.time();bad={};T=lambda s:time.strftime("%d. %T",time.localtime(s))
def rd(m,f):
    try:return json.load(open(O+m+"/"+f))
    except(OSError,ValueError):return {}
def look(m):
    a,h,d=rd(m,"attest.json"),rd(m,"head.json"),rd(m,"agents/directory.json");sent=int(h["hlc"][:13])/1000 if h.get("hlc") else None;S=(d.get("directory") or d).get("sessions") or [];return a.get("publishGround"),sent,max((s.get("lastActivityMs") or 0 for s in S),default=0)/1000
print(T(time.time()),{m:(g,T(s) if s else None,"active "+T(w) if w else None) for m in M for g,s,w in [look(m)]},flush=True)
while time.time()<end:
    for m in M:
        g,s,w=look(m);now=time.time();why=[]
        if g not in("ok",None):
            bad[m]=bad.get(m,0)+1
            if bad[m]>=2:why.append(f"its ground is {g}: it only receives from now on, and arriving files replace own ones")
        elif g=="ok":bad.pop(m,None)
        if s and 7200<now-s and s>began-86400 and now-w<1800:why.append(f"nothing sent since {T(s)}, a session was active at {T(w)}")
        if why:print(T(now),"RING",m,"; ".join(why));sys.exit()
    time.sleep(60)
print("end without a ring")
