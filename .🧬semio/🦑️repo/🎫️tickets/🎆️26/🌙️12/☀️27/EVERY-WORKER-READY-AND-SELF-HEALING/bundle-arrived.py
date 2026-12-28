"""Whether a landing of the hub has reached each worker: the reading position of the worker in the hub's journal (attest.json, cursors) against the position of the last entry of the landing. Usage: bundle-arrived.py <HH:MM:SS from> <HH:MM:SS to>. Reads published records only."""
import glob,json,os,re,sys,time
S="/Users/Shared/semio-store/v1/origins/";T=[time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+x,"%Y-%m-%d %H:%M:%S"))*1000 for x in sys.argv[1:3]]
G=sorted(p for p in glob.glob(S+"g1-server/segments/*.jsonl") if "/._" not in p);num=lambda p:int(re.findall(r"\d+",os.path.basename(p))[-1]);last=None;first=None;n=0
for p in sorted(G,key=num)[-6:]:
    pos=0
    for l in open(p,"rb"):
        pos+=len(l)
        try: t=int(json.loads(l)["hlc"].split("-")[0])
        except Exception: continue
        if T[0]<=t<=T[1]:
            n+=1;last=(num(p),pos);first=first or (num(p),pos-len(l))
end=max((num(p),os.path.getsize(p)) for p in G);print(time.strftime("%T"),"entries in that time",n,"from",first,"to",last,"journal ends at",end)
for m in sorted(x for x in os.listdir(S) if x.startswith("g1-m")):
    try: a=json.load(open(S+m+"/attest.json"))
    except Exception: continue
    w=a.get("wallMs") or a.get("updatedMs") or os.path.getmtime(S+m+"/attest.json")*1000
    if time.time()*1000-w>36e5: continue
    c=(a.get("cursors") or {}).get("g1-server") or {};k=(c.get("segment",-1),c.get("bytes",0));q=a.get("queue") or {}
    try: v=json.load(open(S+m+"/serving.json"))["verdict"]
    except Exception: v={}
    print(m,"READ ALL" if last and k>=last else "PART" if first and k>first else "NOT YET","position",k,"waiting",q.get("incoming"),"files",q.get("checkout"),"record",time.strftime("%H:%M:%S",time.localtime(w/1000)),"|",v.get("reason"),(v.get("en") or "")[:170].replace("\n"," "))
