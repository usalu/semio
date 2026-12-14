import glob, json, sys, collections, datetime, importlib.util
STORE="/Users/Shared/semio-store/v1"
first={}; by={}
for seg in glob.glob(f"{STORE}/origins/*/segments/*.jsonl"):
    origin=seg.split("/origins/")[1].split("/")[0]
    with open(seg,encoding="utf8") as f:
        for l in f:
            if '"path":".git/objects/' not in l or '"put"' not in l: continue
            r=json.loads(l); p=r["path"].split("/")
            if len(p)==4 and p[2]!="pack" and len(p[2])==2 and len(p[3])==38:
                ms=int(r["hlc"].split("-")[0]); oid=p[2]+p[3]
                by.setdefault(origin,[]).append((ms,oid))
                if oid not in first or ms<first[oid][0]: first[oid]=(ms,origin)
T=lambda ms: datetime.datetime.fromtimestamp(ms/1000).strftime("%m-%d %H:%M:%S")
WIN=(1797127000000,1797131000000)
rows={o:[r for r in by[o] if r[0]>=WIN[0]] for o in ("g1-m08","g1-m12")}
sets={o:{x for _,x in v} for o,v in rows.items()}
print("window puts",{o:len(v) for o,v in rows.items()},"overlap m08&m12",len(sets["g1-m08"]&sets["g1-m12"]))
for o,v in rows.items():
    pre=sum(1 for ms,oid in v if first[oid][0]<ms-60_000)
    src=collections.Counter(first[oid][1] for ms,oid in v if first[oid][0]<ms-60_000)
    byorigin_self=sum(1 for ms,oid in v if first[oid][1]==o)
    print(o,"puts",len(v),"fleet already had it >1min earlier:",pre,"first seen from:",dict(src.most_common(6)),"this machine first:",byorigin_self)
    mins=collections.Counter(T(ms)[:11]+"0" for ms,_ in v); print(" per10min",dict(sorted(mins.items())))
tot={o:len(by[o]) for o in by}
print("all-time puts of the 12-10 window vs earlier-known (m08,m12):")
for o in ("g1-m08","g1-m12"):
    v=by[o]; early=[r for r in v if datetime.datetime.fromtimestamp(r[0]/1000).strftime("%m-%d")=="12-10"]
    pre=sum(1 for ms,oid in early if first[oid][0]<ms-60_000)
    print(o,"12-10 puts",len(early),"already known to fleet >1min earlier",pre, "span",T(min(m for m,_ in early)),T(max(m for m,_ in early)))
print("---- lag analysis")
import statistics
for o in ("g1-m08","g1-m12"):
    v=rows[o]; earlier_self=collections.Counter(oid for ms,oid in by[o] if ms<WIN[0])
    rep=sum(1 for ms,oid in v if oid in earlier_self)
    lags=sorted((ms-first[oid][0])/3600000 for ms,oid in v if first[oid][1]=="g1-server" and first[oid][0]<ms-60000)
    q=lambda p: round(lags[int(len(lags)*p)],2) if lags else None
    print(o,"puts today that this machine had already put before today:",rep,"of",len(v),"| server-first lag hours p10/p50/p90/max",q(.1),q(.5),q(.9),round(lags[-1],1) if lags else None)
    srvday=collections.Counter(T(first[oid][0])[:5] for ms,oid in v if first[oid][1]=="g1-server")
    print(" server first-put day of those:",dict(sorted(srvday.items())))
print("---- deletes")
dele={}
for seg in glob.glob(f"{STORE}/origins/*/segments/*.jsonl"):
    origin=seg.split("/origins/")[1].split("/")[0]
    with open(seg,encoding="utf8") as f:
        for l in f:
            if '"delete"' not in l or '"path":".git/objects/' not in l: continue
            r=json.loads(l); p=r["path"].split("/")
            if len(p)==4 and p[2]!="pack" and len(p[2])==2 and len(p[3])==38:
                dele.setdefault(p[2]+p[3],[]).append((int(r["hlc"].split("-")[0]),origin))
print("loose delete rows (distinct oids)",len(dele))
for o in ("g1-m08","g1-m12"):
    v=rows[o]; d=0; dorg=collections.Counter(); dday=collections.Counter()
    for ms,oid in v:
        ds=[x for x in dele.get(oid,[]) if x[0]<ms]
        if ds: d+=1; x=max(ds); dorg[x[1]]+=1; dday[T(x[0])[:5]]+=1
    print(o,"today puts of oids deleted earlier:",d,"of",len(v),"deleted by",dict(dorg.most_common(5)),"on",dict(sorted(dday.items())))
