import json,os,time,hashlib
R="/Users/ueli/Documents/semio"
res=[r for r in json.load(open("full.json")) if not r["same"]]
log=[]
for r in res:
    f=os.path.join(R,r["path"]); now=time.strftime("%H:%M:%S")
    if not os.path.exists(f): log.append((r["path"],"absent already",now)); continue
    mt=os.stat(f).st_mtime
    sha=hashlib.sha256(open(f,"rb").read()).hexdigest()
    lim=r["ms"]/1000+3
    if mt>lim or sha!=r["sha"]: log.append((r["path"],f"SKIP mtime {time.strftime('%H:%M:%S',time.localtime(mt))} shaMatch={sha==r['sha']}",now)); continue
    os.remove(f)
    d=os.path.dirname(f); removed=[]
    while d!=R:
        try: os.rmdir(d); removed.append(d)
        except OSError: break
        d=os.path.dirname(d)
    log.append((r["path"],"deleted"+(f"; removed empty dirs {len(removed)}" if removed else ""),now))
json.dump(log,open("rvt-log.json","w"),ensure_ascii=False)
for l in log: print(l[1],l[2],l[0][-70:])
