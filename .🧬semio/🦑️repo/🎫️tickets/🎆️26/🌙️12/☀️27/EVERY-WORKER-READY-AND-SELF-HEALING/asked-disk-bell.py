"""📟️ Follows the free disk of a Mac that answers but publishes nothing: one `status` question every five minutes, one line each. Ends with RING below <GiB>, when it gave no answer three times in a row, or when it publishes again. Usage: asked-disk-bell.py <g1-m03> <GiB> <hours> <log>"""
import json,os,subprocess,sys,time
m,low,hours,log=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),sys.argv[4];H=f"/Users/Shared/semio-store/v1/origins/{m}/host.json";end=time.time()+hours*3600;no=0
def say(*x):
    with open(log,"a") as h:print(time.strftime("%d. %T"),*x,file=h)
    print(time.strftime("%d. %T"),*x,flush=True)
while time.time()<end:
    try:h=json.load(open(H))
    except (OSError,ValueError):h={"atMs":0}
    if time.time()-h["atMs"]/1000<90:say("PUBLISHES AGAIN",round(h["disk"]["freeBytes"]/2**30,2),"GiB swap",h["memory"]["swapUsedMegabytes"]);break
    try:
        q=subprocess.run(["repo","fleet","mesh","call",m,"status","--json"],capture_output=True,text=True,timeout=90,env={**os.environ,"SEMIO_LANGUAGE":"en"}).stdout;r=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"];f=r["diskFreeBytes"]/2**30;no=0;say("asked:",round(f,2),"GiB, load",r["load"])
        if f<low:say("RING below",low);break
    except (OSError,ValueError,KeyError,subprocess.TimeoutExpired) as e:
        no+=1;say("no answer",type(e).__name__)
        if no==3:say("RING no answer three times");break
    time.sleep(300)
