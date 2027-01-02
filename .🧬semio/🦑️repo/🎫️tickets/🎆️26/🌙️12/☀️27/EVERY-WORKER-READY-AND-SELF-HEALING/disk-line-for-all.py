"""📏️ Free disk, swap and pressure of all Macs for the other sessions: every minute `free-disk-now.json` is written anew in the shared notes folder (GiB free, lowest of the last ten minutes, swap in MB, pressure, age of the record in seconds), and every ten minutes one line is added to `free-disk-lines.txt`. From `host.json` in the store; asks no Mac. A Mac whose record is older than ten minutes is named "silent". Usage: disk-line-for-all.py <hours>"""
import collections,glob,json,os,sys,time
S="/Users/Shared/semio-store/v1/origins/";N=os.path.expanduser("~/Library/Application Support/Claude/side-session-notes/local_be62b2a8-1838-44e3-8da8-a4a4d33bf837/");end=time.time()+float(sys.argv[1])*3600;low=collections.defaultdict(list);line=0
while time.time()<end:
    now=time.time();A={}
    for d in sorted(glob.glob(S+"g1-m??")):
        m=os.path.basename(d)
        try:h=json.load(open(d+"/host.json"))
        except (OSError,ValueError):continue
        f=h["disk"]["freeBytes"]/2**30;age=now-h["atMs"]/1000;low[m]=[x for x in low[m] if now-x[0]<600]+[(now,f)];A[m]={"freeGiB":round(f,1),"lowestOfTenMinutesGiB":round(min(x[1] for x in low[m]),1),"swapMB":h["memory"].get("swapUsedMegabytes"),"pressure":h["memory"].get("pressure"),"recordAgeSeconds":round(age),"state":"silent" if age>600 else "fresh"}
    t=N+"free-disk-now.json";open(t+".new","w").write(json.dumps({"writtenAt":time.strftime("%d.%m.%Y %T"),"by":"worker-readiness, disk-line-for-all.py","macs":A},indent=1)+"\n");os.replace(t+".new",t)
    if now-line>=600:line=now;open(N+"free-disk-lines.txt","a").write(time.strftime("%d.%m. %H:%M")+" GiB free: "+" | ".join(f"{m[3:]} {x['freeGiB']}" for m,x in A.items() if x["state"]=="fresh")+"\n")
    time.sleep(60)
