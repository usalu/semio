"""🩺️ Says what the sync writes only into its own health files: on the hub every finding in plain words (a brake that holds deletions back, a held save), from the other Macs the counts of their failures by kind, which is all they publish. Writes a line for each new finding, for one that has grown by a tenth, and for each kind of failure that is new or has happened again after a quiet hour; once a day all that still stand. Reads only, every two minutes. Usage: findings-bell.py <hours> <log> | once"""
import glob,json,os,sys,time
H="/Users/ueli/Documents/semio/.cache/f/health.json";S="/Users/Shared/semio-store/v1/origins/";F=lambda ms:time.strftime("%d.%m. %H:%M",time.localtime(ms/1000))
def hub():
    try:j=json.load(open(H,encoding="utf8"))
    except (OSError,ValueError):return {}
    return {("g1-server",x.get("kind"),x.get("origin"),x.get("path") or x.get("reason")):(x.get("count",1),f"{x.get('kind')} since {F(x.get('sinceMs',0))}: {str(x.get('en'))[:330]}") for x in j.get("findings",[])}
def others():
    out={}
    for f in glob.glob(S+"*/attest.json"):
        try:j=json.load(open(f,encoding="utf8"))
        except (OSError,ValueError):continue
        for x in j.get("failures") or []:out[(f.split("/")[-2],x.get("kind"))]=(x.get("count",0),x.get("lastMs",0))
    return out
if sys.argv[1]=="once":
    for k,(n,t) in hub().items():print("g1-server",n,t)
    now=time.time()*1000
    for (m,k),(n,at) in sorted(others().items()):
        if now-at<86_400_000:print(m,k,n,"last",F(at))
else:
    end=time.time()+float(sys.argv[1])*3600;log=open(sys.argv[2],"a",encoding="utf8");seen={k:v[0] for k,v in hub().items()};old=others();day=""
    def say(*x):
        l=time.strftime("%d. %H:%M:%S ")+" ".join(map(str,x));log.write(l+"\n");log.flush();print(l,flush=True)
    while time.time()<end:
        for k,(n,t) in hub().items():
            if k not in seen or n>seen[k]*1.1:say("FINDING",n,t);seen[k]=n
        new=others()
        for k,(n,at) in new.items():
            n0,at0=old.get(k,(0,0))
            if at>at0 and at-at0>3_600_000 and time.time()*1000-at<600_000:say("FAILURE",*k,"now",n,"times, before that quiet since",F(at0) if at0 else "ever")
        old=new
        if time.strftime("%H")=="07" and day!=time.strftime("%d"):
            day=time.strftime("%d")
            for k,(n,t) in hub().items():say("STILL",n,t)
        time.sleep(120)
