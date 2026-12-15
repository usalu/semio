import os,sys,hashlib,time,json
root="/Users/ueli/Documents/semio"; lost=root+"/.cache/f/lost"
since=float(sys.argv[1]) if len(sys.argv)>1 else time.mktime(time.strptime("2026-12-14 05:00:00","%Y-%m-%d %H:%M:%S"))
rows=[]
for d in os.listdir(lost):
    p=os.path.join(lost,d)
    if not os.path.isdir(p): continue
    for dp,_,fs in os.walk(p):
        for f in fs:
            fp=os.path.join(dp,f); st=os.stat(fp)
            if st.st_ctime<since: continue
            rel=os.path.relpath(fp,p); live=os.path.join(root,rel)
            sha=hashlib.sha256(open(fp,'rb').read()).hexdigest()
            ls=hashlib.sha256(open(live,'rb').read()).hexdigest() if os.path.isfile(live) else None
            lm=os.stat(live).st_mtime if ls else 0
            rows.append(dict(ctime=st.st_ctime,mtime=st.st_mtime,size=st.st_size,disp=d,rel=rel,lostsha=sha,livesha=ls,livemtime=lm))
rows.sort(key=lambda r:r['ctime'])
json.dump(rows,open(sys.argv[2],'w'),ensure_ascii=False,indent=0)
f=lambda t:time.strftime("%m-%d %H:%M:%S",time.localtime(t))
for r in rows: print(f(r['ctime']),f(r['mtime']),r['size'],r['disp'],"SAME" if r['lostsha']==r['livesha'] else ("GONE" if r['livesha'] is None else f"live@{f(r['livemtime'])}"),r['rel'][-110:])
