import json,collections,re,time
rows=[json.loads(l) for l in open(".cache/b/r/m/u/x/offload.jsonl") if l.strip()]
q=lambda v,p:sorted(v)[min(len(v)-1,int(p*len(v)))] if v else -1
by=collections.defaultdict(list); fb=collections.Counter()
for x in rows:
    h=time.strftime("%d %H",time.localtime(x["atMs"]/1000))
    if x["kind"]=="offload-run":
        d={}
        for i,m in enumerate(re.finditer(r"([a-z ]+?) (\d+) ms",x["detail"])):
            k=m[1].strip(); k=k+"2" if k in d else k
            d[k]=int(m[2])
        d["total"]=x["milliseconds"]; d["shippedMB"]=x["bytesShipped"]//2**20; d["uplKB"]=x["bytesUploaded"]//1024; d["retKB"]=x["bytesReturned"]//1024
        by[h].append(d)
    elif x["kind"]=="offload-local-fallback": fb[h]+=1
ks=["total","plan","upload","queue and execute","download and write","worker fetch","run","upload2","away from it","shippedMB","uplKB","retKB"]
print("p50/p90 per hour"); print("hour   n  fb ",*[k[:12].rjust(15) for k in ks])
for h in sorted(by): print(h,str(len(by[h])).rjust(4),str(fb[h]).rjust(4),*[(f"{q([d.get(k,0) for d in by[h]],.5)}/{q([d.get(k,0) for d in by[h]],.9)}").rjust(15) for k in ks])
al=[d for h in by for d in by[h]]
print("ALL sum of seconds:",{k:sum(d.get(k,0) for d in al)//1000 for k in ks[:9]})
import json as J; print(sum(d["uplKB"]==0 for d in al)/len(al),"share with <1KB uploaded")
