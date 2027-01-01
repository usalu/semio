"""🪪️ For every file several Macs hold and live names but lacks: which Mac sent the text that FIRST named it (by the journals and the store's contents), and whether that Mac holds a version. That Mac's is taken as the original, the others as written in its place. Says so only where the first naming text is found and came from one of the holders; else "not shown". Reads only. Writes whose-original.json. With --single it judges the files only ONE running Mac holds instead and writes whose-single.json: "original on" is that Mac, or empty when somebody else named the file first. Usage, from the checkout root: python3 -I whose-original.py [--single]"""
import collections,glob,json,os,re,sys,time
ONE="--single" in sys.argv
D=os.path.dirname(os.path.abspath(__file__))+"/";K={f["path"]:f for f in json.load(open(D+"left-behind-kept.json",encoding="utf8"))["files"] if f["place"]==("one Mac" if ONE else "several Macs") and not os.path.exists(f["path"])};S=json.load(open(D+"🗑️generated/secured-versions.json",encoding="utf8"));B="/Users/Shared/semio-store/v1/blobs/";N={n for f in K.values() for n in f["namedBy"]};H=collections.defaultdict(list)
for g in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    for l in open(g,encoding="utf8",errors="replace"):
        try:r=json.loads(l)
        except ValueError:continue
        if r.get("path") in N and r.get("sha256"):H[r["path"]].append((r["hlc"],g.split("/")[-3][3:],r["sha256"]))
c=lambda t:time.strftime("%d. %H:%M",time.localtime(t));text={}
def has(s,w):
    if s not in text:
        f=glob.glob(B+s[:2]+"/"+s+"*");text[s]=re.sub(r"\\u\{([0-9a-fA-F]+)\}",lambda m:chr(int(m[1],16)),open(f[0],encoding="utf8",errors="replace").read()) if f else None
    return text[s] is not None and w in text[s]
out={};V2={};count=collections.Counter()
for p,f in K.items():
    first=None
    for n in f["namedBy"]:
        w=os.path.relpath(p,os.path.dirname(n));seen=False;rows=sorted(H[n])
        for h,m,s in rows:
            if has(s,w) or has(s,re.sub(r"\.tsx?$","",w)+'"'):
                if seen is not None and (first is None or h<first[0]) :first=(h,m,n)
                break
    V={m:time.mktime(time.strptime(("2027 " if "Jan" in v[1] else "2026 ")+v[1],"%Y %d %b %H:%M:%S")) for m,v in f["macs"].items()} if ONE else {m:S[m][p][1] for m in S if p in S[m] and S[m][p][0]!="live" and m in f["macs"]};V2[p]=V;who=first[1] if first else None;ok=who in V;count[who if ok else "not shown"]+=1;out[p]={"named first by":who,"at":c(int(first[0].split("-")[0])/1000) if first else None,"original on":who if ok else None,"versions":{m:c(t) for m,t in sorted(V.items(),key=lambda x:x[1])}}
json.dump(out,open(D+("whose-single.json" if ONE else "whose-original.json"),"w",encoding="utf8"),ensure_ascii=False,indent=0);print(len(K),"files |",dict(count));y=collections.Counter()
for p,o in out.items():
    v=o["versions"];old=min(v,key=lambda m:V2[p][m]) if v else None;y["the original's Mac wrote first" if o["original on"]==old and old else "another wrote first" if o["original on"] else "not shown"]+=1;print(f"{o['original on'] or '--':4} named by {o['named first by']} {o['at']} | {v} | {p[-64:]}")
print(dict(y))
