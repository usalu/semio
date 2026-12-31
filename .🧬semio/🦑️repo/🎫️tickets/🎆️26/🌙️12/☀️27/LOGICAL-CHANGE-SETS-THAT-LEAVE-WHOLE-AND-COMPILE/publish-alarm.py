"""🚨️ Rings when at least three of the six sending machines need over half longer for a publish pass (rule of the main session, 30 December, 21:05): the middle of at least three passes of the last 20 minutes against the same for the 20 minutes before the start, machine by machine; passes under 1 s (outages) are left out. Looks once a minute, rings once an hour at most, one line every 10 minutes. Usage: python3 -u -I publish-alarm.py <hours> <what is being watched> [HH:MM-HH:MM as the time before]"""
import collections,os,sys,time
F=os.path.dirname(os.path.abspath(__file__))+"/rounds-evening.tsv";M=["m03","m07","m10","m15","m18","m21"];med=lambda v:sorted(v)[len(v)//2]
def look(a,b):
    G=collections.defaultdict(list)
    for l in open(F):
        x=l.split("\t");t=time.mktime(time.strptime(time.strftime("%Y-%m-")+x[0],"%Y-%m-%d %H:%M:%S"))
        if a<=t<b and x[1] in M and float(x[3])>1:G[x[1]].append(float(x[3]))
    return {m:med(v) for m,v in G.items() if len(v)>2}
s=time.time();W=[time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+x,"%Y-%m-%d %H:%M")) for x in sys.argv[3].split("-")] if len(sys.argv)>3 else [s-1200,s];base=look(*W);print(time.strftime("%T"),"watching",sys.argv[2],"| before:",{m:round(v) for m,v in base.items()},flush=True);rung=told=0
while time.time()<s+3600*float(sys.argv[1]):
    time.sleep(60);now=look(max(s,time.time()-1200),time.time());both=[m for m in base if m in now]
    if len(both)<3 or time.time()-s<900:continue
    r=sorted(now[m]/base[m] for m in both);far=[m for m in both if now[m]>1.5*base[m]];r=r[len(r)//2]
    if time.time()-told>600:told=time.time();print(time.strftime("%T"),f"middle change {100*(r-1):+.0f} %",{m:(round(base[m]),round(now[m])) for m in both},flush=True)
    if len(far)>2 and time.time()-rung>3600:rung=time.time();print(time.strftime("%T"),f"ALARM {sys.argv[2]}: publish over half longer on {len(far)} machines: {', '.join(far)}",{m:(round(base[m]),round(now[m])) for m in both},flush=True)
