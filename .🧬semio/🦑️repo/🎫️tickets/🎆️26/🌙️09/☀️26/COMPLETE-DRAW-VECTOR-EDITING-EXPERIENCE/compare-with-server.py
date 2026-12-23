"""🔭️ Read-only comparison of source folders with g1-server by size and time: names files that are newer there and files missing here."""
import os,json,subprocess,time,sys,concurrent.futures as c
env=dict(os.environ,SEMIO_LANGUAGE="en"); ext=(".rs",".ts",".tsx",".json",".toml",".sql",".proto",".graphql"); O="g1-server"
def ls(dirs):
    for _ in range(3):
        try:
            q=subprocess.run(["repo","fleet","mesh","call",O,"listing","--input="+json.dumps({"dirs":dirs},ensure_ascii=False),"--json"],capture_output=True,text=True,env=env,timeout=90)
            r=json.JSONDecoder().raw_decode(q.stdout[q.stdout.index("{"):])[0]["result"]; return r["rows"],r.get("rest",[])
        except Exception: time.sleep(2)
    print("unread",len(dirs),dirs[0][-60:]); return [],[]
todo=sys.argv[1:]; n=0; out=[]
with c.ThreadPoolExecutor(3) as x:
    while todo:
        parts=[todo[i:i+40] for i in range(0,len(todo),40)]; todo=[]
        for rows,rest in x.map(ls,parts):
            todo+=rest
            for row in rows:
                for name,kind,size,m in row.get("entries",[]):
                    p=row["dir"]+"/"+name
                    if kind=="d":
                        if name not in("node_modules","target","dist","🗑️generated"): todo.append(p)
                    elif name.endswith(ext):
                        n+=1
                        try: st=os.stat(p)
                        except OSError: out.append(("MISSING",m,p)); continue
                        if st.st_size!=size: out.append(("NEWER THERE" if m/1000>st.st_mtime else "newer here",m,p))
print(n,"files compared")
for k,m,p in sorted(out,key=lambda r:(r[0],r[2])): print(k,time.strftime("%d %H:%M",time.localtime(m/1000)),p)
