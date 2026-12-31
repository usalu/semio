#!/usr/bin/env python3
"""🤝️ How often runs are joined at all: reads the kept run records of this machine (`.cache/f/runs/<time>-…`, run.json and the first 64 KB of output.log, also when it is compressed; `fleet mesh` is only counted) and counts, per command, the runs, those that booked a fingerprint of the inputs, those that joined an equal run, and what the fingerprint cost by the log (time from start to the booking of the command is not in the log, so only counts). Reads only. Usage: count-joined-runs.py <joined text en> <joined text de> [day as YYYYMMDD]"""
import collections,gzip,json,os,re,sys,time
R=os.path.expanduser("~/Documents/semio/.cache/f/runs");en,de=sys.argv[1:3];day=sys.argv[3] if len(sys.argv)>3 else ""
c=collections.defaultdict(collections.Counter);began=time.time();first=last=None;joined=[]
for n,name in enumerate(sorted(x for x in os.listdir(R) if x.startswith(day))):
    if n%500==499:time.sleep(.05)
    d=R+"/"+name
    try:row=json.load(open(d+"/run.json",encoding="utf8"));text="" if " fleet mesh " in " "+row.get("command","")+" " else (open(d+"/output.log","rb") if os.path.exists(d+"/output.log") else gzip.open(d+"/output.log.gz","rb")).read(65536).decode("utf8","replace")
    except (OSError,ValueError):c["(no record)"]["runs"]+=1;continue
    w=row.get("command","").split();k=" ".join(w[1:3] if len(w)>1 and w[1] in("capacity","tools","fleet","replica","cache") else w[1:2]) or "?"
    first=first or name[:16];last=name[:16];x=c[k];x["runs"]+=1;x["fingerprint"]+="step: fingerprint of the inputs" in text or "fingerprint of the inputs]" in text
    if (en and en in text) or (de and de in text):x["joined"]+=1;joined.append((name[9:15],row.get("command","")[:110]))
print(f"{first}Z to {last}Z, read in {time.time()-began:.0f} s")
for k,x in sorted(c.items(),key=lambda r:-r[1]["runs"])[:22]:print(f"{k:28} runs {x['runs']:6} with fingerprint {x['fingerprint']:6} joined {x['joined']:5}")
print("joined:",len(joined));[print(" ",*j) for j in joined[:25]]
