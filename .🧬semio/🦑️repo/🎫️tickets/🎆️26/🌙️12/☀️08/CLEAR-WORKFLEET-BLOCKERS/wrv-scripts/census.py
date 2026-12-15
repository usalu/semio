import json,glob,time,collections
now=time.time()*1000;groups=collections.defaultdict(list)
for path in sorted(glob.glob("/Users/Shared/semio-store/v1/origins/*/attest.json")):
    origin=path.split("/")[-2]
    try:a=json.load(open(path))
    except Exception:continue
    groups[a.get("daemonDigest","")[:8]].append("%s(level %s, age %ds, files %s/%s, incoming %s)"%(origin[3:],a.get("publishCode"),(now-a["wallMs"])/1000,a.get("files"),a.get("expected"),(a.get("queue") or {}).get("incoming")))
for digest,rows in sorted(groups.items(),key=lambda item:-len(item[1])):print(digest,len(rows),"; ".join(rows))
