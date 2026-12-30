"""Read only on the cache: saves key, unshared content size, storage time, last read and kind of every index entry, for a later comparison with the drops."""
import collections,json,os,time
os.chdir("/Users/ueli/Documents/semio");S=os.path.expanduser("~/.cache/semio/cas/v1/o");rows=[];users=collections.Counter()
with open(".cache/b/p/m/fleet/cache-server/v1/.retention/index.snapshot.jsonl",errors="replace") as h:
    saved=json.loads(h.readline())["savedAt"]
    for l in h:
        try:k,_,read,m=json.loads(l)[:4]
        except Exception:continue
        rows.append((k,read,m));users.update(set(m.get("refs") or []))
size={}
def sz(d):
    if d not in size:
        try:size[d]=os.stat(S+"/"+d[:2]+"/"+d[2:]).st_size
        except OSError:size[d]=0
    return size[d]
out=os.path.expanduser("~/.local/share/semio/rce-logs/20261228/index-sizes-"+time.strftime("%H%M",time.localtime(saved/1000))+".tsv")
with open(out,"w") as f:
    for k,read,m in rows:
        r=set(m.get("refs") or [])
        f.write("\t".join(map(str,(k,round(sum(sz(d)/users[d] for d in r)),m.get("storedAt",0),read,(m.get("declaration")or{}).get("kind","none"))))+"\n")
print(out,len(rows),os.stat(out).st_size)
