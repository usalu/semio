"""👯️ Where two or more people have unsent work of the last hours at the same path or in the same part. Reads only the hub: worker-readiness' lists (own-texts-record/*.tsv: path, sum, time written, bytes) and the secured texts (own-texts-secured/<Mac>/<sum>.path, by the time they were secured), and live's sums; asks no Mac. Only Macs whose sync runs (still-off.py's list left out). A text live has by now or a journal ever carried does not count, nor tickets, locks, and norm's leftovers; the same bytes on two Macs are a copy, not double work. A part is the folder without 🧪️tests and what lies below it. Writes ~/.local/share/semio/same-work/now.json, outside the sent tree, and says which cases are new since the last look. Usage, from the checkout root: python3 -I same-work.py [hours, 12] [all]"""
import collections,glob,hashlib,json,os,sys,time
RUN={"g1-m01","g1-m07","g1-m10","g1-m14","g1-m15","g1-m16","g1-m18","g1-m21"};S=os.path.expanduser("~/.local/share/semio/");O=S+"same-work/";os.makedirs(O,exist_ok=True);hours=float(sys.argv[1]) if len(sys.argv)>1 else 12;now=time.time();V=collections.defaultdict(dict);age={}
def put(m,p,s,t):
    if m not in RUN or "/🎫️tickets/" in p or p.startswith((".","🎓️")) or "/📕️norm/" in p or p.endswith(".lock") or now-t>hours*3600:return
    if t>=V[p].get(m,("",0))[1]:V[p][m]=(s,t)
for f in glob.glob(S+"own-texts-record/g1-m*.tsv"):
    m=os.path.basename(f)[:6];age[m]=os.path.getmtime(f)
    for l in open(f,encoding="utf8",errors="replace"):
        c=l.rstrip("\n").split("\t")
        if len(c)>4:
            try:put(m,c[0],c[1],time.mktime(time.strptime(c[2],"%d.%m.%Y %H:%M:%S")))
            except ValueError:pass
for d in glob.glob(S+"own-texts-secured/g1-m*/"):
    m=os.path.basename(d[:-1])
    for e in os.scandir(d):
        n=e.name
        if n.endswith((".path",".path.json")) and now-e.stat().st_mtime<hours*3600:
            t=open(e.path,encoding="utf8",errors="replace").read().strip()
            if n.endswith(".json"):
                try:j=json.loads(t);t=j.get("path","") if isinstance(j,dict) else str(j)
                except ValueError:continue
            age.setdefault(m,0);age[m]=max(age[m],e.stat().st_mtime);put(m,t,n[:64],e.stat().st_mtime)
L={}
for p in V:
    try:L[p]=hashlib.sha256(open(p,"rb").read()).hexdigest()
    except OSError:L[p]=None
want={v[0].encode() for r in V.values() for v in r.values()};sent=set();X=__import__("re").compile(rb'"sha256":"([0-9a-f]{64})"')
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" not in f:sent|=want&set(X.findall(open(f,"rb").read()))
own={p:{m:v for m,v in r.items() if v[0]!=L[p] and v[0].encode() not in sent} for p,r in V.items()};same={p:r for p,r in own.items() if len({v[0] for v in r.values()})>1};part=lambda p:p.split("/🧪️tests")[0] if "/🧪️tests" in p else os.path.dirname(p);parts=collections.defaultdict(lambda:collections.defaultdict(set))
for p,r in own.items():
    for m in r:parts[part(p)][m].add(p)
both={}
for d,r in parts.items():
    alone={m:{p for p in x if not any(own[p].get(k,("",))[0]==own[p][m][0] for k in own[p] if k!=m)} for m,x in r.items()};alone={m:x for m,x in alone.items() if x}
    if len(alone)>1:both[d]=alone
old=json.load(open(O+"now.json",encoding="utf8")) if os.path.exists(O+"now.json") else {"paths":{},"parts":{}}
out={"at":time.strftime("%d.%m. %T"),"hours":hours,"paths":{p:{m:[v[0][:12],time.strftime("%d. %H:%M",time.localtime(v[1]))] for m,v in r.items()} for p,r in same.items()},"parts":{d:{m:len(x) for m,x in r.items()} for d,r in both.items()}}
json.dump(out,open(O+"now.json.new","w",encoding="utf8"),ensure_ascii=False,indent=0);os.replace(O+"now.json.new",O+"now.json");fresh=[d for d in both if set(both[d])-set(old["parts"].get(d,{}))]
print(out["at"],"| lists of",{m[3:]:time.strftime("%H:%M",time.localtime(t)) for m,t in sorted(age.items())},"| same path",len(same),"| same part",len(both),"| new parts",len(fresh))
for d in sorted(both if "all" in sys.argv else fresh,key=lambda d:-sum(map(len,both[d].values())))[:30]:print("  ",{m[3:]:len(x) for m,x in both[d].items()},"same path" if any(part(p)==d for p in same) else "",d[-88:])
